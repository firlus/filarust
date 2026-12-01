//! A small application to try the port in a browser. See `setup.sh`.

mod playground;

use std::process::ExitCode;

use filarust_fixtures::models::User;
use filarust_panels::{Login, Page, Panel, PanelsServiceProvider, auth};
use laravel::Application;
use laravel::view::Html;
use livewire::{Component, Context, LivewireServiceProvider};
use serde::{Deserialize, Serialize};

use crate::playground::Playground;

/// The home page of the `admin` panel.
#[derive(Default, Serialize, Deserialize)]
struct Dashboard {}

impl Page for Dashboard {
    const PANEL: &'static str = "admin";
    const SLUG: &'static str = "";
    const TITLE: &'static str = "Dashboard";
}

impl Component for Dashboard {
    const NAME: &'static str = "dashboard";

    async fn boot(&mut self) -> laravel::Result<()> {
        auth::check(Self::PANEL)
    }

    async fn render(&self, _: &Context<'_>) -> laravel::Result<Html> {
        let user = auth::user::<User>(Self::PANEL).await?.expect("boot checked that someone is signed in");

        Ok(Html::raw(format!(
            r#"<div><h1>Dashboard</h1><p data-testid="user">Signed in as {}</p></div>"#,
            livewire::escape(&user.name)
        )))
    }
}

fn main() -> ExitCode {
    Application::configure()
        .with_migrations(filarust_fixtures::migrations())
        .with_providers(|providers| {
            providers.add(
                LivewireServiceProvider::new()
                    .component::<Playground>()
                    .component::<Login<User>>()
                    .component::<Dashboard>(),
            );
            providers.add(PanelsServiceProvider::new().panel::<User>(Panel::make("admin")).page::<Dashboard>());
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", playground::show);
            });
        })
        .run()
}
