//! Translated from upstream `tests/src/Forms/Components/TextInputTest.php`.
//!
//! Each test names the upstream test it ports in an `// upstream:` line; `parity/extract_ledger.py`
//! reads those lines to mark ledger rows as ported.

use filarust_forms::TextInput;
use filarust_forms::testing::TestsForms;
use filarust_schemas::{HasSchemas, Schema, components};
use filarust_support::Number;
use laravel::Result;
use laravel::testing::prelude::*;
use laravel::view::Html;
use livewire::testing::test as livewire;
use livewire::{Component, Context, Effects, LivewireServiceProvider};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Upstream's hosts for the validation tests differ only in their one field, so they share
/// this component: `FIELD` picks the field, as each PHP class's `form()` does.
#[derive(Default, Serialize, Deserialize)]
struct Host<const FIELD: u8> {
    data: Map<String, Value>,
}

/// PHP: `TestComponentWithMaxValueTextInput`.
type TestComponentWithMaxValueTextInput = Host<0>;
/// PHP: `TestComponentWithMinValueTextInput`.
type TestComponentWithMinValueTextInput = Host<1>;
/// PHP: `TestComponentWithEmailTextInput`.
type TestComponentWithEmailTextInput = Host<2>;
/// PHP: `TestComponentWithUrlTextInput`.
type TestComponentWithUrlTextInput = Host<3>;

impl<const FIELD: u8> HasSchemas for Host<FIELD> {
    fn form(&self) -> Schema {
        let field = match FIELD {
            0 => TextInput::make("quantity").numeric().max_value(100),
            1 => TextInput::make("quantity").numeric().min_value(5),
            2 => TextInput::make("email").email(),
            _ => TextInput::make("website").url(),
        };

        Schema::make().components(components![field]).state_path("data")
    }
}

impl<const FIELD: u8> Component for Host<FIELD> {
    const NAME: &'static str = ["max-value", "min-value", "email", "url"][FIELD as usize];

    async fn mount(&mut self) -> Result<()> {
        self.data = self.form().default_state();
        Ok(())
    }

    async fn render(&self, context: &Context<'_>) -> Result<Html> {
        let form = self.form().to_html(&filarust_schemas::Livewire::new(context, self)?).await?;

        Ok(Html::raw(format!("<div>{form}</div>")))
    }

