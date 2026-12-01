# Translating upstream tests

How a Filament Pest test becomes a Rust test here. These conventions exist so that tests translated by different people (or agents) come out the same. They are settled only as far as the code has got; extend this file when a new PHP pattern gets its first Rust form.

## Where tests go

| Upstream | Here |
|---|---|
| `tests/src/Forms/Components/TextInputTest.php` | `crates/forms/tests/components/text_input.rs` |
| a `describe()` block | not mirrored as a module; it is part of the claim line |
| a test-local component class | a struct in the same Rust file |

One Rust module per upstream file, listed in the test target's `main.rs`.

## Claiming a test

Put this directly above the test:

```rust
// upstream: tests/src/Forms/Components/TextInputTest.php :: `email()` :: can set `email()`
#[tokio::test]
async fn can_set_email() -> Result<()> {
```

The parts are the upstream file, the `describe` path (joined with ` > `, empty if none) and the test name, exactly as in `parity/ledger.csv`. Then run `python3 parity/extract_ledger.py`: the row becomes `ported`. A claim that matches no row fails the script.

Translate the whole test or don't claim it. If behaviour has to differ, the row is `adapted` with a reason, set by hand in the ledger.

## Naming

- Methods are the PHP names in snake case: `maxLength()` → `max_length()`, `getType()` → `get_type()`, `isEmail()` → `is_email()`.
- A PHP name that is a Rust keyword gets a qualifier: `type()` → `input_type()`.
- Test functions are the upstream name in snake case without the backticks: ``can set `email()` `` → `can_set_email`.

## Builders

PHP setters mutate and return `$this`. Rust setters take and return `self`, so a test that configures in steps rebinds:

```php
$input = TextInput::make('email');
$input->email();
```
```rust
let input = TextInput::make("email");
let input = input.email();
```

## Optional conditions

PHP gives most boolean setters an optional condition. Rust has no default arguments, so there are two methods:

| PHP | Rust |
|---|---|
| `->email()` | `.email()` |
| `->email(false)` | `.email_when(false)` |
| `->required(fn (Get $get) => ...)` | `.required_when(\|get: Get\| ...)` |

## Values and closures

Every setting takes a plain value, a sync closure or an async closure.

- Closure parameters are typed utilities, not names: `fn (Get $get)` → `|get: Get|`. They always need the type annotation.
- A closure returns exactly the setting's type. For text that is `String`: `static fn (): string => 'search'` → `|| String::from("search")`. Plain values may be `&str`.
- Numbers that PHP types as `int | float` are `filarust_support::Number`. Literals work directly (`.max_value(100)`, `.max_value(99.5)`); a closure returns `Number::from(999)`.
- Use an async closure only where the PHP closure does I/O.

## Getters

Getters are async and fallible because a setting may be an async closure: `$input->getType()` → `input.get_type().await?`. A component that is not in a schema evaluates its closures with no utilities available, which is what upstream's detached unit tests rely on.

Tests return `laravel::Result<()>` and use `?`.

## Assertions

| Pest | Rust |
|---|---|
| `expect($x)->toBe($y)` | `assert_eq!(x, y)` |
| `expect($x)->toBeTrue()` / `toBeFalse()` | `assert!(x)` / `assert!(!x)` |
| `expect($x)->toBeNull()` | `assert_eq!(x, None)` |

## Tests that drive a Livewire component

`livewire(SomeComponent::class)` becomes `livewire(SomeComponent::default())`, importing `livewire::testing::test as livewire`. Every step is a request, so every step is awaited:

```php
livewire(TestComponentWithEmailTextInput::class)
    ->fillForm(['email' => 'not-an-email'])
    ->call('save')
    ->assertHasFormErrors(['email']);
```
```rust
livewire(TestComponentWithEmailTextInput::default())
    .await?
    .fill_form(json!({ "email": "not-an-email" }))
    .await?
    .call("save", [])
    .await?
    .assert_has_form_errors(&["email"]);
```

- These tests need an application: `#[laravel::test(app = create)]` with a `create()` in the file that registers the file's components with `LivewireServiceProvider`.
- Form helpers come from `filarust_forms::testing::TestsForms`; the component must implement `filarust_schemas::HasSchemas`.

### Test-local components

A PHP class extending the fixture `Livewire` host becomes a struct with a `data` map that implements `livewire::Component` and `HasSchemas`. Keep the PHP class name (as a type or type alias) and say which PHP class it is in a doc comment. `$this->data = $this->form->getState()` becomes `self.data = self.form().get_state(self, effects).await?`.

When several upstream hosts differ only in their fields, one generic struct may stand in for them, as `Host<const FIELD: u8>` does in `text_input.rs`.

## Datasets

A test with `->with([...])` is one ledger row and one Rust test. The cases become an array the test loops over, each with its upstream case name as the assertion message so a failure says which case broke. Two datasets on one test become nested loops.

## More mappings

| PHP | Rust |
|---|---|
| `->inputMode(null)`, `->step(null)` | `.reset_input_mode()`, `.reset_step()` |
| `->step('any')` as an expected value | `Step::Any` |
| a closure that captures a variable by reference (`use (&$flag)`) | an `Arc<AtomicBool>` (or other atomic) cloned into the closure |
| a closure that reads the host (`$this->prop`, `$livewire`) | `\|livewire: Livewire\| livewire.get("prop")` |
| a closure that queries the database | an async closure returning `laravel::Result<T>`: `async \|\| -> laravel::Result<bool> { ... }` |
| `Validator::make(['value' => $state], ['value' => $input->getValidationRules()])->passes()` | `input.validate_state(&state).await?.is_empty()` |
| `$validator->failed()['value']` has key `String` | a failure whose `rule` is `"string"` |
| `->assertSuccessful()` | `.assert_successful()` |
| `->assertSeeHtml(...)` / `->assertSee(...)` | `.assert_see_html(...)` / `.assert_see(...)` (the latter escapes its text first) |

## Skipped and adapted rows

Set `status` and `reason` by hand in `parity/ledger.csv`; the tool keeps them.

- `skipped`: the test asserts something that only exists in PHP, such as a class extending another. Example: `RawJsTest` "extends `Js`".
- `adapted`: the behaviour is ported but the test had to assert it differently. Say how in the reason.

Don't skip a test because the feature is missing. That is `pending`.

## Not covered yet

Actions in translated tests, schema-level calls on a detached host (`Schema::make(Livewire::make())`), state casts and lifecycle hooks, and browser tests have no convention yet. Leave those rows `pending`.
