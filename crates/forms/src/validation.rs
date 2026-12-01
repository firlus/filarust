//! Runs a field's rules against its state and words the failures as Laravel does.
//!
//! Rule names and messages are Laravel's, because Filament's tests and users see both. Email
//! and URL syntax are checked by Laravel Rust's own rules.

use filarust_schemas::Failure;
use filarust_support::Number;
use laravel::Result;
use laravel::validation::{Rule, Rules, ValidationError};
use serde_json::{Map, Value};

pub(crate) struct Check<'a> {
    attribute: &'a str,
    state: &'a Value,
    failures: Vec<Failure>,
}

impl<'a> Check<'a> {
    pub(crate) fn new(attribute: &'a str, state: &'a Value) -> Self {
        Self { attribute, state, failures: Vec::new() }
    }

    pub(crate) fn into_failures(self) -> Vec<Failure> {
        self.failures
    }

    /// Whether there is nothing to validate: Laravel only runs `required` on null and blank text.
    pub(crate) fn is_blank(&self) -> bool {
        match self.state {
            Value::Null => true,
            Value::String(text) => text.trim().is_empty(),
            _ => false,
        }
    }

    fn fail(&mut self, rule: &str, message: &str) {
        self.failures.push(Failure { rule: rule.to_owned(), message: message.replace(":attribute", self.attribute) });
    }

    pub(crate) fn required(&mut self, required: bool) {
        let empty = self.is_blank() || matches!(self.state, Value::Array(items) if items.is_empty());
        if required && empty {
            self.fail("required", "The :attribute field is required.");
        }
    }

    pub(crate) fn string(&mut self) {
        if !self.state.is_string() {
            self.fail("string", "The :attribute field must be a string.");
        }
    }

    pub(crate) fn numeric(&mut self) {
        if self.number().is_none() {
            self.fail("numeric", "The :attribute field must be a number.");
        }
    }

    pub(crate) fn integer(&mut self) {
        let whole = match self.state {
            Value::Number(number) => number.is_i64() || number.is_u64(),
            Value::String(text) => text.trim().parse::<i64>().is_ok(),
            _ => false,
        };
        if !whole {
            self.fail("integer", "The :attribute field must be an integer.");
        }
    }

    pub(crate) fn min_length(&mut self, length: u32) {
        if self.size(false) < f64::from(length) {
            self.fail("min", &format!("The :attribute field must be at least {length} characters."));
        }
    }

    pub(crate) async fn email(&mut self) -> Result<()> {
        if !self.passes(Rule::email()).await? {
            self.fail("email", "The :attribute field must be a valid email address.");
        }
        Ok(())
    }

    pub(crate) async fn url(&mut self) -> Result<()> {
        if !self.passes(Rule::url(["http", "https"])).await? {
            self.fail("url", "The :attribute field must be a valid URL.");
        }
        Ok(())
    }

    pub(crate) fn max_length(&mut self, length: u32) {
        if self.size(false) > f64::from(length) {
            self.fail("max", &format!("The :attribute field must not be greater than {length} characters."));
        }
    }

    pub(crate) fn min(&mut self, min: Number, numeric: bool) {
        if self.size(numeric) < min.as_f64() {
            let unit = if numeric { "" } else { " characters" };
            self.fail("min", &format!("The :attribute field must be at least {min}{unit}."));
        }
    }

    pub(crate) fn max(&mut self, max: Number, numeric: bool) {
        if self.size(numeric) > max.as_f64() {
            let unit = if numeric { "" } else { " characters" };
            self.fail("max", &format!("The :attribute field must not be greater than {max}{unit}."));
        }
    }

    /// The state as a number, when it is one or is text that reads as one.
    fn number(&self) -> Option<f64> {
        match self.state {
            Value::Number(number) => number.as_f64(),
            Value::String(text) => text.trim().parse().ok().filter(|number: &f64| number.is_finite()),
            _ => None,
        }
    }

    /// What Laravel's size rules measure: the number itself for numeric fields, otherwise the
    /// length in characters.
    fn size(&self, numeric: bool) -> f64 {
        match (numeric, self.number(), self.state) {
            (true, Some(number), _) => number,
            (_, _, Value::String(text)) => text.chars().count() as f64,
            (_, _, Value::Array(items)) => items.len() as f64,
            (_, Some(number), _) => number.to_string().chars().count() as f64,
            _ => 0.0,
        }
    }

    async fn passes(&self, rule: Rule) -> Result<bool> {
        let input = Map::from_iter([("value".to_owned(), self.state.clone())]);

        match Rules::new().field("value", [rule]).validate(&input).await {
            Ok(()) => Ok(true),
            Err(ValidationError::Invalid(_)) => Ok(false),
            Err(ValidationError::Failed(error)) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn rules(state: &Value, run: impl FnOnce(&mut Check<'_>)) -> Vec<String> {
        let mut check = Check::new("quantity", state);
        run(&mut check);
        check.into_failures().into_iter().map(|failure| failure.rule).collect()
    }

    #[test]
    fn required_fails_on_null_blank_text_and_empty_lists() {
        for state in [json!(null), json!("  "), json!([])] {
            assert_eq!(rules(&state, |check| check.required(true)), ["required"]);
        }
        assert!(rules(&json!(0), |check| check.required(true)).is_empty());
        assert!(rules(&json!(null), |check| check.required(false)).is_empty());
    }

    #[test]
    fn size_rules_compare_numbers_or_lengths() {
        assert_eq!(rules(&json!(150), |check| check.max(Number::from(100), true)), ["max"]);
        assert!(rules(&json!("50"), |check| check.max(Number::from(100), true)).is_empty());
        assert_eq!(rules(&json!(0), |check| check.min(Number::from(1), true)), ["min"]);
        assert_eq!(rules(&json!("Too long"), |check| check.max_length(5)), ["max"]);
        assert!(rules(&json!("Fine"), |check| check.max_length(5)).is_empty());
        // Without `numeric()`, Laravel measures the length of the text, not its value.
        assert!(rules(&json!("150"), |check| check.max(Number::from(100), false)).is_empty());
    }

    #[test]
    fn type_rules_tell_text_from_numbers() {
        assert_eq!(rules(&json!(123), |check| check.string()), ["string"]);
        assert!(rules(&json!("012345"), |check| check.string()).is_empty());
        assert_eq!(rules(&json!("hello"), |check| check.numeric()), ["numeric"]);
        assert!(rules(&json!("123.45"), |check| check.numeric()).is_empty());
    }

    #[test]
    fn messages_name_the_attribute() {
        let state = json!(null);
        let mut check = Check::new("title", &state);
        check.required(true);

        assert_eq!(check.into_failures()[0].message, "The title field is required.");
    }
}
