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
