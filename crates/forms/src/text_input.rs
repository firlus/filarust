use std::sync::Arc;

use filarust_schemas::{Component, ComponentContext, Failure};
use filarust_support::evaluation::BoxFuture;
use filarust_support::html::{Attributes, e};
use filarust_support::{Eval, IntoEval, Number, Scope};
use laravel::Result;
use serde_json::Value;

use crate::validation;

const DEFAULT_TEL_REGEX: &str = r"/^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\.\/0-9]*$/";

/// A single-line text field.
///
/// Where PHP takes an optional condition (`->email()` / `->email(false)`), there are two
/// methods: `email()` and `email_when(condition)`.
pub struct TextInput {
    name: String,
    scope: Arc<Scope>,
    label: Option<Eval<String>>,
    visible: Eval<bool>,
    required: Eval<bool>,
    max_length: Option<Eval<u32>>,
    live: bool,
    input_type: Option<Eval<String>>,
    email: Eval<bool>,
    numeric: Eval<bool>,
    password: Eval<bool>,
    tel: Eval<bool>,
    url: Eval<bool>,
    tel_regex: Option<Eval<String>>,
    min_value: Option<Eval<Number>>,
    max_value: Option<Eval<Number>>,
}

impl TextInput {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            scope: Arc::new(Scope::new()),
            label: None,
            visible: Eval::Value(true),
            required: Eval::Value(false),
            max_length: None,
            live: false,
            input_type: None,
            email: Eval::Value(false),
            numeric: Eval::Value(false),
            password: Eval::Value(false),
            tel: Eval::Value(false),
            url: Eval::Value(false),
            tel_regex: None,
            min_value: None,
            max_value: None,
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

    /// The input's `type` attribute. It takes precedence over `email()`, `password()` and the like.
    #[must_use]
    pub fn input_type<M>(mut self, input_type: impl IntoEval<String, M>) -> Self {
        self.input_type = Some(input_type.into_eval());
        self
    }

    #[must_use]
    pub fn email(self) -> Self {
        self.email_when(true)
    }

