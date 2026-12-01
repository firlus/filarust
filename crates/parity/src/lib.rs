//! Compares HTML rendered by the port with the golden output of the PHP oracle
//! (`parity/golden/*.json`, written by `php artisan oracle:dump`).
//!
//! HTML is compared as a tree, not as text: whitespace between elements, attribute order and
//! class order don't matter, everything else does.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use scraper::{ElementRef, Html, Node};
use serde_json::Value;

/// One render the oracle recorded: the HTML and the schema state behind it.
#[derive(Debug, Clone)]
pub struct Render {
    /// The canonical form of the oracle's HTML; compare it with [`normalize`]d output.
    pub html: String,
    pub data: Value,
    /// Validation messages by property path.
    pub errors: BTreeMap<String, Vec<String>>,
    /// Every property of the Livewire component, with Livewire's wire encoding removed.
    pub state: Value,
    /// The effects of the request behind this render, with the component's id as `{id}`.
    pub effects: Value,
    id: String,
}

impl Render {
    /// The canonical HTML of a partial the request sent in its `partials` effect.
    ///
    /// # Panics
    ///
    /// Panics when the request sent no such partial.
    pub fn partial(&self, name: &str) -> String {
        let html = self.effects["partials"][name].as_str().unwrap_or_else(|| panic!("the oracle sent no partial `{name}`"));
        normalize(html, "{id}")
    }

    /// The events the request dispatched to the browser.
    pub fn dispatches(&self) -> Value {
        self.effects.get("dispatches").cloned().unwrap_or_else(|| Value::Array(Vec::new()))
    }

    /// The id the oracle's component had, which `effects` shows as `{id}`.
    pub fn id(&self) -> &str {
        &self.id
    }
}

/// Removes Livewire's `[contents, {"s": ...}]` tuples from snapshot data, and turns the empty
/// lists PHP writes for empty maps into nothing a comparison can trip over.
fn hydrate(value: &Value) -> Value {
    match value {
        Value::Array(tuple) if matches!(tuple.as_slice(), [_, Value::Object(meta)] if meta.contains_key("s")) => {
            hydrate(&tuple[0])
        }
        Value::Array(items) => Value::Array(items.iter().map(hydrate).collect()),
        Value::Object(fields) => Value::Object(fields.iter().map(|(name, value)| (name.clone(), hydrate(value))).collect()),
        scalar => scalar.clone(),
    }
}

fn with_placeholder(value: &Value, id: &str) -> Value {
    serde_json::from_str(&value.to_string().replace(id, "{id}")).expect("replacing the id keeps the JSON valid")
}

/// A fixture's golden renders: the first render, then one per step.
#[derive(Debug, Clone)]
pub struct Golden {
    /// The Livewire component name the oracle used.
    pub name: String,
    pub renders: Vec<Render>,
}

/// Loads `parity/golden/<fixture>.json`.
///
/// # Panics
///
/// Panics when the file is missing or malformed; regenerate it with `php artisan oracle:dump`.
pub fn golden(fixture: &str) -> Golden {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../parity/golden").join(format!("{fixture}.json"));
    let contents = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("can't read {}: {error}", path.display()));
    let golden: Value = serde_json::from_str(&contents).unwrap_or_else(|error| panic!("{} is not JSON: {error}", path.display()));
    let id = golden["id"].as_str().expect("the golden file should record the component id");

    Golden {
        name: golden["name"].as_str().expect("the golden file should record the component name").to_owned(),
        renders: golden["renders"]
            .as_array()
            .expect("the golden file should hold renders")
            .iter()
            .map(|render| Render {
                html: normalize(render["html"].as_str().expect("a render should hold HTML"), id),
                data: render["data"].clone(),
                // PHP writes an empty error bag as `[]`.
                errors: serde_json::from_value(render["errors"].clone()).unwrap_or_default(),
                state: hydrate(&render["state"]),
                effects: with_placeholder(&render["effects"], id),
                id: id.to_owned(),
            })
            .collect(),
    }
}

