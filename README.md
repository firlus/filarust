# filarust

An independent, test-driven port of [Filament](https://github.com/filamentphp/filament) to [Laravel Rust](https://laravel.com/rust/docs/installation).
It is not affiliated with or endorsed by the Filament team; "Filament" is their project and name.

Nothing here is ready for use. The first milestone is done: a thin slice that proves the approach end to end. See [docs/m1.md](docs/m1.md) for what was proven and which design decisions stand.

Progress is measured, not asserted: `parity/ledger.csv` has one row per upstream test (50 of 8,715 in scope are ported), and seven fixtures are compared with the output of real Filament.

## Crates

| Crate | Holds |
|---|---|
| `crates/support` | Value-or-closure settings (`Eval`, `IntoEval`, `Scope`), `Number`, `RawJs`, `Record`, HTML helpers |
| `crates/schemas` | `Schema`, the `Component` trait, `Get`, and actions with modals |
| `crates/forms` | `TextInput`, `Select`, validation, form test helpers |
| `crates/panels` | Panels with a per-panel login |
| `crates/fixtures` | Models, migrations and factories for tests; a port of upstream's fixtures |
| `crates/parity` | Test helper that compares rendered HTML with the oracle's golden files |
| `demo` | A small app to try it in a browser with Filament's own JS and CSS |

The Livewire port is a separate repository, expected as a sibling checkout at `../livewire-rust` ([firlus/livewire-rust](https://github.com/firlus/livewire-rust)).

```sh
cargo test --workspace
```

To try it in a browser (needs PHP and Composer for the oracle app, which supplies Filament's assets):

```sh
cd parity/oracle && composer install && cd ../..
./demo/setup.sh
cd demo && cargo run -- migrate --force && cargo run -- serve --port 8770
```

Then open `http://127.0.0.1:8770/` for the form and action, and `/admin` for the panel (any seeded user, password `password`).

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
