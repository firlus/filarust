//! Translated from upstream `tests/src/Forms/Components/TextInputTest.php`.
//!
//! Each test names the upstream test it ports in an `// upstream:` line; `parity/extract_ledger.py`
//! reads those lines to mark ledger rows as ported.

use filarust_forms::TextInput;
use filarust_support::Number;
use laravel::Result;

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