/// The canonical form of a component's HTML: one line per element or text node, attributes and
/// classes sorted, whitespace collapsed, and the component's id replaced by `{id}`.
///
/// Left out because they differ for reasons a render can't control: the snapshot and effects on
/// the root element, the key Livewire's PHP test harness adds to it, and comments.
pub fn normalize(html: &str, id: &str) -> String {
    let fragment = Html::parse_fragment(html);
    let mut output = String::new();
    for child in fragment.root_element().children() {
        write_node(&mut output, child, id, 0);
    }
    output
}

fn write_node(output: &mut String, node: ego_tree::NodeRef<'_, Node>, id: &str, depth: usize) {
    let indent = "  ".repeat(depth);
    match node.value() {
        Node::Text(text) => {
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if !text.is_empty() {
                writeln!(output, "{indent}{}", text.replace(id, "{id}")).unwrap();
            }
        }
        Node::Element(_) => {
            let element = ElementRef::wrap(node).expect("an element node");
            let mut attributes: Vec<(String, String)> = element
                .value()
                .attrs()
                .filter(|(name, value)| {
                    !matches!(*name, "wire:snapshot" | "wire:effects") && !(*name == "wire:key" && value.starts_with("lw-"))
                })
                .map(|(name, value)| {
                    let value = if name.starts_with("x-") {
                        // Alpine expressions are JavaScript: line breaks and indentation don't matter.
                        value.split_whitespace().collect::<Vec<_>>().join(" ")
                    } else if name == "class" {
                        let mut classes: Vec<&str> = value.split_whitespace().collect();
                        classes.sort_unstable();
                        classes.join(" ")
                    } else {
                        value.trim().to_owned()
                    };
                    (name.to_owned(), value.replace(id, "{id}"))
                })
                .collect();
            attributes.sort();

            write!(output, "{indent}<{}", element.value().name()).unwrap();
            for (name, value) in attributes {
                write!(output, " {name}={value:?}").unwrap();
            }
            output.push_str(">\n");
            for child in node.children() {
                write_node(output, child, id, depth + 1);
            }
        }
        _ => {}
    }
}

/// Asserts that two canonical HTML strings are equal, printing the first differing line.
///
/// # Panics
///
/// Panics when they differ.
#[track_caller]
pub fn assert_same_html(actual: &str, expected: &str) {
    if actual == expected {
        return;
    }

    let line = actual.lines().zip(expected.lines()).position(|(actual, expected)| actual != expected);
    let line = line.unwrap_or_else(|| actual.lines().count().min(expected.lines().count()));
    panic!(
        "HTML differs from the oracle at line {}:\n  port:   {}\n  oracle: {}\n\n--- port ---\n{actual}\n--- oracle ---\n{expected}",
        line + 1,
        actual.lines().nth(line).unwrap_or("<end>"),
        expected.lines().nth(line).unwrap_or("<end>"),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting_and_order_do_not_matter() {
        let one = normalize("<div class=\"b a\" id=\"x\" wire:id=\"abc\">\n  <p>Hello   world</p>\n</div>", "abc");
        let two = normalize("<div wire:id=\"zzz\" id=\"x\" class=\"a b\"><p>\nHello world </p></div>", "zzz");

        assert_eq!(one, two);
        assert_eq!(one, "<div class=\"a b\" id=\"x\" wire:id=\"{id}\">\n  <p>\n    Hello world\n");
    }

    #[test]
    fn content_and_structure_do_matter() {
        let base = normalize("<div><p>Hello</p></div>", "id");

        assert_ne!(base, normalize("<div><p>Goodbye</p></div>", "id"));
        assert_ne!(base, normalize("<div><span>Hello</span></div>", "id"));
        assert_ne!(base, normalize("<div><p class=\"x\">Hello</p></div>", "id"));
    }

    #[test]
    fn harness_only_attributes_are_ignored() {
        let oracle = normalize("<div wire:key=\"lw-1-0\" wire:snapshot=\"{}\" wire:effects=\"[]\"><i wire:key=\"abc.x\"></i></div>", "abc");

        assert_eq!(oracle, "<div>\n  <i wire:key=\"{id}.x\">\n");
    }
}
