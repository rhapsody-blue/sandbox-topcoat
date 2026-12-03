//! Small view pieces shared by several pages.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    view::{Child, View, component, view},
};

/// The Lucide icon set, staged by `build.rs`: `icons::CHECK`, `icons::LOG_OUT`, ...
pub mod icons {
    topcoat::icon::iconify::include!("lucide");
    pub use lucide::*;
}

/// An inline error message, such as a failed login.
#[component]
pub async fn alert(cx: &Cx, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <div
            role="alert"
            class="grid w-full grid-cols-[auto_1fr] items-start gap-x-2 rounded-lg border bg-card px-2.5 py-2 text-left text-sm text-destructive"
        >
            icon(
                data: icons::CIRCLE_ALERT,
                attrs: topcoat::view::attributes! { class="translate-y-0.5" }
            )
            <div class="text-destructive/90">(child)</div>
        </div>
    })
}

/// The check mark logo, `size` pixels square.
#[component]
pub async fn logo(cx: &Cx, size: f32) -> Result<impl View> {
    Ok(view! {
        <span
            class="grid shrink-0 place-items-center rounded-lg bg-primary text-primary-foreground"
            style=(format!("width: {size}px; height: {size}px"))
        >
            icon(data: icons::CHECK, size: topcoat::view::Length::px(size * 0.65))
        </span>
    })
}

/// The page container for lists.
pub const PAGE_WIDE: &str =
    "mx-auto w-full max-w-[1120px] px-6 pt-10 pb-6 max-md:px-4 max-md:pt-7 md:px-[42px]";
/// The page container for forms and details.
pub const PAGE_NARROW: &str =
    "mx-auto w-full max-w-[870px] px-6 pt-10 pb-6 max-md:px-4 max-md:pt-7";
/// A card surface.
pub const CARD: &str = "rounded-xl border bg-card text-card-foreground shadow-sm";
/// Text areas and selects, matching the Topcoat UI `input`.
pub const FIELD: &str = "w-full min-w-0 rounded-lg border border-border bg-transparent px-3 text-sm transition-colors outline-none placeholder:text-muted-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background aria-invalid:border-destructive";

/// A small "← label" link back to `href`.
#[component]
pub async fn back_link(cx: &Cx, href: String, label: &'static str) -> Result<impl View> {
    Ok(view! {
        <a
            href=(href)
            class="mb-6 inline-flex items-center gap-2 text-xs text-muted-foreground hover:text-primary"
        >
            icon(data: icons::ARROW_LEFT, size: topcoat::view::Length::px(16.0))
            (label)
        </a>
    })
}

/// The heading of a form page.
#[component]
pub async fn page_header(
    cx: &Cx,
    title: &'static str,
    subtitle: &'static str,
) -> Result<impl View> {
    Ok(view! {
        <div class="mb-5">
            <div
                class="mb-2 text-[10px] font-bold tracking-[1.25px] text-muted-foreground"
            >
                "TASK DETAILS"
            </div>
            <h1 class="mb-1.5 text-[28px] font-bold tracking-tight max-md:text-2xl">
                (title)
            </h1>
            <p class="m-0 text-xs text-muted-foreground">(subtitle)</p>
        </div>
    })
}
