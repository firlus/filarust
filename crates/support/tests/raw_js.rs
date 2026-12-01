//! Translated from upstream `tests/src/Support/RawJsTest.php`.

use filarust_support::RawJs;

// upstream: tests/src/Support/RawJsTest.php ::  :: stores raw JavaScript without encoding
#[test]
fn stores_raw_javascript_without_encoding() {
    let raw_js = RawJs::make("document.title");

    assert_eq!(raw_js.to_string(), "document.title");
}

// upstream: tests/src/Support/RawJsTest.php ::  :: does not JSON-encode strings like `Js::from()` would
#[test]
fn does_not_json_encode_strings_like_js_from_would() {
    let raw_js = RawJs::make("alert('hello')");

    assert_eq!(raw_js.to_string(), "alert('hello')");
}

// upstream: tests/src/Support/RawJsTest.php ::  :: preserves complex expressions
#[test]
fn preserves_complex_expressions() {
    let raw_js = RawJs::make("() => { return $wire.data.name }");

    assert_eq!(raw_js.to_string(), "() => { return $wire.data.name }");
}
