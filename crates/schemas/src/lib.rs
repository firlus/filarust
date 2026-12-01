//! Schemas: trees of components rendered on a Livewire host.
//!
//! A schema is rebuilt from code on every request and reads its state from the host's
//! properties, as in Filament PHP.

pub mod actions;
mod utilities;

use std::sync::Arc;

use filarust_support::{Record, Relationship, Scope};
use filarust_support::evaluation::BoxFuture;
use filarust_support::html::{Attributes, js};
use laravel::view::Html;
use laravel::{Result, abort_with};
use serde::Serialize;
use serde_json::{Map, Value, json};

pub use crate::utilities::Get;

/// The Livewire component a schema is rendered on: its id and its current properties.
#[derive(Clone)]
pub struct Livewire {
    id: String,
    state: Arc<Value>,
    errors: livewire::Errors,
}

impl Livewire {
    /// Captures the host from inside its `render`.
    ///
    /// # Errors
    ///
    /// Fails when the component can't be serialised.
    pub fn new(context: &livewire::Context<'_>, component: &impl Serialize) -> Result<Self> {
        let state = serde_json::to_value(component)
            .map_err(|error| abort_with(500, format!("The schema's Livewire component can't be serialised: {error}")))?;

        Ok(Self { id: context.id().to_owned(), state: Arc::new(state), errors: context.errors().clone() })
    }

    /// Captures the host from inside one of its methods, to render part of it.
    ///
    /// # Errors
    ///
    /// Fails when the component can't be serialised.
    pub fn during_call(effects: &livewire::Effects, component: &impl Serialize) -> Result<Self> {
        let state = serde_json::to_value(component)
            .map_err(|error| abort_with(500, format!("The schema's Livewire component can't be serialised: {error}")))?;

        Ok(Self { id: effects.id().to_owned(), state: Arc::new(state), errors: effects.errors().clone() })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// A property of the component by dotted path, or `Null` when nothing is there. Closures
    /// take `Livewire` to read the host, as PHP closures use `$livewire` or `$this`.
    pub fn get(&self, path: &str) -> Value {
        path.split('.')
            .try_fold(&*self.state, |value, segment| match value {
                Value::Array(items) => items.get(segment.parse::<usize>().ok()?),
                other => other.get(segment),
            })
            .cloned()
            .unwrap_or(Value::Null)
    }
}

impl filarust_support::FromScope for Livewire {
    fn from_scope(scope: &Scope) -> Result<Self> {
        scope.expect::<Self>().cloned()
    }
}

/// What a component is given to render itself.
pub struct ComponentContext<'a> {
    /// The component's key from the root of the page, such as `form.title`.
    pub key: &'a str,
    /// Where the component's state lives on the host, such as `data.title`.
    pub state_path: &'a str,
    pub livewire_id: &'a str,
    /// The validation messages for this component, if its last validation failed.
    pub errors: &'a [String],
}

/// One rule a component's state broke.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// The rule's Laravel name, such as `required` or `max`.
    pub rule: String,
    pub message: String,
}

/// Something that can be placed in a schema.
pub trait Component: Send + Sync {
    /// The component's name, which keys it and its state within its container.
    fn name(&self) -> &str;

    /// Gives the component the utilities its closures can ask for. A component that was never
    /// attached evaluates its closures with none.
    fn attach(&mut self, scope: Arc<Scope>);

    fn is_visible(&self) -> BoxFuture<'_, Result<bool>>;

    /// The component's own HTML, without the grid cell the schema wraps it in.
    fn to_html<'a>(&'a self, context: &'a ComponentContext<'a>) -> BoxFuture<'a, Result<String>>;

    /// The rules the component's state breaks. Hidden components are not asked.
    fn validate<'a>(&'a self, state: &'a Value) -> BoxFuture<'a, Result<Vec<Failure>>> {
        let _ = state;
        Box::pin(async { Ok(Vec::new()) })
    }

    /// The methods the browser may call on the component through its schema.
    fn exposed_methods(&self) -> &'static [&'static str] {
        &[]
    }

    /// The state the component starts with when its schema is filled.
    fn default_state(&self) -> Value {
        Value::Null
    }
}

/// A Livewire component with a form, so tests and helpers can find the schema and its state.
pub trait HasSchemas {
    fn form(&self) -> Schema;
}

/// Boxes components of different types into the list [`Schema::components`] takes.
#[macro_export]
macro_rules! components {
    ($($component:expr),* $(,)?) => {
        ::std::vec![$(::std::boxed::Box::new($component) as ::std::boxed::Box<dyn $crate::Component>),*]
    };
}

/// The model a schema edits, as closures and relationship-backed fields see it.
#[derive(Debug, Clone, Copy)]
pub struct ModelInfo {
    pub table: &'static str,
    pub relationships: &'static [Relationship],
}

impl ModelInfo {
    pub fn relationship(&self, name: &str) -> Option<&'static Relationship> {
        self.relationships.iter().find(|relationship| relationship.name == name)
    }
}

/// A tree of components and where its state lives on the host.
pub struct Schema {
    key: String,
    state_path: Option<String>,
    model: Option<ModelInfo>,
    components: Vec<Box<dyn Component>>,
}

impl Schema {
    /// A schema with the key `form`.
    pub fn make() -> Self {
        Self { key: "form".to_owned(), state_path: None, model: None, components: Vec::new() }
    }

