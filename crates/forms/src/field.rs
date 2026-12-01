//! The markup every field shares: wrapper, label, required mark and error message.

use filarust_schemas::ComponentContext;
use filarust_support::html::e;

pub(crate) struct Field<'a> {
    pub context: &'a ComponentContext<'a>,
    pub label: &'a str,
    pub required: bool,
    /// A class the field adds to the wrapper, such as `fi-fo-select-wrp`.
    pub wrapper_class: Option<&'a str>,
    /// The field's own control, from its `fi-input-wrp` element inwards.
    pub control: String,
}

/// The id of the element that holds a field's error message.
pub(crate) fn error_id(key: &str) -> String {
    format!("{key}-error")
}

/// The capitalised, spaced form of a name, as Filament labels things: `first_name` → "First name".
pub(crate) fn label_from(name: &str) -> String {
    let words = name.rsplit('.').next().unwrap_or(name).replace(['-', '_'], " ");
    let mut characters = words.chars();

    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

/// The name validation messages call a field by: its label, starting in lower case.
pub(crate) fn validation_attribute(label: &str) -> String {
    let mut characters = label.chars();

    match characters.next() {
        Some(first) => first.to_lowercase().chain(characters).collect(),
        None => String::new(),
    }
}

impl Field<'_> {
    pub(crate) fn to_html(&self) -> String {
        let key = self.context.key;
        let required_mark = if self.required {
            r#"<sup aria-hidden="true" class="fi-fo-field-label-required-mark">*</sup>"#
        } else {
            ""
        };
        let error = match self.context.errors.first() {
            Some(message) => format!(
                r#"<p id="{}" data-validation-error class="fi-fo-field-wrp-error-message">{}</p>"#,
                e(&error_id(key)),
                e(message)
            ),
            None => String::new(),
        };
        let wrapper_class = match self.wrapper_class {
            Some(class) => format!("{class} fi-fo-field"),
            None => "fi-fo-field".to_owned(),
        };

        format!(
            concat!(
                r#"<div data-field-wrapper class="{wrapper_class}">"#,
                r#"<div class="fi-fo-field-label-col"><div class="fi-fo-field-label-ctn">"#,
                r#"<label for="{id}" class="fi-fo-field-label"><span class="fi-fo-field-label-content">{label}{required_mark}</span></label>"#,
                r#"</div></div>"#,
                r#"<div class="fi-fo-field-content-col">{control}{error}</div></div>"#,
            ),
            wrapper_class = wrapper_class,
            id = e(key),
            label = e(self.label),
            required_mark = required_mark,
            control = self.control,
            error = error,
        )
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
        assert_eq!(validation_attribute("First name"), "first name");
    }
}
