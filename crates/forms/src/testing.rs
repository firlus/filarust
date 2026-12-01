//! Form helpers for component tests, the counterpart of Filament PHP's `TestsForms`.

use filarust_schemas::HasSchemas;
use laravel::Result;
use livewire::Component;
use livewire::testing::Testable;
use serde_json::Value;

/// Adds form helpers to [`Testable`] for components that have a form.
#[allow(async_fn_in_trait)]
pub trait TestsForms: Sized {
    /// Sets form fields by name, relative to the form's state path. PHP: `fillForm([...])`.
    async fn fill_form(self, state: Value) -> Result<Self>;

    /// Asserts that each named field has a validation error. PHP: `assertHasFormErrors([...])`.
    #[track_caller]
    fn assert_has_form_errors(self, fields: &[&str]) -> Self;

    /// Asserts that no field of the form has a validation error. PHP: `assertHasNoFormErrors()`.
    #[track_caller]
    fn assert_has_no_form_errors(self) -> Self;
}

fn path<C: Component + HasSchemas>(component: &Testable<C>, field: &str) -> String {
    match component.instance().form().get_state_path() {
        Some(state_path) => format!("{state_path}.{field}"),
        None => field.to_owned(),
    }
}

impl<C: Component + HasSchemas> TestsForms for Testable<C> {
    async fn fill_form(self, state: Value) -> Result<Self> {
        let Value::Object(fields) = state else { panic!("`fill_form` takes a JSON object of field names and values") };
        let values: Vec<(String, Value)> =
            fields.into_iter().map(|(field, value)| (path(&self, &field), value)).collect();

        self.set_many(values).await
    }

    fn assert_has_form_errors(self, fields: &[&str]) -> Self {
        for field in fields {
            let path = path(&self, field);
            assert!(self.errors().contains_key(&path), "expected a form error for `{field}`, got {:?}", self.errors());
        }
        self
    }

    fn assert_has_no_form_errors(self) -> Self {
        let prefix = path(&self, "");
        let errors: Vec<_> = self.errors().keys().filter(|path| path.starts_with(&prefix)).collect();
        assert!(errors.is_empty(), "expected no form errors, got {:?}", self.errors());
        self
    }
}
