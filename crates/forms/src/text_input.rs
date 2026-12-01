use std::sync::Arc;

use filarust_schemas::{Component, ComponentContext, Failure};
use filarust_support::evaluation::BoxFuture;
use filarust_support::html::Attributes;
use filarust_support::{Eval, IntoEval, Number, Scope};
use laravel::Result;
use serde_json::Value;

use crate::field::{self, Field};
use crate::validation;

const DEFAULT_TEL_REGEX: &str = r"/^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\.\/0-9]*$/";

/// The `step` of a numeric input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// Any value is allowed. HTML: `step="any"`.
    Any,
    Number(Number),
}

impl std::fmt::Display for Step {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Any => formatter.write_str("any"),
            Self::Number(number) => number.fmt(formatter),
        }
    }
}

/// An input attribute that `numeric()` and `integer()` give a default, and that can also be set
/// or cleared by hand. As in PHP, whichever was called last wins.
enum Derived<T> {
    Unset,
    /// Set by `numeric()`: follows whether the field is numeric.
    Numeric,
    /// Set by `integer()`: follows whether the field is an integer, then whether it is numeric.
    Integer,
    Explicit(Eval<T>),
}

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
    integer: Eval<bool>,
    input_mode: Derived<String>,
    step: Derived<Number>,
    placeholder: Option<Eval<String>>,
    min_length: Option<Eval<u32>>,
    copyable: Eval<bool>,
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
            integer: Eval::Value(false),
            input_mode: Derived::Unset,
            step: Derived::Unset,
            placeholder: None,
            min_length: None,
            copyable: Eval::Value(false),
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

    /// Makes the field numeric when `condition` holds. Like `numeric()` in PHP, this also resets
    /// the input mode and step to follow the condition.
    #[must_use]
    pub fn numeric_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.numeric = condition.into_eval();
        self.input_mode = Derived::Numeric;
        self.step = Derived::Numeric;
        self
    }

    /// Makes the field accept whole numbers only.
    #[must_use]
    pub fn integer(self) -> Self {
        self.integer_when(true)
    }

    #[must_use]
    pub fn integer_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.integer = condition.into_eval();
        self.input_mode = Derived::Integer;
        self.step = Derived::Integer;
        self
    }

    /// The input's `inputmode` attribute, which picks the on-screen keyboard.
    #[must_use]
    pub fn input_mode<M>(mut self, mode: impl IntoEval<String, M>) -> Self {
        self.input_mode = Derived::Explicit(mode.into_eval());
        self
    }

    /// Removes the input mode, including one `numeric()` or `integer()` set. PHP: `->inputMode(null)`.
    #[must_use]
    pub fn reset_input_mode(mut self) -> Self {
        self.input_mode = Derived::Unset;
        self
    }

    #[must_use]
    pub fn step<M>(mut self, interval: impl IntoEval<Number, M>) -> Self {
        self.step = Derived::Explicit(interval.into_eval());
        self
    }

    /// Removes the step, including one `numeric()` or `integer()` set. PHP: `->step(null)`.
    #[must_use]
    pub fn reset_step(mut self) -> Self {
        self.step = Derived::Unset;
        self
    }

    #[must_use]
    pub fn placeholder<M>(mut self, placeholder: impl IntoEval<String, M>) -> Self {
        self.placeholder = Some(placeholder.into_eval());
        self
    }

    #[must_use]
    pub fn min_length<M>(mut self, length: impl IntoEval<u32, M>) -> Self {
        self.min_length = Some(length.into_eval());
        self
    }

    /// Lets the user copy the field's value with a click. Only the setting exists so far; the
    /// copy button is not rendered yet.
    #[must_use]
    pub fn copyable(self) -> Self {
        self.copyable_when(true)
    }

    #[must_use]
    pub fn copyable_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
        self.copyable = condition.into_eval();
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
            None => Ok(field::label_from(&self.name)),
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

    /// Whether the field holds a number; an integer field does too.
    pub async fn is_numeric(&self) -> Result<bool> {
        Ok(self.is_integer().await? || self.numeric.evaluate(&self.scope).await?)
    }

    pub async fn is_integer(&self) -> Result<bool> {
        self.integer.evaluate(&self.scope).await
    }

    pub async fn is_copyable(&self) -> Result<bool> {
        self.copyable.evaluate(&self.scope).await
    }

    pub async fn get_input_mode(&self) -> Result<Option<String>> {
        Ok(match &self.input_mode {
            Derived::Unset => None,
            Derived::Explicit(mode) => Some(mode.evaluate(&self.scope).await?),
            Derived::Numeric => self.is_numeric().await?.then(|| "decimal".to_owned()),
            Derived::Integer if self.is_integer().await? => Some("numeric".to_owned()),
            Derived::Integer => self.is_numeric().await?.then(|| "decimal".to_owned()),
        })
    }

    pub async fn get_step(&self) -> Result<Option<Step>> {
        Ok(match &self.step {
            Derived::Unset => None,
            Derived::Explicit(step) => Some(Step::Number(step.evaluate(&self.scope).await?)),
            Derived::Numeric => self.is_numeric().await?.then_some(Step::Any),
            Derived::Integer if self.is_integer().await? => Some(Step::Number(Number::Integer(1))),
            Derived::Integer => self.is_numeric().await?.then_some(Step::Any),
        })
    }

    pub async fn get_placeholder(&self) -> Result<Option<String>> {
        optional(&self.placeholder, &self.scope).await
    }

    pub async fn get_min_length(&self) -> Result<Option<u32>> {
        optional(&self.min_length, &self.scope).await
    }

    /// The rules the given state breaks, as the field would report them when its form is
    /// validated. PHP tests get the same answer from `Validator::make()` with the field's
    /// `getValidationRules()`.
    pub async fn validate_state(&self, state: &Value) -> Result<Vec<Failure>> {
        self.failures(state).await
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
        Ok(field::validation_attribute(&self.get_label().await?))
    }

    async fn failures(&self, state: &Value) -> Result<Vec<Failure>> {
        let attribute = self.get_validation_attribute().await?;
        let numeric = self.is_numeric().await?;
        let mut check = validation::Check::new(&attribute, state);

        check.required(self.is_required().await?);
        if check.is_blank() {
            return Ok(check.into_failures());
        }

        if self.is_integer().await? {
            check.integer();
        } else if numeric {
            check.numeric();
        } else {
            check.string();
        }
        if let Some(length) = self.get_min_length().await? {
            check.min_length(length);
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
        let invalid = !context.errors.is_empty();
        let input = Attributes::new()
            .set_if(invalid, "aria-describedby", field::error_id(context.key))
            .set_if(invalid, "aria-invalid", "true")
            .set("id", context.key)
            .set_some("inputmode", self.get_input_mode().await?)
            .set_some("max", self.get_max_value().await?.map(|value| value.to_string()))
            .set_some("min", self.get_min_value().await?.map(|value| value.to_string()))
            .set_some("minlength", self.get_min_length().await?.map(|length| length.to_string()))
            .set_some("placeholder", self.get_placeholder().await?.filter(|placeholder| !placeholder.is_empty()))
            .set_some("step", self.get_step().await?.map(|step| step.to_string()))
            .set_some("maxlength", self.get_max_length().await?.map(|length| length.to_string()))
            .set_if(required, "required", "required")
            .set("type", self.get_type().await?)
            .set(if self.live { "wire:model.live" } else { "wire:model" }, context.state_path)
            .set("class", "fi-input");
        let wrapper = Attributes::new()
            .set("x-on:focus-input.stop", "$el.querySelector('input')?.focus()")
            .class([("fi-fo-text-input", true), ("fi-input-wrp", true), ("fi-invalid", invalid)]);

        Ok(Field {
            context,
            label: &self.get_label().await?,
            required,
            wrapper_class: None,
            control: format!(r#"<div{wrapper}><div class="fi-input-wrp-content-ctn"><input{input} /></div></div>"#),
        }
        .to_html())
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
