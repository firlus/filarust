//! Translated from upstream `tests/src/Forms/Components/TextInputTest.php`.
//!
//! Each test names the upstream test it ports in an `// upstream:` line; `parity/extract_ledger.py`
//! reads those lines to mark ledger rows as ported.

use filarust_forms::TextInput;
use filarust_forms::testing::TestsForms;
use filarust_schemas::{HasSchemas, Livewire, Schema, components};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use filarust_forms::Step;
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

/// Upstream's `RenderTextInputWith…` hosts, which differ only in their one field.
#[derive(Default, Serialize, Deserialize)]
struct Render<const FIELD: u8> {
    data: Map<String, Value>,
}

/// PHP: `RenderTextInputWithPassword`.
type RenderTextInputWithPassword = Render<0>;
/// PHP: `RenderTextInputWithTel`.
type RenderTextInputWithTel = Render<1>;
/// PHP: `RenderTextInputWithCustomType`.
type RenderTextInputWithCustomType = Render<2>;
/// PHP: `RenderTextInputWithClosureType`.
type RenderTextInputWithClosureType = Render<3>;
/// PHP: `RenderTextInputWithClosureMaxValue`.
type RenderTextInputWithClosureMaxValue = Render<4>;
/// PHP: `RenderTextInputWithClosureMinValue`.
type RenderTextInputWithClosureMinValue = Render<5>;
/// PHP: `RenderTextInputWithInteger`.
type RenderTextInputWithInteger = Render<6>;
/// PHP: `RenderTextInputWithEmailUndone`.
type RenderTextInputWithEmailUndone = Render<7>;
/// PHP: `RenderTextInputWithNumericUndone`.
type RenderTextInputWithNumericUndone = Render<8>;
/// PHP: `RenderTextInputWithPlaceholder`.
type RenderTextInputWithPlaceholder = Render<9>;

impl<const FIELD: u8> HasSchemas for Render<FIELD> {
    fn form(&self) -> Schema {
        let field = match FIELD {
            0 => TextInput::make("secret").password(),
            1 => TextInput::make("phone").tel(),
            2 => TextInput::make("name").input_type("search"),
            3 => TextInput::make("field").input_type(|| String::from("search")),
            4 => TextInput::make("score").numeric().max_value(|| Number::from(999)),
            5 => TextInput::make("score").numeric().min_value(|| Number::from(-10)),
            6 => TextInput::make("quantity").integer(),
            7 => TextInput::make("field").email().email_when(false),
            8 => TextInput::make("field").numeric().numeric_when(false),
            _ => TextInput::make("name").placeholder("Enter name..."),
        };

        Schema::make().components(components![field]).state_path("data")
    }
}

impl<const FIELD: u8> Component for Render<FIELD> {
    const NAME: &'static str = [
        "render-password",
        "render-tel",
        "render-custom-type",
        "render-closure-type",
        "render-closure-max-value",
        "render-closure-min-value",
        "render-integer",
        "render-email-undone",
        "render-numeric-undone",
        "render-placeholder",
    ][FIELD as usize];

    async fn mount(&mut self) -> Result<()> {
        self.data = self.form().default_state();
        Ok(())
    }

    async fn render(&self, context: &Context<'_>) -> Result<Html> {
        let form = self.form().to_html(&filarust_schemas::Livewire::new(context, self)?).await?;

        Ok(Html::raw(format!("<div>{form}</div>")))
    }
}

/// PHP: `RenderTextInputWithDynamicNumericConditions`.
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RenderTextInputWithDynamicNumericConditions {
    has_numeric_inputs: bool,
    data: Map<String, Value>,
}

impl HasSchemas for RenderTextInputWithDynamicNumericConditions {
    fn form(&self) -> Schema {
        // PHP reads `$this->hasNumericInputs` in the closures; here they ask for the host.
        let has_numeric_inputs = |livewire: Livewire| livewire.get("hasNumericInputs") == true;

        Schema::make()
            .components(components![
                TextInput::make("amount").numeric_when(has_numeric_inputs),
                TextInput::make("quantity").integer_when(has_numeric_inputs),
            ])
            .state_path("data")
    }
}

impl Component for RenderTextInputWithDynamicNumericConditions {
    const NAME: &'static str = "render-dynamic-numeric-conditions";

    async fn mount(&mut self) -> Result<()> {
        self.data = self.form().default_state();
        Ok(())
    }

