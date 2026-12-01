//! Models, migrations and factories shared by the port's tests.
//!
//! A port of upstream's `tests/src/Fixtures` and `tests/database`, growing as translated tests
//! need it.

pub mod models;

use laravel::foundation::ApplicationBuilder;

/// Adds the fixture tables and a fresh SQLite database per test to a test application.
pub fn with_database(app: ApplicationBuilder) -> ApplicationBuilder {
    app.with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")])
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .refresh_database()
}
