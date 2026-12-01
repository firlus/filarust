//! One page with a form, validation, a relationship select and an action with a modal.

use filarust_fixtures::models::{Post, User};
use filarust_forms::{Select, TextInput};
use filarust_schemas::actions::{self, Action, HasActions, MountedAction};
use filarust_schemas::{HasSchemas, Schema, components};
use laravel::view::Html;
use livewire::{Component, Context, Effects};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playground {
    data: Map<String, Value>,
    saved: Option<String>,
    mounted_actions: Vec<MountedAction>,
}

impl HasSchemas for Playground {
    fn form(&self) -> Schema {
        Schema::make()
            .components(components![
                TextInput::make("title").required().max_length(5),
                Select::make("author_id").relationship("author", "name"),
            ])
            .model::<Post>()
            .state_path("data")
    }
}

impl HasActions for Playground {
    fn actions(&self) -> Vec<Action> {
        vec![Action::make("rename").schema(components![TextInput::make("name").required()])]
    }

    fn mounted_actions(&self) -> &[MountedAction] {
        &self.mounted_actions
    }

    fn mounted_actions_mut(&mut self) -> &mut Vec<MountedAction> {
        &mut self.mounted_actions
    }

    async fn call_action(&mut self, name: &str, data: Map<String, Value>, _: &mut Effects) -> laravel::Result<()> {
        match name {
            "rename" => self.saved = Some(format!("Renamed to {}", data["name"].as_str().unwrap_or_default())),
            _ => return Err(livewire::unknown_method(Self::NAME, name)),
        }

        Ok(())
    }
}

impl Component for Playground {
    const NAME: &'static str = "playground";

    async fn mount(&mut self) -> laravel::Result<()> {
        self.data = self.form().default_state();
        Ok(())
    }

    async fn render(&self, context: &Context<'_>) -> laravel::Result<Html> {
        let livewire = filarust_schemas::Livewire::new(context, self)?;
        let form = self.form().to_html(&livewire).await?;

        Ok(Html::raw(format!(
            concat!(
                r#"<div style="max-width: 32rem; margin: 2rem auto; display: grid; gap: 1.5rem;">"#,
                r#"<form wire:submit="save" style="display: grid; gap: 1rem;">{form}"#,
                r#"<div><button type="submit" class="fi-btn fi-size-md fi-ac-btn-action" data-testid="save">Save</button></div></form>"#,
                r#"<p data-testid="saved">{saved}</p>"#,
                r#"<div>{action}</div>{modals}</div>"#,
            ),
            form = form,
            saved = livewire::escape(self.saved.as_deref().unwrap_or("Nothing saved yet.")),
            action = self.action("rename")?.to_html(),
            modals = actions::modals(self, &livewire).await?,
        )))
    }

    async fn call(&mut self, method: &str, params: &[Value], effects: &mut Effects) -> laravel::Result<Value> {
        if let Some(result) = actions::handle(self, method, params, effects).await {
            return result;
        }

        match method {
            "save" => {
                let data = self.form().get_state(self, effects).await?;
                self.saved = Some(format!("Saved {} for author {}", data["title"], data["author_id"]));
                Ok(Value::Null)
            }
            _ => Err(livewire::unknown_method(Self::NAME, method)),
        }
    }
}

/// `GET /`: the playground, in a document that loads Filament's styles and scripts.
pub async fn show() -> laravel::Result<Html> {
    // Give the select something to offer on a fresh database.
    if User::query().count().await? == 0 {
        for name in ["Zoe", "Adam", "Michi"] {
            User::factory().state(move |user, _| user.name(name).email(format!("{}@example.com", name.to_lowercase()))).create().await?;
        }
    }

    let playground = livewire::mount(Playground::default()).await?;
    let scripts = livewire::scripts()?;

    Ok(Html::raw(format!(
        concat!(
            r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">"#,
            r#"<title>filarust demo</title>"#,
            r#"<link rel="stylesheet" href="/fonts/filament/filament/inter/index.css">"#,
            r#"<link rel="stylesheet" href="/css/filament-colors.css">"#,
            r#"<link rel="stylesheet" href="/css/filament/filament/app.css">"#,
            r#"</head><body class="fi-body">{playground}"#,
            r#"<script>window.filamentData = []</script>"#,
            r#"<script src="/js/filament/actions/actions.js"></script>"#,
            r#"<script src="/js/filament/notifications/notifications.js"></script>"#,
            r#"<script src="/js/filament/schemas/schemas.js"></script>"#,
            r#"<script src="/js/filament/support/support.js"></script>"#,
            r#"<script src="/js/filament/tables/tables.js"></script>"#,
            r#"{scripts}</body></html>"#,
        ),
        playground = playground,
        scripts = scripts,
    )))
}
