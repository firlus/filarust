//! Renders the same fixtures as the PHP oracle (`parity/oracle/app/Oracle`) and compares the
//! HTML and state with its golden output.

use filarust_fixtures::models::{Post, User};
use filarust_forms::{Select, TextInput};
use filarust_parity::{assert_same_html, golden, normalize};
use filarust_schemas::actions::{self, Action, HasActions, MountedAction};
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

/// PHP: `App\Oracle\ActionHost`.
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ActionHost {
    saved: Option<String>,
    mounted_actions: Vec<MountedAction>,
}

impl HasActions for ActionHost {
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
            "rename" => self.saved = data["name"].as_str().map(str::to_owned),
            _ => return Err(livewire::unknown_method(Self::NAME, name)),
        }

        Ok(())
    }
}

impl Component for ActionHost {
    const NAME: &'static str = "app.oracle.action-host";

    async fn render(&self, context: &Context<'_>) -> laravel::Result<Html> {
        let livewire = filarust_schemas::Livewire::new(context, self)?;

        Ok(Html::raw(format!(
            r#"<div>{}<span data-testid="saved">{}</span>{}</div>"#,
            self.action("rename")?.to_html(),
            self.saved.as_deref().unwrap_or_default(),
            actions::modals(self, &livewire).await?,
        )))
    }

    async fn call(&mut self, method: &str, params: &[Value], effects: &mut Effects) -> laravel::Result<Value> {
        match actions::handle(self, method, params, effects).await {
            Some(result) => result,
            None => Err(livewire::unknown_method(Self::NAME, method)),
        }
    }
}

/// PHP: `App\Oracle\TextInputVariantsHost`.
#[derive(Default, Serialize, Deserialize)]
struct TextInputVariantsHost {
    data: Map<String, Value>,
}

impl TextInputVariantsHost {
    fn form(&self) -> Schema {
        Schema::make()
            .components(components![
                TextInput::make("amount").numeric().min_value(1).max_value(99.5),
                TextInput::make("quantity").integer(),
                TextInput::make("secret").password(),
                TextInput::make("phone").tel(),
                TextInput::make("website").url(),
                TextInput::make("query").input_type("search").placeholder("Search..."),
                TextInput::make("code").min_length(2).max_length(8),
            ])
            .state_path("data")
    }
}

impl Component for TextInputVariantsHost {
    const NAME: &'static str = "app.oracle.text-input-variants-host";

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
        providers.add(LivewireServiceProvider::new().component::<TextInputHost>().component::<ClosureHost>().component::<ValidationHost>().component::<SelectHost>().component::<ActionHost>().component::<TextInputVariantsHost>());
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

    livewire::testing::test(SelectHost::default()).await?.assert_dont_see_html("for=\"form.title\"").assert_see_html("for=\"form.author_id\"");

    Ok(())
}

/// The effects of the component's last request with its id as `{id}`, as the golden files have them.
fn effects_of<C: Component>(component: &Testable<C>) -> Value {
    serde_json::from_str(&component.effects().to_string().replace(component.id(), "{id}")).unwrap()
}

/// A partial from the component's last request, in canonical form.
fn partial_of<C: Component>(component: &Testable<C>, name: &str) -> String {
    let html = component.effects()["partials"][name].as_str().unwrap_or_else(|| panic!("no partial `{name}` was sent"));
    normalize(html, component.id())
}

#[laravel::test(app = create)]
async fn an_action_with_a_modal_form_behaves_like_filament(_app: Application) -> laravel::Result<()> {
    let golden = golden("ActionHost");
    assert_eq!(golden.name, ActionHost::NAME);
    let [first, mounted, invalid, called] = golden.renders.as_slice() else { panic!("expected four renders") };

    // The trigger button and an empty modal container.
    let component = livewire::testing::test(ActionHost::default()).await?;
    assert_same_html(&normalize(component.html(), component.id()), &first.html);

    // Mounting sends only the modals, as a partial, and tells the browser to open the modal.
    let component = component.call("mountAction", [json!("rename")]).await?;
    assert_same_html(&partial_of(&component, "action-modals"), &mounted.partial("action-modals"));
    assert_eq!(effects_of(&component)["dispatches"], mounted.dispatches());
    assert!(component.effects().get("html").is_none());
    assert_eq!(component.get("mountedActions.0.data"), Some(mounted.state["mountedActions"][0]["data"].clone()));
    assert_eq!(component.get("mountedActions.0.name"), Some(json!("rename")));

    // Submitting the empty form re-sends that one modal with its error.
    let component = component.call("callMountedAction", []).await?;
    assert_same_html(&partial_of(&component, "action-modals.0"), &invalid.partial("action-modals.0"));
    assert_eq!(effects_of(&component)["dispatches"], invalid.dispatches());
    assert_eq!(component.errors(), &invalid.errors);
    assert!(component.effects().get("html").is_none());
    assert_eq!(component.get("saved"), Some(Value::Null));

    // A valid form runs the action, closes the modal and renders the whole component again.
    let component = component.set("mountedActions.0.data.name", "Michi").await?.call("callMountedAction", []).await?;
    assert_same_html(&normalize(component.html(), component.id()), &called.html);
    assert_eq!(effects_of(&component)["dispatches"], called.dispatches());
    assert_eq!(component.errors(), &called.errors);
    assert_eq!(component.get("saved"), Some(called.state["saved"].clone()));
    assert_eq!(component.get("mountedActions"), Some(json!([])));

    Ok(())
}

#[laravel::test(app = create)]
async fn every_input_setting_renders_like_filament(_app: Application) -> laravel::Result<()> {
    let golden = golden("TextInputVariantsHost");
    assert_eq!(golden.name, TextInputVariantsHost::NAME);

    let component = livewire::testing::test(TextInputVariantsHost::default()).await?;
    assert_matches_oracle(&component, &golden.renders[0]);

    Ok(())
}
