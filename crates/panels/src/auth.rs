//! Who is signed in to a panel.
//!
//! Laravel Rust has one session guard per application, and packages can't add more. Filament
//! needs a guard per panel, so each panel keeps its own signed-in user id in the session.
//! Signing in to one panel says nothing about another.

use std::future::Future;

use laravel::hash::PasswordHash;
use laravel::{Result, abort_with};

/// A user who can sign in to a panel.
pub trait PanelUser: Sized + Send + Sync + 'static {
    fn find(id: i64) -> impl Future<Output = Result<Option<Self>>> + Send;

    fn find_by_email(email: &str) -> impl Future<Output = Result<Option<Self>>> + Send;

    fn auth_id(&self) -> i64;

    /// The stored hash of the user's password.
    fn password_hash(&self) -> &PasswordHash;
}

fn key(panel: &str) -> String {
    format!("filarust_auth_{panel}")
}

/// The id of the user signed in to `panel`, if anyone is.
pub fn id(panel: &str) -> Option<i64> {
    livewire::session()?.get(&key(panel))
}

/// The user signed in to `panel`, if anyone is and they still exist.
pub async fn user<U: PanelUser>(panel: &str) -> Result<Option<U>> {
    match id(panel) {
        Some(id) => U::find(id).await,
        None => Ok(None),
    }
}

/// Fails with a `403` unless someone is signed in to `panel`. Call it from a page's `boot`, so
/// every request for the page is checked, not only the first.
pub fn check(panel: &str) -> Result<()> {
    match id(panel) {
        Some(_) => Ok(()),
        None => Err(abort_with(403, format!("Nobody is signed in to the `{panel}` panel."))),
    }
}

/// Signs a user in to `panel`, with a fresh session id so an id fixed before login is useless.
pub fn login(panel: &str, user: &impl PanelUser) -> Result<()> {
    let session = livewire::session().ok_or_else(|| abort_with(500, "Signing in needs a session."))?;
    session.regenerate()?;
    session.put(&key(panel), user.auth_id());

    Ok(())
}

/// Signs out of `panel` only.
pub fn logout(panel: &str) {
    if let Some(session) = livewire::session() {
        session.forget(&key(panel));
    }
}
