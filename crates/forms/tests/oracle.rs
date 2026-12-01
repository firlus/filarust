//! Renders the same fixtures as the PHP oracle (`parity/oracle/app/Oracle`) and compares the
//! HTML and state with its golden output.

use filarust_fixtures::models::{Post, User};
use filarust_forms::{Select, TextInput};
use filarust_parity::{assert_same_html, golden, normalize};
use filarust_schemas::{Get, Schema, components};
use livewire::Effects;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel::view::Html;
use livewire::testing::Testable;
use livewire::{Component, Context, LivewireServiceProvider};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// PHP: `App\Oracle\TextInputHost`.
#[derive(Default, Serialize, Deserialize)]
struct TextInputHost {
    data: Map<String, Value>,
}

impl TextInputHost {
    fn form(&self) -> Schema {
        Schema::make().components(components![TextInput::make("title").required().max_length(255)]).state_path("data")
    }
}

impl Component for TextInputHost {
    const NAME: &'static str = "app.oracle.text-input-host";

    async fn mount(&mut self) -> laravel::Result<()> {
        self.data = self.form().default_state();
        Ok(())
    }

    async fn render(&self, context: &Context<'_>) -> laravel::Result<Html> {
        let form = self.form().to_html(&filarust_schemas::Livewire::new(context, self)?).await?;

        Ok(Html::raw(format!("<div>{form}</div>")))
    }
}

/// PHP: `App\Oracle\ClosureHost`.
#[derive(Default, Serialize, Deserialize)]
struct ClosureHost {
    data: Map<String, Value>,
}

impl ClosureHost {
    fn form(&self) -> Schema {
        Schema::make()
            .components(components![
                TextInput::make("name").live(),
                TextInput::make("nickname")
                    .visible(|get: Get| get.filled("name"))
                    .label(async |get: Get| format!("Nickname for {}", get.string("name").unwrap_or_default())),
            ])
            .state_path("data")
    }
}

impl Component for ClosureHost {
    const NAME: &'static str = "app.oracle.closure-host";

    async fn mount(&mut self) -> laravel::Result<()> {
        self.data = self.form().default_state();
        Ok(())
    }

    async fn render(&self, context: &Context<'_>) -> laravel::Result<Html> {
        let form = self.form().to_html(&filarust_schemas::Livewire::new(context, self)?).await?;

        Ok(Html::raw(format!("<div>{form}</div>")))
    }
}

/// PHP: `App\Oracle\ValidationHost`.
#[derive(Default, Serialize, Deserialize)]
struct ValidationHost {
    data: Map<String, Value>,
}

impl ValidationHost {
    fn form(&self) -> Schema {
        Schema::make()
            .components(components![
                TextInput::make("title").required().max_length(5),
                TextInput::make("email").email(),
            ])
            .state_path("data")
    }
}

impl Component for ValidationHost {
    const NAME: &'static str = "app.oracle.validation-host";

    async fn mount(&mut self) -> laravel::Result<()> {
        self.data = self.form().default_state();
        Ok(())
    }

    async fn render(&self, context: &Context<'_>) -> laravel::Result<Html> {
        let form = self.form().to_html(&filarust_schemas::Livewire::new(context, self)?).await?;

        Ok(Html::raw(format!("<div>{form}</div>")))
    }

    async fn call(&mut self, method: &str, _: &[Value], effects: &mut Effects) -> laravel::Result<Value> {
        match method {
            "save" => {
                self.form().get_state(self, effects).await?;
                Ok(Value::Null)
            }
            _ => Err(livewire::unknown_method(Self::NAME, method)),
        }
    }
}

/// PHP: `App\Oracle\SelectHost`.
#[derive(Default, Serialize, Deserialize)]
struct SelectHost {
    data: Map<String, Value>,
}

impl SelectHost {
    fn form(&self) -> Schema {
        Schema::make()
            .components(components![
                Select::make("author_id").relationship("author", "name"),
                TextInput::make("title").visible(async || -> laravel::Result<bool> { Ok(User::query().count().await? > 2) }),
            ])
            .model::<Post>()
            .state_path("data")
    }
}

impl Component for SelectHost {
    const NAME: &'static str = "app.oracle.select-host";

