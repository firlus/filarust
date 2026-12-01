use std::marker::PhantomData;

use filarust_forms::TextInput;
use filarust_schemas::{HasSchemas, Schema, components};
use laravel::Result;
use laravel::hash::PasswordHash;
use laravel::view::Html;
use livewire::{Component, Context, Effects, Errors};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::auth::{self, PanelUser};

/// A panel's sign-in page.
#[derive(Serialize, Deserialize)]
#[serde(bound = "")]
pub struct Login<U> {
    /// The id of the panel being signed in to.
    pub panel: String,
    pub data: Map<String, Value>,
    #[serde(skip)]
    user: PhantomData<fn() -> U>,
}

impl<U> Login<U> {
    pub fn for_panel(panel: impl Into<String>) -> Self {
        Self { panel: panel.into(), data: Map::new(), user: PhantomData }
    }
}

impl<U: PanelUser> HasSchemas for Login<U> {
    fn form(&self) -> Schema {
        Schema::make()
            .components(components![
                TextInput::make("email").label("Email address").email().required(),
                TextInput::make("password").password().required(),
            ])
            .state_path("data")
    }
}

impl<U: PanelUser> Component for Login<U> {
    const NAME: &'static str = "filament.auth.pages.login";
    const LOCKED: &'static [&'static str] = &["panel"];

    async fn mount(&mut self) -> Result<()> {
        self.data = self.form().default_state();
        Ok(())
    }

    async fn render(&self, context: &Context<'_>) -> Result<Html> {
        let form = self.form().to_html(&filarust_schemas::Livewire::new(context, self)?).await?;

        Ok(Html::raw(format!(
            r#"<div class="fi-simple-page"><h1 class="fi-simple-header-heading">Sign in</h1><form wire:submit="authenticate">{form}<button type="submit" class="fi-btn">Sign in</button></form></div>"#
        )))
    }

    async fn call(&mut self, method: &str, _: &[Value], effects: &mut Effects) -> Result<Value> {
        match method {
            "authenticate" => {
                let data = self.form().get_state(self, effects).await?;
                let email = data["email"].as_str().unwrap_or_default();
                let password = data["password"].as_str().unwrap_or_default();

                let user = U::find_by_email(email).await?;
                // Check a real hash even when there is no user, so the answer takes as long either way.
                let hash = match &user {
                    Some(user) => user.password_hash().clone(),
                    None => unknown_user_hash().await?,
                };
                let matches = laravel::hash::check(password, hash).await;
                let Some(user) = user.filter(|_| matches) else {
                    let message = "These credentials do not match our records.".to_owned();
                    return Err(effects.invalid(Errors::from([("data.email".to_owned(), vec![message])])));
                };

                auth::login(&self.panel, &user)?;
                effects.redirect(crate::panel(&self.panel).await?.get_url());

                Ok(Value::Null)
            }
            _ => Err(livewire::unknown_method(Self::NAME, method)),
        }
    }
}

/// The hash of a password nobody has, to compare against when the email address is unknown.
async fn unknown_user_hash() -> Result<PasswordHash> {
    static HASH: tokio::sync::OnceCell<PasswordHash> = tokio::sync::OnceCell::const_new();

    HASH.get_or_try_init(|| laravel::hash::make(laravel::str::random(40))).await.cloned()
}