    /// The name the browser addresses the schema by.
    #[must_use]
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    #[must_use]
    pub fn components(mut self, components: Vec<Box<dyn Component>>) -> Self {
        self.components = components;
        self
    }

    /// The host property that holds the schema's state, such as `data`.
    #[must_use]
    pub fn state_path(mut self, path: impl Into<String>) -> Self {
        self.state_path = Some(path.into());
        self
    }

    /// The model the schema edits. PHP: `->model(Post::class)`.
    #[must_use]
    pub fn model<M: Record>(mut self) -> Self {
        self.model = Some(ModelInfo { table: M::TABLE, relationships: M::RELATIONSHIPS });
        self
    }

    fn scope(&self, get: Get, livewire: Livewire) -> Arc<Scope> {
        let scope = Scope::new().with(get).with(livewire);

        Arc::new(match self.model {
            Some(model) => scope.with(model),
            None => scope,
        })
    }

    pub fn get_state_path(&self) -> Option<&str> {
        self.state_path.as_deref()
    }

    /// Validates the schema against its host and returns its state.
    ///
    /// # Errors
    ///
    /// When a visible component's state breaks a rule, the messages are recorded in `effects`
    /// under each component's state path and the returned error ends the method as a validation
    /// failure. Errors from an earlier validation of this schema are cleared either way.
    pub async fn get_state(
        mut self,
        host: &impl Serialize,
        effects: &mut livewire::Effects,
    ) -> Result<Map<String, Value>> {
        let host = serde_json::to_value(host)
            .map_err(|error| abort_with(500, format!("The schema's Livewire component can't be serialised: {error}")))?;
        let host = Arc::new(host);
        let container_path = self.state_path.clone().unwrap_or_default();
        let get = Get::new(Arc::clone(&host), container_path.clone());
        let livewire = Livewire { id: effects.id().to_owned(), state: Arc::clone(&host), errors: effects.errors().clone() };
        let scope = self.scope(get.clone(), livewire);

        let mut state = Map::new();
        let mut errors = livewire::Errors::new();
        let mut paths = Vec::with_capacity(self.components.len());
        for component in &mut self.components {
            component.attach(Arc::clone(&scope));
            let path = join(&container_path, component.name());
            let value = get.value(component.name());
            if component.is_visible().await? {
                let failures = component.validate(&value).await?;
                if !failures.is_empty() {
                    errors.insert(path.clone(), failures.into_iter().map(|failure| failure.message).collect());
                }
                state.insert(component.name().to_owned(), value);
            }
            paths.push(path);
        }

        effects.clear_errors(paths.iter().map(String::as_str));
        if errors.is_empty() { Ok(state) } else { Err(effects.invalid(errors)) }
    }

    /// The state of a freshly filled schema: every component at its default.
    pub fn default_state(&self) -> Map<String, Value> {
        self.components.iter().map(|component| (component.name().to_owned(), component.default_state())).collect()
    }

    /// Renders the schema for its host.
    ///
    /// # Errors
    ///
    /// Fails when a component's closure fails.
    pub async fn to_html(mut self, livewire: &Livewire) -> Result<Html> {
        let container_path = self.state_path.clone().unwrap_or_default();
        let scope = self.scope(Get::new(Arc::clone(&livewire.state), container_path.clone()), livewire.clone());

        let attributes = Attributes::new()
            .set("x-data", format!("filamentSchema({{ livewireId: '{}', schemaKey: '{}' }})", livewire.id, self.key))
            .set("x-on:form-validation-error.window", "handleFormValidationError")
            .set("x-on:reset-schema-component-state.window", "handleClientSideStateReset")
            .set("class", "fi-grid fi-sc fi-sc-has-gap")
            .set("style", "--cols-default: repeat(1, minmax(0, 1fr));");

        let mut html = format!("<div{attributes}>");
        for component in &mut self.components {
            component.attach(Arc::clone(&scope));
            let key = format!("{}.{}", self.key, component.name());
            let state_path = join(&container_path, component.name());
            let visible = component.is_visible().await?;

            let mut cell = Attributes::new().set("wire:partial", format!("schema-component::{key}"));
            if visible {
                let alpine = json!({ "key": key, "exposedMethods": component.exposed_methods(), "path": state_path, "containerPath": container_path });
                cell = cell.set("x-data", format!("filamentSchemaComponent({})", js(&alpine)));
            }
            cell = cell
                .set("wire:key", format!("{}.{key}", livewire.id))
                .class([("fi-grid-col", true), ("fi-hidden", !visible)])
                .set("style", "--col-span-default: span 1 / span 1;");

            html.push_str(&format!("<div{cell}>"));
            if visible {
                let errors = livewire.errors.get(&state_path).map(Vec::as_slice).unwrap_or_default();
                let context =
                    ComponentContext { key: &key, state_path: &state_path, livewire_id: &livewire.id, errors };
                html.push_str("<div class=\"fi-sc-component\">");
                html.push_str(&component.to_html(&context).await?);
                html.push_str("</div>");
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");

        Ok(Html::raw(html))
    }
}

fn join(container: &str, name: &str) -> String {
    if container.is_empty() { name.to_owned() } else { format!("{container}.{name}") }
}
