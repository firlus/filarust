# Filament for Laravel Rust (unofficial port, working title)

An independent, test-driven port of [Filament](https://github.com/filamentphp/filament) to [Laravel Rust](https://laravel.com/rust/docs/installation).
It is not affiliated with or endorsed by the Filament team; "Filament" is their project and name. The final project and crate names are still to be chosen.

Nothing here is usable yet. So far there is the groundwork the port is measured against, and a first slice: a `TextInput` in a `Schema` on a Livewire host, with typed closure injection, whose HTML matches real Filament's.

## Crates

| Crate | Holds |
|---|---|
| `crates/support` | Value-or-closure settings (`Eval`, `IntoEval`, `Scope`) and HTML helpers |
| `crates/schemas` | `Schema`, the `Component` trait, the `Get` utility |
| `crates/forms` | `TextInput` |
| `crates/parity` | Test helper that compares rendered HTML with the oracle's golden files |

The Livewire port is a separate repository, expected as a sibling checkout at `../livewire-rust`.

```sh
cargo test --workspace
```

## Upstream pins

| Upstream | Pin | Where |
|---|---|---|
| Filament | 5.x at `520f707` (v5.12.4) | `reference/filament` |
| Livewire | v4.4.10 | `reference/livewire` |

Both are git submodules and read-only: `git submodule update --init`.

## Parity ledger

`parity/ledger.csv` has one row per upstream Pest test at the pin, with a status (`pending`, `ported`, `adapted`, `skipped`, `removed`), a reason where needed, and the Rust test that covers it.

```sh
python3 parity/extract_ledger.py            # regenerate, keeping statuses
python3 parity/extract_ledger.py --summary  # counts per area
python3 parity/extract_ledger.py --check    # fail if the ledger is stale
```

## PHP oracle

`parity/oracle` is a Laravel app with the real Filament and Livewire at the pinned versions. It produces the HTML and Livewire snapshots the Rust output has to match.

```sh
cd parity/oracle && composer install
php artisan oracle:dump        # writes parity/golden/<Fixture>.json
```

Fixtures live in `parity/oracle/app/Oracle`. Each has a Rust twin in a crate's `tests/oracle.rs` that must render the same HTML and hold the same state.