    async fn mount(&mut self) -> laravel::Result<()> {
        self.data = self.form().default_state();
        Ok(())
    }

    async fn render(&self, context: &Context<'_>) -> laravel::Result<Html> {
        let form = self.form().to_html(&filarust_schemas::Livewire::new(context, self)?).await?;

        Ok(Html::raw(format!("<div>{form}</div>")))
    }
}

fn configure() -> ApplicationBuilder {
    let app = Application::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_providers(|providers| {
        providers.add(LivewireServiceProvider::new().component::<TextInputHost>().component::<ClosureHost>().component::<ValidationHost>().component::<SelectHost>());
    });

    filarust_fixtures::with_database(app)
}

fn create() -> Application {
    configure().create()
}

#[track_caller]
fn assert_matches_oracle<C: Component>(component: &Testable<C>, expected: &filarust_parity::Render) {
    assert_same_html(&normalize(component.html(), component.id()), &expected.html);
    assert_eq!(component.get("data"), Some(expected.data.clone()), "schema state");
    assert_eq!(component.errors(), &expected.errors, "validation errors");
}

#[laravel::test(app = create)]
async fn a_text_input_renders_like_filament(_app: Application) -> laravel::Result<()> {
    let golden = golden("TextInputHost");
    assert_eq!(golden.name, TextInputHost::NAME);

    let component = livewire::testing::test(TextInputHost::default()).await?;
    assert_matches_oracle(&component, &golden.renders[0]);

    let component = component.set("data.title", "Hello").await?;
    assert_matches_oracle(&component, &golden.renders[1]);

    Ok(())
}

#[laravel::test(app = create)]
async fn closures_read_other_fields_like_filament(_app: Application) -> laravel::Result<()> {
    let golden = golden("ClosureHost");
    assert_eq!(golden.name, ClosureHost::NAME);

    let component = livewire::testing::test(ClosureHost::default()).await?;
    assert_matches_oracle(&component, &golden.renders[0]);

    let component = component.set("data.name", "Michi").await?.assert_see("Nickname for Michi");
    assert_matches_oracle(&component, &golden.renders[1]);

    Ok(())
}

#[laravel::test(app = create)]
async fn validation_errors_render_like_filament(_app: Application) -> laravel::Result<()> {
    let golden = golden("ValidationHost");
    assert_eq!(golden.name, ValidationHost::NAME);

    let component = livewire::testing::test(ValidationHost::default()).await?;
    assert_matches_oracle(&component, &golden.renders[0]);

    // A required field left empty and an invalid email address.
    let component = component.set("data.email", "not-an-email").await?.call("save", []).await?;
    assert_matches_oracle(&component, &golden.renders[1]);

    // Too long; the email error goes away.
    let component = component.set("data.title", "Too long").await?.set("data.email", "a@example.com").await?;
    let component = component.call("save", []).await?;
    assert_matches_oracle(&component, &golden.renders[2]);

    let component = component.set("data.title", "Fine").await?.call("save", []).await?.assert_has_no_errors();
    assert_matches_oracle(&component, &golden.renders[3]);

    Ok(())
}

#[laravel::test(app = create)]
async fn a_relationship_select_and_a_database_closure_render_like_filament(_app: Application) -> laravel::Result<()> {
    let golden = golden("SelectHost");
    assert_eq!(golden.name, SelectHost::NAME);

    // The oracle's `seed()`: three users, so ids are 1, 2 and 3.
    for name in ["Zoe", "Adam", "Michi"] {
        User::factory().state(move |user, _| user.name(name).email(format!("{}@example.com", name.to_lowercase()))).create().await?;
    }

    let component = livewire::testing::test(SelectHost::default()).await?;
    assert_matches_oracle(&component, &golden.renders[0]);

    let component = component.set("data.author_id", 2).await?;
    assert_matches_oracle(&component, &golden.renders[1]);

    Ok(())
}

#[laravel::test(app = create)]
async fn the_database_closure_hides_the_field_when_there_are_too_few_users(_app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    livewire::testing::test(SelectHost::default()).await?.assert_dont_see("for=\"form.title\"").assert_see("for=\"form.author_id\"");

    Ok(())
}