    #[must_use]
    pub fn email_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.email = condition.into_eval();
        self
    }

    #[must_use]
    pub fn numeric(self) -> Self {
        self.numeric_when(true)
    }

    #[must_use]
    pub fn numeric_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.numeric = condition.into_eval();
        self
    }

    #[must_use]
    pub fn password(self) -> Self {
        self.password_when(true)
    }

    #[must_use]
    pub fn password_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.password = condition.into_eval();
        self
    }

    #[must_use]
    pub fn tel(self) -> Self {
        self.tel_when(true)
    }

    #[must_use]
    pub fn tel_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.tel = condition.into_eval();
        self
    }

    /// The pattern a telephone number must match, written as a PHP-style `/.../` regex.
    #[must_use]
    pub fn tel_regex<M>(mut self, regex: impl IntoEval<String, M>) -> Self {
        self.tel_regex = Some(regex.into_eval());
        self
    }

    #[must_use]
    pub fn url(self) -> Self {
        self.url_when(true)
    }

    #[must_use]
    pub fn url_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.url = condition.into_eval();
        self
    }

    #[must_use]
    pub fn min_value<M>(mut self, value: impl IntoEval<Number, M>) -> Self {
        self.min_value = Some(value.into_eval());
        self
    }

    #[must_use]
    pub fn max_value<M>(mut self, value: impl IntoEval<Number, M>) -> Self {
        self.max_value = Some(value.into_eval());
        self
    }

    pub async fn get_label(&self) -> Result<String> {
        match &self.label {
            Some(label) => label.evaluate(&self.scope).await,
            None => Ok(label_from(&self.name)),
        }
    }

    pub async fn is_required(&self) -> Result<bool> {
        self.required.evaluate(&self.scope).await
    }

    pub async fn get_max_length(&self) -> Result<Option<u32>> {
        optional(&self.max_length, &self.scope).await
    }

    /// The input's `type`: an explicit one if set, otherwise the first of email, number,
    /// password, tel and url that applies, otherwise `text`.
    pub async fn get_type(&self) -> Result<String> {
        if let Some(input_type) = optional(&self.input_type, &self.scope).await?.filter(|input_type| !input_type.is_empty()) {
            return Ok(input_type);
        }

        let input_type = if self.is_email().await? {
            "email"
        } else if self.is_numeric().await? {
            "number"
        } else if self.is_password().await? {
            "password"
        } else if self.is_tel().await? {
            "tel"
        } else if self.is_url().await? {
            "url"
        } else {
            "text"
        };

        Ok(input_type.to_owned())
    }

    pub async fn is_email(&self) -> Result<bool> {
        self.email.evaluate(&self.scope).await
    }

    pub async fn is_numeric(&self) -> Result<bool> {
        self.numeric.evaluate(&self.scope).await
    }

    pub async fn is_password(&self) -> Result<bool> {
        self.password.evaluate(&self.scope).await
    }

    pub async fn is_tel(&self) -> Result<bool> {
        self.tel.evaluate(&self.scope).await
    }

    pub async fn is_url(&self) -> Result<bool> {
        self.url.evaluate(&self.scope).await
    }

    pub async fn get_tel_regex(&self) -> Result<String> {
        Ok(optional(&self.tel_regex, &self.scope).await?.unwrap_or_else(|| DEFAULT_TEL_REGEX.to_owned()))
    }

    pub async fn get_min_value(&self) -> Result<Option<Number>> {
        optional(&self.min_value, &self.scope).await
    }

    pub async fn get_max_value(&self) -> Result<Option<Number>> {
        optional(&self.max_value, &self.scope).await
    }

    /// The name validation messages call the field by: its label, starting in lower case.
    pub async fn get_validation_attribute(&self) -> Result<String> {
        let label = self.get_label().await?;
        let mut characters = label.chars();

        Ok(match characters.next() {
            Some(first) => first.to_lowercase().chain(characters).collect(),
            None => String::new(),
        })
    }

    async fn failures(&self, state: &Value) -> Result<Vec<Failure>> {
        let attribute = self.get_validation_attribute().await?;
        let numeric = self.is_numeric().await?;
        let mut check = validation::Check::new(&attribute, state);

        check.required(self.is_required().await?);
        if check.is_blank() {
            return Ok(check.into_failures());
        }

        if numeric {
            check.numeric();
        } else {
            check.string();
        }
        if self.is_email().await? {
            check.email().await?;
        }
        if self.is_url().await? {
            check.url().await?;
        }
        if let Some(length) = self.get_max_length().await? {
            check.max_length(length);
        }
        if let Some(min) = self.get_min_value().await? {
            check.min(min, numeric);
        }
        if let Some(max) = self.get_max_value().await? {
            check.max(max, numeric);
        }

        Ok(check.into_failures())
    }

    async fn render(&self, context: &ComponentContext<'_>) -> Result<String> {
        let required = self.is_required().await?;
        let required_mark = if required {
            r#"<sup aria-hidden="true" class="fi-fo-field-label-required-mark">*</sup>"#
        } else {
            ""
        };
        let error = context.errors.first();
        let error_id = format!("{}-error", context.key);
        let input = Attributes::new()
            .set_if(error.is_some(), "aria-describedby", &error_id)
            .set_if(error.is_some(), "aria-invalid", "true")
            .set("id", context.key)
            .set_some("maxlength", self.get_max_length().await?.map(|length| length.to_string()))
            .set_if(required, "required", "required")
            .set("type", self.get_type().await?)
            .set(if self.live { "wire:model.live" } else { "wire:model" }, context.state_path)
            .set("class", "fi-input");

        Ok(format!(
            concat!(
                r#"<div data-field-wrapper class="fi-fo-field">"#,
                r#"<div class="fi-fo-field-label-col"><div class="fi-fo-field-label-ctn">"#,
                r#"<label for="{id}" class="fi-fo-field-label"><span class="fi-fo-field-label-content">{label}{required_mark}</span></label>"#,
                r#"</div></div>"#,
                r#"<div class="fi-fo-field-content-col">"#,
                r#"<div x-on:focus-input.stop="$el.querySelector(&#039;input&#039;)?.focus()" class="fi-fo-text-input fi-input-wrp{invalid}">"#,
                r#"<div class="fi-input-wrp-content-ctn"><input{input} /></div>"#,
                r#"</div>{error}</div></div>"#,
            ),
            id = e(context.key),
            label = e(&self.get_label().await?),
            required_mark = required_mark,
            input = input,
            invalid = if error.is_some() { " fi-invalid" } else { "" },
            error = match error {
                Some(message) => format!(
                    r#"<p id="{}" data-validation-error class="fi-fo-field-wrp-error-message">{}</p>"#,
                    e(&error_id),
                    e(message)
                ),
                None => String::new(),
            },
        ))
    }
}

async fn optional<T: Clone + Send + Sync>(setting: &Option<Eval<T>>, scope: &Scope) -> Result<Option<T>> {
    match setting {
        Some(setting) => Ok(Some(setting.evaluate(scope).await?)),
        None => Ok(None),
    }
}

impl Component for TextInput {
    fn name(&self) -> &str {
        &self.name
    }

    fn attach(&mut self, scope: Arc<Scope>) {
        self.scope = scope;
    }

    fn is_visible(&self) -> BoxFuture<'_, Result<bool>> {
        Box::pin(self.visible.evaluate(&self.scope))
    }

    fn validate<'a>(&'a self, state: &'a Value) -> BoxFuture<'a, Result<Vec<Failure>>> {
        Box::pin(self.failures(state))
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