    async fn call(&mut self, method: &str, _: &[Value], effects: &mut Effects) -> Result<Value> {
        match method {
            "save" => {
                self.data = self.form().get_state(self, effects).await?;
                Ok(Value::Null)
            }
            _ => Err(livewire::unknown_method(Self::NAME, method)),
        }
    }
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(
                LivewireServiceProvider::new()
                    .component::<TestComponentWithMaxValueTextInput>()
                    .component::<TestComponentWithMinValueTextInput>()
                    .component::<TestComponentWithEmailTextInput>()
                    .component::<TestComponentWithUrlTextInput>(),
            );
        })
        .create()
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `email()` :: can set `email()`
#[tokio::test]
async fn can_set_email() -> Result<()> {
    let input = TextInput::make("email");

    assert!(!input.is_email().await?);
    assert_eq!(input.get_type().await?, "text");

    let input = input.email();

    assert!(input.is_email().await?);
    assert_eq!(input.get_type().await?, "email");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `email()` :: can undo `email()` with `false`
#[tokio::test]
async fn can_undo_email_with_false() -> Result<()> {
    let input = TextInput::make("email").email().email_when(false);

    assert!(!input.is_email().await?);
    assert_eq!(input.get_type().await?, "text");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `password()` :: can set `password()`
#[tokio::test]
async fn can_set_password() -> Result<()> {
    let input = TextInput::make("secret");

    assert!(!input.is_password().await?);

    let input = input.password();

    assert!(input.is_password().await?);
    assert_eq!(input.get_type().await?, "password");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `tel()` :: can set `tel()`
#[tokio::test]
async fn can_set_tel() -> Result<()> {
    let input = TextInput::make("phone");

    assert!(!input.is_tel().await?);

    let input = input.tel();

    assert!(input.is_tel().await?);
    assert_eq!(input.get_type().await?, "tel");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `url()` :: can set `url()`
#[tokio::test]
async fn can_set_url() -> Result<()> {
    let input = TextInput::make("website");

    assert!(!input.is_url().await?);

    let input = input.url();

    assert!(input.is_url().await?);
    assert_eq!(input.get_type().await?, "url");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `type()` :: defaults `getType()` to `text`
#[tokio::test]
async fn defaults_get_type_to_text() -> Result<()> {
    let input = TextInput::make("name");

    assert_eq!(input.get_type().await?, "text");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `type()` :: can set custom `type()`
#[tokio::test]
async fn can_set_custom_type() -> Result<()> {
    let input = TextInput::make("name").input_type("search");

    assert_eq!(input.get_type().await?, "search");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `type()` :: custom `type()` takes precedence over `email()`
#[tokio::test]
async fn custom_type_takes_precedence_over_email() -> Result<()> {
    let input = TextInput::make("email").email().input_type("search");

    assert_eq!(input.get_type().await?, "search");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `type()` :: can set `type()` with a `Closure`
#[tokio::test]
async fn can_set_type_with_a_closure() -> Result<()> {
    let input = TextInput::make("field").input_type(|| String::from("search"));

    assert_eq!(input.get_type().await?, "search");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `maxValue()` :: can set `maxValue()`
#[tokio::test]
async fn can_set_max_value() -> Result<()> {
    let input = TextInput::make("age");

    assert_eq!(input.get_max_value().await?, None);

    let input = input.max_value(100);

    assert_eq!(input.get_max_value().await?, Some(Number::Integer(100)));

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `maxValue()` :: can set `maxValue()` with a `Closure`
#[tokio::test]
async fn can_set_max_value_with_a_closure() -> Result<()> {
    let input = TextInput::make("score").max_value(|| Number::from(999));

    assert_eq!(input.get_max_value().await?, Some(Number::Integer(999)));

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `minValue()` :: can set `minValue()`
#[tokio::test]
async fn can_set_min_value() -> Result<()> {
    let input = TextInput::make("age");

    assert_eq!(input.get_min_value().await?, None);

    let input = input.min_value(0);

    assert_eq!(input.get_min_value().await?, Some(Number::Integer(0)));

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `minValue()` :: can set `minValue()` with a `Closure`
#[tokio::test]
async fn can_set_min_value_with_a_closure() -> Result<()> {
    let input = TextInput::make("score").min_value(|| Number::from(-10));

    assert_eq!(input.get_min_value().await?, Some(Number::Integer(-10)));

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `telRegex()` :: can set `telRegex()`
#[tokio::test]
async fn can_set_tel_regex() -> Result<()> {
    let input = TextInput::make("phone").tel();

    assert_eq!(input.get_tel_regex().await?, r"/^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\.\/0-9]*$/");

    let input = input.tel_regex(r"/^\+?[0-9]{10,15}$/");

    assert_eq!(input.get_tel_regex().await?, r"/^\+?[0-9]{10,15}$/");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `telRegex()` :: can set `telRegex()` with a `Closure`
#[tokio::test]
async fn can_set_tel_regex_with_a_closure() -> Result<()> {
    let input = TextInput::make("phone").tel().tel_regex(|| String::from(r"/^\d{10}$/"));

    assert_eq!(input.get_tel_regex().await?, r"/^\d{10}$/");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: validation :: rejects value exceeding `maxValue()` via rule closure
#[laravel::test(app = create)]
async fn rejects_value_exceeding_max_value_via_rule_closure(_app: Application) -> Result<()> {
    livewire(TestComponentWithMaxValueTextInput::default())
        .await?
        .fill_form(json!({ "quantity": 150 }))
        .await?
        .call("save", [])
        .await?
        .assert_has_form_errors(&["quantity"]);

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: validation :: accepts value within `maxValue()` via rule closure
#[laravel::test(app = create)]
async fn accepts_value_within_max_value_via_rule_closure(_app: Application) -> Result<()> {
    livewire(TestComponentWithMaxValueTextInput::default())
        .await?
        .fill_form(json!({ "quantity": 50 }))
        .await?
        .call("save", [])
        .await?
        .assert_has_no_form_errors();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: validation :: rejects value below `minValue()` via rule closure
#[laravel::test(app = create)]
async fn rejects_value_below_min_value_via_rule_closure(_app: Application) -> Result<()> {
    livewire(TestComponentWithMinValueTextInput::default())
        .await?
        .fill_form(json!({ "quantity": 0 }))
        .await?
        .call("save", [])
        .await?
        .assert_has_form_errors(&["quantity"]);

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: validation :: accepts value meeting `minValue()` via rule closure
#[laravel::test(app = create)]
async fn accepts_value_meeting_min_value_via_rule_closure(_app: Application) -> Result<()> {
    livewire(TestComponentWithMinValueTextInput::default())
        .await?
        .fill_form(json!({ "quantity": 10 }))
        .await?
        .call("save", [])
        .await?
        .assert_has_no_form_errors();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: validation :: validates `email()` rejects invalid email
#[laravel::test(app = create)]
async fn validates_email_rejects_invalid_email(_app: Application) -> Result<()> {
    livewire(TestComponentWithEmailTextInput::default())
        .await?
        .fill_form(json!({ "email": "not-an-email" }))
        .await?
        .call("save", [])
        .await?
        .assert_has_form_errors(&["email"]);

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: validation :: validates `email()` accepts valid email
#[laravel::test(app = create)]
async fn validates_email_accepts_valid_email(_app: Application) -> Result<()> {
    livewire(TestComponentWithEmailTextInput::default())
        .await?
        .fill_form(json!({ "email": "test@example.com" }))
        .await?
        .call("save", [])
        .await?
        .assert_has_no_form_errors();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: validation :: validates `url()` rejects invalid URL
#[laravel::test(app = create)]
async fn validates_url_rejects_invalid_url(_app: Application) -> Result<()> {
    livewire(TestComponentWithUrlTextInput::default())
        .await?
        .fill_form(json!({ "website": "not-a-url" }))
        .await?
        .call("save", [])
        .await?
        .assert_has_form_errors(&["website"]);

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: validation :: validates `url()` accepts valid URL
#[laravel::test(app = create)]
async fn validates_url_accepts_valid_url(_app: Application) -> Result<()> {
    livewire(TestComponentWithUrlTextInput::default())
        .await?
        .fill_form(json!({ "website": "https://example.com" }))
        .await?
        .call("save", [])
        .await?
        .assert_has_no_form_errors();

    Ok(())
}
