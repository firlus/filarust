//! Utilities a schema makes available to closures.

use std::sync::Arc;

use filament_support::{FromScope, Scope};
use laravel::Result;
use serde_json::Value;

/// Reads the state of other components in the same schema, like PHP's `Get $get`.
///
/// Paths are relative to the schema's state path: on a schema at `data`, `get.value("name")`
/// reads the host's `data.name`.
#[derive(Clone)]
pub struct Get {
    state: Arc<Value>,
    container_path: String,
}

impl Get {
    pub(crate) fn new(state: Arc<Value>, container_path: String) -> Self {
        Self { state, container_path }
    }

    /// The state at `path`, or `Null` when nothing is there.
    pub fn value(&self, path: &str) -> Value {
        self.container_path
            .split('.')
            .chain(path.split('.'))
            .filter(|segment| !segment.is_empty())
            .try_fold(&*self.state, |value, segment| match value {
                Value::Array(items) => items.get(segment.parse::<usize>().ok()?),
                other => other.get(segment),
            })
            .cloned()
            .unwrap_or(Value::Null)
    }

    /// The state at `path` as text, when it is a string.
    pub fn string(&self, path: &str) -> Option<String> {
        match self.value(path) {
            Value::String(text) => Some(text),
            _ => None,
        }
    }

    /// Whether the state at `path` holds something, like Laravel's `filled()`: not null, not a
    /// blank string, not an empty list.
    pub fn filled(&self, path: &str) -> bool {
        match self.value(path) {
            Value::Null => false,
            Value::String(text) => !text.trim().is_empty(),
            Value::Array(items) => !items.is_empty(),
            Value::Object(fields) => !fields.is_empty(),
            Value::Bool(_) | Value::Number(_) => true,
        }
    }
}

impl FromScope for Get {
    fn from_scope(scope: &Scope) -> Result<Self> {
        scope.expect::<Self>().cloned()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn paths_are_relative_to_the_schemas_state() {
        let state = Arc::new(json!({ "data": { "name": "Michi", "tags": ["a"], "blank": "  " }, "other": 1 }));
        let get = Get::new(Arc::clone(&state), "data".into());

        assert_eq!(get.value("name"), json!("Michi"));
        assert_eq!(get.value("tags.0"), json!("a"));
        assert_eq!(get.value("other"), Value::Null);
        assert_eq!(get.string("name").as_deref(), Some("Michi"));
        assert!(get.filled("name") && get.filled("tags"));
        assert!(!get.filled("blank") && !get.filled("missing"));

        assert_eq!(Get::new(state, String::new()).value("other"), json!(1));
    }
}
