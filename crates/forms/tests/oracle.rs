//! Renders the same fixtures as the PHP oracle (`parity/oracle/app/Oracle`) and compares the
//! HTML and state with its golden output.

use filament_forms::TextInput;
use filament_parity::{assert_same_html, golden, normalize};
use filament_schemas::{Get, Schema, components};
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
        let form = self.form().to_html(&filament_schemas::Livewire::new(context, self)?).await?;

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
        let form = self.form().to_html(&filament_schemas::Livewire::new(context, self)?).await?;

        Ok(Html::raw(format!("<div>{form}</div>")))
    }
}

fn configure() -> ApplicationBuilder {
    Application::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_providers(|providers| {
        providers.add(LivewireServiceProvider::new().component::<TextInputHost>().component::<ClosureHost>());
    })
}

fn create() -> Application {
    configure().create()
}

#[track_caller]
fn assert_matches_oracle<C: Component>(component: &Testable<C>, expected: &filament_parity::Render) {
    assert_same_html(&normalize(component.html(), component.id()), &expected.html);
    assert_eq!(component.get("data"), Some(expected.data.clone()), "schema state");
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
