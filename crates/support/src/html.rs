//! Helpers for building HTML strings, mirroring what Filament PHP's renderers rely on.

use std::fmt::{self, Display, Write as _};

use serde::Serialize;

/// Escapes text for HTML content or a quoted attribute, like PHP's `e()`.
pub fn e(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#039;"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// The capitalised, spaced form of a name, as Filament labels things: `first_name` → "First name".
/// Only the last dotted segment counts.
pub fn label_from(name: &str) -> String {
    let words = name.rsplit('.').next().unwrap_or(name).replace(['-', '_'], " ");
    let mut characters = words.chars();

    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

/// A JavaScript expression that evaluates to `value`, safe inside an HTML attribute, like
/// Laravel's `Js::from()`: objects and arrays become `JSON.parse('...')`.
pub fn js(value: &impl Serialize) -> String {
    let json = serde_json::to_value(value).expect("the value should serialise to JSON");
    let encoded = hex_escaped(&json.to_string());

    if json.is_object() || json.is_array() { format!("JSON.parse('{encoded}')") } else { encoded }
}

/// JSON with the characters that could end an attribute or a script escaped as `\uXXXX`.
fn hex_escaped(json: &str) -> String {
    let mut escaped = String::with_capacity(json.len());
    for character in json.chars() {
        match character {
            '"' => escaped.push_str("\\u0022"),
            '\'' => escaped.push_str("\\u0027"),
            '<' => escaped.push_str("\\u003C"),
            '>' => escaped.push_str("\\u003E"),
            '&' => escaped.push_str("\\u0026"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// An element's attributes, in the order they were added.
#[derive(Debug, Default, Clone)]
pub struct Attributes {
    attributes: Vec<(String, Option<String>)>,
}

impl Attributes {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `name="value"`, escaping the value.
    #[must_use]
    pub fn set(mut self, name: &str, value: impl AsRef<str>) -> Self {
        self.attributes.push((name.to_owned(), Some(value.as_ref().to_owned())));
        self
    }

    /// Adds the attribute when there is a value for it.
    #[must_use]
    pub fn set_some(self, name: &str, value: Option<impl AsRef<str>>) -> Self {
        match value {
            Some(value) => self.set(name, value),
            None => self,
        }
    }

    /// Adds the attribute when `condition` holds.
    #[must_use]
    pub fn set_if(self, condition: bool, name: &str, value: impl AsRef<str>) -> Self {
        if condition { self.set(name, value) } else { self }
    }

    /// Adds an attribute without a value, such as `data-field-wrapper`.
    #[must_use]
    pub fn flag(mut self, name: &str) -> Self {
        self.attributes.push((name.to_owned(), None));
        self
    }

    /// Adds a `class` attribute from the classes whose condition holds.
    #[must_use]
    pub fn class<'a>(self, classes: impl IntoIterator<Item = (&'a str, bool)>) -> Self {
        let classes: Vec<&str> = classes.into_iter().filter_map(|(class, on)| on.then_some(class)).collect();
        if classes.is_empty() { self } else { self.set("class", classes.join(" ")) }
    }
}

impl Display for Attributes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (name, value) in &self.attributes {
            formatter.write_char(' ')?;
            formatter.write_str(name)?;
            if let Some(value) = value {
                write!(formatter, "=\"{}\"", e(value))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn text_is_escaped_like_php() {
        assert_eq!(e(r#"<a href="x">Tom & 'Jerry'</a>"#), "&lt;a href=&quot;x&quot;&gt;Tom &amp; &#039;Jerry&#039;&lt;/a&gt;");
    }

    #[test]
    fn objects_become_json_parse_expressions() {
        assert_eq!(js(&json!({ "key": "form.title" })), r"JSON.parse('{\u0022key\u0022:\u0022form.title\u0022}')");
        assert_eq!(js(&json!(["<a>", "it's"])), r"JSON.parse('[\u0022\u003Ca\u003E\u0022,\u0022it\u0027s\u0022]')");
        assert_eq!(js(&json!(5)), "5");
        assert_eq!(js(&json!(null)), "null");
    }

    #[test]
    fn attributes_render_in_order_and_escape_values() {
        let attributes = Attributes::new()
            .set("id", "a\"b")
            .flag("data-field-wrapper")
            .set_some("maxlength", Some("255"))
            .set_some("minlength", None::<&str>)
            .set_if(false, "disabled", "disabled")
            .class([("fi-input", true), ("fi-disabled", false)]);

        assert_eq!(attributes.to_string(), r#" id="a&quot;b" data-field-wrapper maxlength="255" class="fi-input""#);
    }
}
