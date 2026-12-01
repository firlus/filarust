//! Panels: pages behind a per-panel login.
//!
//! This is the first slice of the panel builder: a panel has a path, a sign-in page and pages.
//! Filament's layout (sidebar, topbar, navigation) is not ported yet; pages render in a bare
//! document.

pub mod auth;
mod login;

use std::collections::HashMap;
use std::sync::Arc;

use laravel::container::{Registrar, resolve};
use laravel::foundation::ServiceProvider;
use laravel::http::{IntoResponse, Redirect, Response};
use laravel::routing::Router;
use laravel::view::Html;
use laravel::{Result, abort_with};

pub use crate::auth::PanelUser;
pub use crate::login::Login;

/// A full-page Livewire component that belongs to a panel.
pub trait Page: livewire::Component + Default {
    /// The id of the panel the page belongs to.
    const PANEL: &'static str;
    /// The page's path within the panel; empty for the panel's home page.
    const SLUG: &'static str;
    const TITLE: &'static str;
}

/// A panel: where it lives and how its URLs are built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    id: String,
    path: String,
}

impl Panel {
    /// A panel served under `/{id}`.
    pub fn make(id: impl Into<String>) -> Self {
        let id = id.into();
        Self { path: id.clone(), id }
    }

    /// The path the panel is served under, without slashes at either end.
    #[must_use]
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = path.into().trim_matches('/').to_owned();
        self
    }

    pub fn get_id(&self) -> &str {
        &self.id
    }

    /// The URL of the panel's home page.
    pub fn get_url(&self) -> String {
        format!("/{}", self.path)
    }

    pub fn get_login_url(&self) -> String {
        self.url("login")
    }

    /// The URL of a page of the panel, by its slug.
    pub fn url(&self, slug: &str) -> String {
        if slug.is_empty() { self.get_url() } else { format!("/{}/{slug}", self.path) }
    }
}

/// Every panel of the application, by id. Laravel Rust names routes by their handlers, so this
/// is how code finds a panel's URLs by name.
#[derive(Default)]
pub struct Panels(HashMap<String, Panel>);

/// The panel called `id`.
///
/// # Errors
///
/// Fails when no such panel is registered.
pub async fn panel(id: &str) -> Result<Panel> {
    let panels = resolve::<Panels>().await?;

    panels.0.get(id).cloned().ok_or_else(|| abort_with(500, format!("There is no panel called `{id}`.")))
}

type Routes = Arc<dyn Fn(&mut Router) + Send + Sync>;

/// Registers panels with an application. Add it once, after `LivewireServiceProvider`, whose
/// components must include each panel's pages and `Login`.
#[derive(Default)]
pub struct PanelsServiceProvider {
    panels: HashMap<String, Panel>,
    routes: Vec<Routes>,
}

impl PanelsServiceProvider {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a panel with a sign-in page for users of type `U`.
    #[must_use]
    pub fn panel<U: PanelUser>(mut self, panel: Panel) -> Self {
        let login_url = panel.get_login_url();
        let id = panel.id.clone();
        self.routes.push(Arc::new(move |route| {
            let id = id.clone();
            route.get(&login_url, move || {
                let id = id.clone();
                async move { document("Sign in", livewire::mount(Login::<U>::for_panel(id)).await?) }
            });
        }));
        self.panels.insert(panel.id.clone(), panel);
        self
    }

    /// Adds a page to its panel. Guests are sent to the panel's sign-in page.
    ///
    /// # Panics
    ///
    /// Panics when the page's panel has not been added yet.
    #[must_use]
    pub fn page<P: Page>(mut self) -> Self {
        let panel = self.panels.get(P::PANEL).unwrap_or_else(|| panic!("add the `{}` panel before its pages", P::PANEL));
        let url = panel.url(P::SLUG);
        let login_url = panel.get_login_url();
        self.routes.push(Arc::new(move |route| {
            let login_url = login_url.clone();
            route.get(&url, move || {
                let login_url = login_url.clone();
                async move {
                    if auth::id(P::PANEL).is_none() {
                        return Ok(Redirect::to(login_url).into_response());
                    }

                    document(P::TITLE, livewire::mount(P::default()).await?)
                }
            });
        }));
        self
    }
}

impl ServiceProvider for PanelsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        let panels = self.panels.clone();
        app.singleton(move |_| {
            let panels = panels.clone();
            async move { Ok(Panels(panels)) }
        });

        let routes = self.routes.clone();
        app.routing().web(move |route| {
            for register in &routes {
                register(route);
            }
        });
    }
}

/// A bare HTML document around a page. Filament's panel layout is not ported yet.
fn document(title: &str, page: Html) -> Result<Response> {
    let scripts = livewire::scripts()?;
    let title = livewire::escape(title);

    Ok(Html::raw(format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>{title}</title></head><body class=\"fi-body\">{page}{scripts}</body></html>"
    ))
    .into_response())
}
