use filament_schemas::{Component, ComponentContext};
use filament_support::evaluation::BoxFuture;
use filament_support::html::{Attributes, e};
use filament_support::{Eval, IntoEval, Scope};
use laravel::Result;

/// A single-line text field.
pub struct TextInput {
    name: String,
    label: Option<Eval<String>>,
    visible: Eval<bool>,
    required: Eval<bool>,
    max_length: Option<Eval<u32>>,
    live: bool,
}

impl TextInput {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            label: None,
            visible: Eval::Value(true),
            required: Eval::Value(false),
            max_length: None,
            live: false,
        }
    }

    /// The label shown above the field. Without one, the name is used: `first_name` → "First name".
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

    /// Marks the field as required. PHP: `->required()`.
    #[must_use]
    pub fn required(self) -> Self {
        self.required_when(true)
    }

    /// Marks the field as required when `condition` holds. PHP: `->required($condition)`.
    #[must_use]
    pub fn required_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.required = condition.into_eval();
        self
    }

    #[must_use]
    pub fn max_length<M>(mut self, length: impl IntoEval<u32, M>) -> Self {
        self.max_length = Some(length.into_eval());
        self
    }

    /// Sends each change to the server as it happens instead of with the next request.
    #[must_use]
    pub fn live(mut self) -> Self {
        self.live = true;
        self
    }

    async fn render(&self, context: &ComponentContext<'_>) -> Result<String> {
        let label = match &self.label {
            Some(label) => label.evaluate(context.scope).await?,
            None => label_from(&self.name),
        };
        let required = self.required.evaluate(context.scope).await?;
        let max_length = match &self.max_length {
            Some(length) => Some(length.evaluate(context.scope).await?.to_string()),
            None => None,
        };

        let required_mark = if required {
            r#"<sup aria-hidden="true" class="fi-fo-field-label-required-mark">*</sup>"#
        } else {
            ""
        };
        let input = Attributes::new()
            .set("id", context.key)
            .set_some("maxlength", max_length)
            .set_if(required, "required", "required")
            .set("type", "text")
            .set(if self.live { "wire:model.live" } else { "wire:model" }, context.state_path)
            .set("class", "fi-input");

        Ok(format!(
            concat!(
                r#"<div data-field-wrapper class="fi-fo-field">"#,
                r#"<div class="fi-fo-field-label-col"><div class="fi-fo-field-label-ctn">"#,
                r#"<label for="{id}" class="fi-fo-field-label"><span class="fi-fo-field-label-content">{label}{required_mark}</span></label>"#,
                r#"</div></div>"#,
                r#"<div class="fi-fo-field-content-col">"#,
                r#"<div x-on:focus-input.stop="$el.querySelector(&#039;input&#039;)?.focus()" class="fi-fo-text-input fi-input-wrp">"#,
                r#"<div class="fi-input-wrp-content-ctn"><input{input} /></div>"#,
                r#"</div></div></div>"#,
            ),
            id = e(context.key),
            label = e(&label),
            required_mark = required_mark,
            input = input,
        ))
    }
}

impl Component for TextInput {
    fn name(&self) -> &str {
        &self.name
    }

    fn is_visible<'a>(&'a self, scope: &'a Scope) -> BoxFuture<'a, Result<bool>> {
        Box::pin(self.visible.evaluate(scope))
    }

    fn to_html<'a>(&'a self, context: &'a ComponentContext<'a>) -> BoxFuture<'a, Result<String>> {
        Box::pin(self.render(context))
    }
}

/// The default label for a field name, as Filament derives it: the last segment, with
/// separators as spaces and the first letter capitalised.
fn label_from(name: &str) -> String {
    let words = name.rsplit('.').next().unwrap_or(name).replace(['-', '_'], " ");
    let mut characters = words.chars();

    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_come_from_names() {
        assert_eq!(label_from("title"), "Title");
        assert_eq!(label_from("first_name"), "First name");
        assert_eq!(label_from("author.display-name"), "Display name");
    }
}
