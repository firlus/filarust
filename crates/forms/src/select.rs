use std::sync::Arc;

use filarust_schemas::{Component, ComponentContext, Failure, ModelInfo};
use filarust_support::evaluation::BoxFuture;
use filarust_support::html::{Attributes, e};
use filarust_support::{Eval, IntoEval, RelationshipKind, Scope};
use laravel::{Result, abort_with, db};
use md5::{Digest, Md5};
use serde_json::Value;

use crate::field::{self, Field};
use crate::validation;

/// Where a select's options come from.
enum Options {
    Fixed(Vec<(String, String)>),
    /// The rows of a `BelongsTo` relationship of the schema's model, labelled by a column.
    Relationship { name: String, title_column: String },
}

/// A dropdown. Rendered as a native `<select>`.
pub struct Select {
    name: String,
    scope: Arc<Scope>,
    label: Option<Eval<String>>,
    visible: Eval<bool>,
    required: Eval<bool>,
    options: Options,
    live: bool,
}

impl Select {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            scope: Arc::new(Scope::new()),
            label: None,
            visible: Eval::Value(true),
            required: Eval::Value(false),
            options: Options::Fixed(Vec::new()),
            live: false,
        }
    }

    #[must_use]
    pub fn label<M>(mut self, label: impl IntoEval<String, M>) -> Self {
        self.label = Some(label.into_eval());
        self
    }

    #[must_use]
    pub fn visible<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.visible = condition.into_eval();
        self
    }

    #[must_use]
    pub fn required(self) -> Self {
        self.required_when(true)
    }

    #[must_use]
    pub fn required_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.required = condition.into_eval();
        self
    }

    #[must_use]
    pub fn live(mut self) -> Self {
        self.live = true;
        self
    }

    /// The options as `(value, label)` pairs, in the order given.
    #[must_use]
    pub fn options<V: Into<String>, L: Into<String>>(mut self, options: impl IntoIterator<Item = (V, L)>) -> Self {
        self.options = Options::Fixed(options.into_iter().map(|(value, label)| (value.into(), label.into())).collect());
        self
    }

    /// Takes the options from a relationship of the schema's model, labelled by `title_column`
    /// and sorted by it. PHP: `->relationship('author', 'name')`.
    #[must_use]
    pub fn relationship(mut self, name: impl Into<String>, title_column: impl Into<String>) -> Self {
        self.options = Options::Relationship { name: name.into(), title_column: title_column.into() };
        self
    }

    pub fn has_relationship(&self) -> bool {
        matches!(self.options, Options::Relationship { .. })
    }

    /// The label: an explicit one, otherwise the relationship's name, otherwise the field's.
    pub async fn get_label(&self) -> Result<String> {
        match (&self.label, &self.options) {
            (Some(label), _) => label.evaluate(&self.scope).await,
            (None, Options::Relationship { name, .. }) => {
                Ok(field::label_from(name.split('.').next().unwrap_or(name)))
            }
            (None, Options::Fixed(_)) => Ok(field::label_from(&self.name)),
        }
    }

    pub async fn is_required(&self) -> Result<bool> {
        self.required.evaluate(&self.scope).await
    }

    /// The options as `(value, label)` pairs.
    ///
    /// # Errors
    ///
    /// For a relationship select: fails when the schema has no model, the model has no such
    /// `BelongsTo` relationship, or the query fails.
    pub async fn get_options(&self) -> Result<Vec<(String, String)>> {
        let (name, title_column) = match &self.options {
            Options::Fixed(options) => return Ok(options.clone()),
            Options::Relationship { name, title_column } => (name, title_column),
        };

        let model = self.scope.get::<ModelInfo>().ok_or_else(|| {
            abort_with(500, format!("Select `{}` uses a relationship, so its schema needs a `model()`.", self.name))
        })?;
        let relationship = model
            .relationship(name)
            .filter(|relationship| relationship.kind == RelationshipKind::BelongsTo)
            .ok_or_else(|| {
                abort_with(500, format!("`{}` has no `BelongsTo` relationship called `{name}`.", model.table))
            })?;

        let rows = db::table(relationship.related_table)
            .select([relationship.owner_key, title_column.as_str()])
            .order_by(title_column.as_str())
            .get::<(i64, String)>()
            .await?;

        Ok(rows.into_iter().map(|(key, title)| (key.to_string(), title)).collect())
    }

    async fn failures(&self, state: &Value) -> Result<Vec<Failure>> {
        let attribute = field::validation_attribute(&self.get_label().await?);
        let mut check = validation::Check::new(&attribute, state);
        check.required(self.is_required().await?);

        Ok(check.into_failures())
    }

    async fn render(&self, context: &ComponentContext<'_>) -> Result<String> {
        let required = self.is_required().await?;
        let invalid = !context.errors.is_empty();
        let options = self.get_options().await?;

        let select = Attributes::new()
            .set_if(invalid, "aria-describedby", field::error_id(context.key))
            .set_if(invalid, "aria-invalid", "true")
            .set("id", context.key)
            .set_if(required, "required", "required")
            // Options that can change between renders re-key the element so the browser rebuilds it.
            .set_if(
                self.has_relationship(),
                "wire:key",
                format!("{}.{}.{}", context.livewire_id, context.key, options_hash(&options)),
            )
            .set(if self.live { "wire:model.live" } else { "wire:model" }, context.state_path)
            .set("class", "fi-select-input");
        let wrapper = Attributes::new()
            .set("x-on:focus-input.stop", "$el.querySelector('select')?.focus()")
            .class([("fi-fo-select", true), ("fi-fo-select-native", true), ("fi-input-wrp", true), ("fi-invalid", invalid)]);

        let mut control = format!(r#"<div{wrapper}><div class="fi-input-wrp-content-ctn"><select{select}>"#);
        if !required {
            control.push_str(r#"<option value="">Select an option</option>"#);
        }
        for (value, label) in &options {
            control.push_str(&format!(r#"<option value="{}">{}</option>"#, e(value), e(label)));
        }
        control.push_str("</select></div></div>");

        Ok(Field {
            context,
            label: &self.get_label().await?,
            required,
            wrapper_class: Some("fi-fo-select-wrp"),
            control,
        }
        .to_html())
    }
}

/// The hash Filament keys a select by: the MD5 of PHP's `serialize()` of the options array, in
/// which keys that look like integers are integers.
fn options_hash(options: &[(String, String)]) -> String {
    let mut serialized = format!("a:{}:{{", options.len());
    for (value, label) in options {
        match value.parse::<i64>() {
            Ok(key) if key.to_string() == *value => serialized.push_str(&format!("i:{key};")),
            _ => serialized.push_str(&format!("s:{}:\"{value}\";", value.len())),
        }
        serialized.push_str(&format!("s:{}:\"{label}\";", label.len()));
    }
    serialized.push('}');

    Md5::digest(serialized.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()
}

impl Component for Select {
    fn name(&self) -> &str {
        &self.name
    }

    fn attach(&mut self, scope: Arc<Scope>) {
        self.scope = scope;
    }

    fn is_visible(&self) -> BoxFuture<'_, Result<bool>> {
        Box::pin(self.visible.evaluate(&self.scope))
    }

    fn exposed_methods(&self) -> &'static [&'static str] {
        &["getOptionLabel", "getSearchResultsForJs", "getOptionsForJs", "getOptionLabelsForJs"]
    }

    fn validate<'a>(&'a self, state: &'a Value) -> BoxFuture<'a, Result<Vec<Failure>>> {
        Box::pin(self.failures(state))
    }

    fn to_html<'a>(&'a self, context: &'a ComponentContext<'a>) -> BoxFuture<'a, Result<String>> {
        Box::pin(self.render(context))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_options_hash_matches_php() {
        // md5(serialize([2 => 'Adam', 3 => 'Michi', 1 => 'Zoe'])), taken from the oracle.
        let options = [("2", "Adam"), ("3", "Michi"), ("1", "Zoe")].map(|(value, label)| (value.to_owned(), label.to_owned()));

        assert_eq!(options_hash(&options), "4d5f0760d7ed8df11c47a3e1285ed533");
    }
}