    async fn render(&self, context: &Context<'_>) -> Result<Html> {
        let form = self.form().to_html(&filarust_schemas::Livewire::new(context, self)?).await?;

        Ok(Html::raw(format!("<div>{form}</div>")))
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
                    .component::<TestComponentWithUrlTextInput>()
                    .component::<RenderTextInputWithPassword>()
                    .component::<RenderTextInputWithTel>()
                    .component::<RenderTextInputWithCustomType>()
                    .component::<RenderTextInputWithClosureType>()
                    .component::<RenderTextInputWithClosureMaxValue>()
                    .component::<RenderTextInputWithClosureMinValue>()
                    .component::<RenderTextInputWithInteger>()
                    .component::<RenderTextInputWithEmailUndone>()
                    .component::<RenderTextInputWithNumericUndone>()
                    .component::<RenderTextInputWithPlaceholder>()
                    .component::<RenderTextInputWithDynamicNumericConditions>(),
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

// upstream: tests/src/Forms/Components/TextInputTest.php :: `numeric()` :: can set `numeric()`
#[tokio::test]
async fn can_set_numeric() -> Result<()> {
    let input = TextInput::make("amount");

    assert!(!input.is_numeric().await?);

    let input = input.numeric();

    assert!(input.is_numeric().await?);
    assert_eq!(input.get_type().await?, "number");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `numeric()` :: derives `numeric()` input attributes from its boolean condition
#[tokio::test]
async fn derives_numeric_input_attributes_from_its_boolean_condition() -> Result<()> {
    let cases = [("true", true, Some("decimal"), Some(Step::Any)), ("false", false, None, None)];

    for (case, condition, expected_input_mode, expected_step) in cases {
        let input = TextInput::make("amount").numeric_when(condition);

        assert_eq!(input.get_input_mode().await?.as_deref(), expected_input_mode, "{case}");
        assert_eq!(input.get_step().await?, expected_step, "{case}");
    }

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `numeric()` :: preserves input attribute configuration order around `numeric()` and `integer()`
#[tokio::test]
async fn preserves_input_attribute_configuration_order_around_numeric_and_integer() -> Result<()> {
    let numeric_configured_before = TextInput::make("numericConfiguredBefore").input_mode("tel").step(2).numeric();
    let numeric_configured_after = TextInput::make("numericConfiguredAfter").numeric().input_mode("tel").step(2);
    let integer_configured_before = TextInput::make("integerConfiguredBefore").input_mode("tel").step(2).integer();
    let integer_configured_after = TextInput::make("integerConfiguredAfter").integer().input_mode("tel").step(2);
    let two = Some(Step::Number(Number::Integer(2)));

    assert_eq!(numeric_configured_before.get_input_mode().await?.as_deref(), Some("decimal"));
    assert_eq!(numeric_configured_before.get_step().await?, Some(Step::Any));
    assert_eq!(numeric_configured_after.get_input_mode().await?.as_deref(), Some("tel"));
    assert_eq!(numeric_configured_after.get_step().await?, two);
    assert_eq!(integer_configured_before.get_input_mode().await?.as_deref(), Some("numeric"));
    assert_eq!(integer_configured_before.get_step().await?, Some(Step::Number(Number::Integer(1))));
    assert_eq!(integer_configured_after.get_input_mode().await?.as_deref(), Some("tel"));
    assert_eq!(integer_configured_after.get_step().await?, two);

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `numeric()` :: reevaluates dynamic `numeric()` input attribute defaults
#[tokio::test]
async fn reevaluates_dynamic_numeric_input_attribute_defaults() -> Result<()> {
    let is_numeric = Arc::new(AtomicBool::new(false));
    let input = TextInput::make("amount").numeric_when({
        let is_numeric = Arc::clone(&is_numeric);
        move || is_numeric.load(Ordering::Relaxed)
    });

    assert_eq!(input.get_input_mode().await?, None);
    assert_eq!(input.get_step().await?, None);

    is_numeric.store(true, Ordering::Relaxed);

    assert_eq!(input.get_input_mode().await?.as_deref(), Some("decimal"));
    assert_eq!(input.get_step().await?, Some(Step::Any));

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `numeric()` :: defaults input attributes to `null` and can reset them after `numeric()` and `integer()`
#[tokio::test]
async fn defaults_input_attributes_to_null_and_can_reset_them_after_numeric_and_integer() -> Result<()> {
    let default_input = TextInput::make("value");
    let numeric_input = TextInput::make("amount").numeric().reset_input_mode().reset_step();
    let integer_input = TextInput::make("quantity").integer().reset_input_mode().reset_step();

    for input in [default_input, numeric_input, integer_input] {
        assert_eq!(input.get_input_mode().await?, None);
        assert_eq!(input.get_step().await?, None);
    }

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `numeric()` :: can undo `numeric()` with `false`
#[tokio::test]
async fn can_undo_numeric_with_false() -> Result<()> {
    let input = TextInput::make("value").numeric().numeric_when(false);

    assert!(!input.is_numeric().await?);
    assert_eq!(input.get_type().await?, "text");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `integer()` :: can set `integer()`
#[tokio::test]
async fn can_set_integer() -> Result<()> {
    let input = TextInput::make("quantity").integer();

    assert!(input.is_numeric().await?);
    assert_eq!(input.get_type().await?, "number");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `integer()` :: derives `integer()` input attributes from its boolean condition
#[tokio::test]
async fn derives_integer_input_attributes_from_its_boolean_condition() -> Result<()> {
    let cases = [("true", true, Some("numeric"), Some(Step::Number(Number::Integer(1)))), ("false", false, None, None)];

    for (case, condition, expected_input_mode, expected_step) in cases {
        let input = TextInput::make("quantity").integer_when(condition);

        assert_eq!(input.get_input_mode().await?.as_deref(), expected_input_mode, "{case}");
        assert_eq!(input.get_step().await?, expected_step, "{case}");
    }

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `integer()` :: reevaluates dynamic `integer()` input attribute defaults
#[tokio::test]
async fn reevaluates_dynamic_integer_input_attribute_defaults() -> Result<()> {
    let is_integer = Arc::new(AtomicBool::new(false));
    let input = TextInput::make("quantity").integer_when({
        let is_integer = Arc::clone(&is_integer);
        move || is_integer.load(Ordering::Relaxed)
    });

    assert_eq!(input.get_input_mode().await?, None);
    assert_eq!(input.get_step().await?, None);

    is_integer.store(true, Ordering::Relaxed);

    assert_eq!(input.get_input_mode().await?.as_deref(), Some("numeric"));
    assert_eq!(input.get_step().await?, Some(Step::Number(Number::Integer(1))));

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: `copyable()` :: can set `copyable()`
#[tokio::test]
async fn can_set_copyable() -> Result<()> {
    let input = TextInput::make("code");

    assert!(!input.is_copyable().await?);

    let input = input.copyable();

    assert!(input.is_copyable().await?);

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: state type validation :: validates textual, numeric, and integer state
#[tokio::test]
async fn validates_textual_numeric_and_integer_state() -> Result<()> {
    let cases = [
        ("text accepts strings", "text", json!("hello"), true),
        ("text accepts numeric strings", "text", json!("012345"), true),
        ("text accepts empty strings", "text", json!(""), true),
        ("text accepts null", "text", json!(null), true),
        ("text rejects integers", "text", json!(123), false),
        ("text rejects arrays", "text", json!(["hello"]), false),
        ("numeric accepts integers", "numeric", json!(123), true),
        ("numeric accepts numeric strings", "numeric", json!("123.45"), true),
        ("numeric rejects text", "numeric", json!("hello"), false),
        ("numeric rejects arrays", "numeric", json!([123]), false),
        ("integer accepts integers", "integer", json!(123), true),
        ("integer accepts integer strings", "integer", json!("123"), true),
        ("integer rejects decimals", "integer", json!("123.45"), false),
        ("integer rejects text", "integer", json!("hello"), false),
        ("integer rejects arrays", "integer", json!([123]), false),
    ];

    for (case, mode, state, is_valid) in cases {
        let input = TextInput::make("value");
        let input = match mode {
            "numeric" => input.numeric(),
            "integer" => input.integer(),
            _ => input,
        };

        let failures = input.validate_state(&state).await?;

        assert_eq!(failures.is_empty(), is_valid, "{case}");
        if mode == "text" && !is_valid {
            assert!(failures.iter().any(|failure| failure.rule == "string"), "{case}");
        }
    }

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: state type validation :: reevaluates dynamic numeric and integer conditions
#[tokio::test]
async fn reevaluates_dynamic_numeric_and_integer_conditions() -> Result<()> {
    for mode in ["numeric", "integer"] {
        for uses_closure in [true, false] {
            let is_numeric = Arc::new(AtomicBool::new(false));
            let condition = {
                let is_numeric = Arc::clone(&is_numeric);
                move || is_numeric.load(Ordering::Relaxed)
            };
            let mut input = TextInput::make("value");
            if uses_closure {
                input = if mode == "numeric" { input.numeric_when(condition) } else { input.integer_when(condition) };
            }

            for now_numeric in [false, true, false] {
                is_numeric.store(now_numeric, Ordering::Relaxed);
                if !uses_closure {
                    input = if mode == "numeric" { input.numeric_when(now_numeric) } else { input.integer_when(now_numeric) };
                }
                let case = format!("{mode}, closure: {uses_closure}, numeric: {now_numeric}");

                assert_eq!(input.validate_state(&json!(123)).await?.is_empty(), now_numeric, "{case}");
                assert_eq!(input.validate_state(&json!("hello")).await?.is_empty(), !now_numeric, "{case}");
                assert_eq!(
                    input.validate_state(&json!("123.45")).await?.is_empty(),
                    mode == "numeric" || !now_numeric,
                    "{case}"
                );
            }
        }
    }

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: state type validation :: preserves explicit `numeric()` validation when toggling `integer()`
#[tokio::test]
async fn preserves_explicit_numeric_validation_when_toggling_integer() -> Result<()> {
    for uses_closure in [true, false] {
        let is_integer = Arc::new(AtomicBool::new(false));
        let mut input = TextInput::make("value").numeric();
        if uses_closure {
            let is_integer = Arc::clone(&is_integer);
            input = input.integer_when(move || is_integer.load(Ordering::Relaxed));
        }

        for now_integer in [false, true, false] {
            is_integer.store(now_integer, Ordering::Relaxed);
            if !uses_closure {
                input = input.integer_when(now_integer);
            }
            let case = format!("closure: {uses_closure}, integer: {now_integer}");

            assert!(input.validate_state(&json!(123)).await?.is_empty(), "{case}");
            assert_eq!(input.validate_state(&json!("123.45")).await?.is_empty(), !now_integer, "{case}");
            assert!(!input.validate_state(&json!("hello")).await?.is_empty(), "{case}");
        }
    }

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with `password()`
#[laravel::test(app = create)]
async fn can_render_with_password(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithPassword::default()).await?.assert_successful();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with `tel()`
#[laravel::test(app = create)]
async fn can_render_with_tel(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithTel::default()).await?.assert_successful();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with custom `type()`
#[laravel::test(app = create)]
async fn can_render_with_custom_type(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithCustomType::default()).await?.assert_successful();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with `type()` set via `Closure`
#[laravel::test(app = create)]
async fn can_render_with_type_set_via_closure(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithClosureType::default()).await?.assert_successful();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with `maxValue()` set via `Closure`
#[laravel::test(app = create)]
async fn can_render_with_max_value_set_via_closure(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithClosureMaxValue::default()).await?.assert_successful();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with `minValue()` set via `Closure`
#[laravel::test(app = create)]
async fn can_render_with_min_value_set_via_closure(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithClosureMinValue::default()).await?.assert_successful();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with `integer()`
#[laravel::test(app = create)]
async fn can_render_with_integer(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithInteger::default()).await?.assert_successful();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with `email(false)` undone
#[laravel::test(app = create)]
async fn can_render_with_email_false_undone(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithEmailUndone::default()).await?.assert_successful();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with `numeric(false)` undone
#[laravel::test(app = create)]
async fn can_render_with_numeric_false_undone(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithNumericUndone::default()).await?.assert_successful();

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: can render with `placeholder()`
#[laravel::test(app = create)]
async fn can_render_with_placeholder(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithPlaceholder::default()).await?.assert_successful().assert_see_html("Enter name...");

    Ok(())
}

// upstream: tests/src/Forms/Components/TextInputTest.php :: rendering :: renders input attribute defaults from changing dynamic `numeric()` and `integer()` conditions
#[laravel::test(app = create)]
async fn renders_input_attribute_defaults_from_changing_dynamic_numeric_and_integer_conditions(_app: Application) -> Result<()> {
    livewire(RenderTextInputWithDynamicNumericConditions::default())
        .await?
        .assert_dont_see_html(r#"inputmode="decimal""#)
        .assert_dont_see_html(r#"inputmode="numeric""#)
        .assert_dont_see_html(r#"step="any""#)
        .assert_dont_see_html(r#"step="1""#)
        .set("hasNumericInputs", true)
        .await?
        .assert_see_html(r#"inputmode="decimal""#)
        .assert_see_html(r#"inputmode="numeric""#)
        .assert_see_html(r#"step="any""#)
        .assert_see_html(r#"step="1""#)
        .set("hasNumericInputs", false)
        .await?
        .assert_dont_see_html(r#"inputmode="decimal""#)
        .assert_dont_see_html(r#"inputmode="numeric""#)
        .assert_dont_see_html(r#"step="any""#)
        .assert_dont_see_html(r#"step="1""#);

    Ok(())
}
