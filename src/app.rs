use std::time::Duration;

use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    cookie::CookieLayer,
    font::{Font, fontsource::fontsource_font},
    metadata::Metadata,
    router::{RouterBuilder, RouterBuilderDiscoverExt, Slot, layout, module_router},
    runtime::RuntimeLayer,
    session::SessionLifetime,
    tailwind,
    view::{Child, View, component, view},
};

use crate::auth::LoginRateLimiter;

pub mod _main;
pub mod login;
pub mod logout;
pub mod up;

/// The Geist font family, loaded from Fontsource.
const GEIST: Font = fontsource_font!(GEIST, weight: [400, 700], style: Normal);

/// Builds the application's router with the asset bundle next to the
/// executable (written by `topcoat dev` or `topcoat asset bundle`).
pub fn router() -> RouterBuilder {
    router_with_assets(AssetBundle::load().expect("asset bundle"))
}

/// Builds the application's router with `assets`. Tests use it to load the
/// bundle of the app binary, which sits in another directory.
pub fn router_with_assets(assets: AssetBundle) -> RouterBuilder {
    // The pages and layouts of this module and its submodules, with paths derived
    // from the module tree.
    module_router!()
        // The runtime's procedures and shards, which have no place in the module tree.
        .discover()
        .assets(assets)
        .with(LoginRateLimiter::default())
        // Sessions last 30 days from login; the cookie and the record expire together.
        .with(SessionLifetime(Duration::from_hours(24 * 30)))
        // Sessions carry their token in a cookie.
        .layer(CookieLayer::new())
        // Request logs and the 404/500 pages; wraps every request.
        .layer(crate::errors::layer())
        // Lets the browser runtime rerun pages; register it after other layers.
        .layer(RuntimeLayer::new())
}

/// The favicon: the check mark logo as an inline SVG.
const FAVICON: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='14' fill='%237466d9'/%3E%3Cpath d='M18 32l9 9 19-19' fill='none' stroke='%23fff' stroke-width='7' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E";

/// The title of a page: "`page` | Task Manager".
pub fn title(page: &str) -> Metadata {
    Metadata::new().title(format!("{page} | Task Manager"))
}

/// The HTML document around every page. Pages set their title with
/// `#[page(with(crate::app::title("...")))]`.
#[layout(
    with(Metadata::new()
        .title("Task Manager")
        .description(
            "Create and manage tasks with status, descriptions, and editing tools.",
        )
        .theme_color("#f8f8fc"))
)]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! { document((slot)) })
}

/// The HTML document: the root layout, and the error pages rendered outside
/// the router's layouts.
#[component]
pub async fn document(cx: &Cx, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en" class="h-full antialiased">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                topcoat::metadata::tags()
                <link rel="icon" href=(FAVICON) type="image/svg+xml">
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                topcoat::font::link(font: GEIST)
                topcoat::runtime::script()
                topcoat::dev::script()
            </head>
            <body class="min-h-full bg-background text-foreground">(child)</body>
        </html>
    })
}
