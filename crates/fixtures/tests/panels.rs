//! A panel page behind a per-panel login, end to end over HTTP.
//!
//! These tests live with the fixtures because they need a user model; the panels crate itself
//! does not depend on one.

use filarust_fixtures::models::User;
use filarust_panels::{Login, Page, Panel, PanelsServiceProvider, auth};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::view::Html;
use livewire::{Component, Context, Effects, LivewireServiceProvider};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The home page of the `admin` panel.
#[derive(Default, Serialize, Deserialize)]
struct Dashboard {
    greetings: u32,
}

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
            r#"<div><h1>Dashboard</h1><p>Signed in as {}</p><button wire:click="greet">Greet</button><span>Greetings: {}</span></div>"#,
            livewire::escape(&user.name),
            self.greetings
        )))
    }

    async fn call(&mut self, method: &str, _: &[Value], _: &mut Effects) -> laravel::Result<Value> {
        match method {
            "greet" => self.greetings += 1,
            _ => return Err(livewire::unknown_method(Self::NAME, method)),
        }

        Ok(Value::Null)
    }
}

/// The home page of a second panel, to show that signing in to one panel is not signing in to another.
#[derive(Default, Serialize, Deserialize)]
struct StaffHome {}

impl Page for StaffHome {
    const PANEL: &'static str = "staff";
    const SLUG: &'static str = "";
    const TITLE: &'static str = "Staff";
}

impl Component for StaffHome {
    const NAME: &'static str = "staff-home";

    async fn boot(&mut self) -> laravel::Result<()> {
        auth::check(Self::PANEL)
    }

    async fn render(&self, _: &Context<'_>) -> laravel::Result<Html> {
        Ok(Html::raw("<div>Staff</div>"))
    }
}

fn create() -> Application {
    let app = Application::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_providers(|providers| {
        providers.add(
            LivewireServiceProvider::new()
                .component::<Login<User>>()
                .component::<Dashboard>()
                .component::<StaffHome>(),
        );
        providers.add(
            PanelsServiceProvider::new()
                .panel::<User>(Panel::make("admin"))
                .panel::<User>(Panel::make("staff").path("team/staff"))
                .page::<Dashboard>()
                .page::<StaffHome>(),
        );
    });

    filarust_fixtures::with_database(app).create()
}

/// The `wire:snapshot` attribute of the first component in a page, unescaped.
fn snapshot_in(page: &str) -> String {
    let start = page.find("wire:snapshot=\"").expect("the page should hold a snapshot") + "wire:snapshot=\"".len();
    let end = start + page[start..].find('"').unwrap();

    page[start..end].replace("&quot;", "\"").replace("&#039;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// Sends one Livewire update as the browser would, in the session of `previous`.
async fn update(app: &Application, previous: &TestResponse, snapshot: &str, updates: Value, method: &str) -> TestResponse {
    app.post("/livewire/update").header("X-Livewire", "true")
        .with_cookies_from(previous)
        .json(json!({ "components": [{ "snapshot": snapshot, "updates": updates, "calls": [{ "method": method, "params": [] }] }] }))
        .await
}

async fn michi() -> laravel::Result<User> {
    User::factory().state(|user, _| user.name("Michi").email("michi@example.com")).create().await
}

#[laravel::test(app = create)]
async fn guests_are_sent_to_the_panels_login_page(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/team/staff").await.assert_redirect_to("/team/staff/login");

    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_see("Sign in")
        .assert_see_html("wire:model=\"data.email\"")
        .assert_see_html("type=\"password\"")
        .assert_see_html("wire:submit=\"authenticate\"");
}

#[laravel::test(app = create)]
async fn wrong_credentials_are_rejected_without_saying_which_part_was_wrong(app: Application) -> laravel::Result<()> {
    michi().await?;
    let page = app.get("/admin/login").await;
    let snapshot = snapshot_in(&page.text());

    for (email, password) in [("michi@example.com", "wrong"), ("nobody@example.com", "password")] {
        let response = update(&app, &page, &snapshot, json!({ "data.email": email, "data.password": password }), "authenticate").await;
        response.assert_ok();

        let effects = &response.json()["components"][0]["effects"];
        assert!(effects.get("redirect").is_none());
        assert!(effects["html"].as_str().unwrap().contains("These credentials do not match our records."));
        app.get("/admin").with_cookies_from(&response).await.assert_redirect_to("/admin/login");
    }

    // An empty form fails validation before any lookup.
    let response = update(&app, &page, &snapshot, json!({}), "authenticate").await;
    assert!(response.json()["components"][0]["effects"]["html"].as_str().unwrap().contains("The email address field is required."));

    Ok(())
}

#[laravel::test(app = create)]
async fn signing_in_opens_that_panel_and_only_that_panel(app: Application) -> laravel::Result<()> {
    michi().await?;
    let login = app.get("/admin/login").await;

    let signed_in = update(
        &app,
        &login,
        &snapshot_in(&login.text()),
        json!({ "data.email": "michi@example.com", "data.password": "password" }),
        "authenticate",
    )
    .await;
    signed_in.assert_ok().assert_json_path("components.0.effects.redirect", "/admin");

    // The dashboard renders for the signed-in user, and its methods work.
    let dashboard = app.get("/admin").with_cookies_from(&signed_in).await;
    dashboard.assert_ok().assert_see("Signed in as Michi").assert_see_html("<title>Dashboard</title>");
    let greeted = update(&app, &signed_in, &snapshot_in(&dashboard.text()), json!({}), "greet").await;
    assert!(greeted.json()["components"][0]["effects"]["html"].as_str().unwrap().contains("Greetings: 1"));

    // The other panel still asks for its own login.
    app.get("/team/staff").with_cookies_from(&signed_in).await.assert_redirect_to("/team/staff/login");

    // Without the session, the dashboard's snapshot is worthless: every update is checked again.
    let guest = app.get("/admin/login").await;
    update(&app, &guest, &snapshot_in(&dashboard.text()), json!({}), "greet").await.assert_status(403);

    Ok(())
}

#[laravel::test(app = create)]
async fn the_browser_cannot_point_the_login_page_at_another_panel(app: Application) -> laravel::Result<()> {
    michi().await?;
    let login = app.get("/admin/login").await;

    let response = update(
        &app,
        &login,
        &snapshot_in(&login.text()),
        json!({ "panel": "staff", "data.email": "michi@example.com", "data.password": "password" }),
        "authenticate",
    )
    .await;

    response.assert_status(419);
    app.get("/team/staff").with_cookies_from(&login).await.assert_redirect_to("/team/staff/login");

    Ok(())
}
