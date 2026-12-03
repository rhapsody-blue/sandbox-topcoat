//! The outermost application layer: logs every request and renders the
//! "Page not found" and "unexpected error" pages.
//!
//! It wraps every request, including ones that match no route, because its
//! path is `None` (module `#[layer]`s only wrap matched handlers).

use std::time::Instant;

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    metadata::Metadata,
    router::{
        Body, LayerFn, LayerFuture, Method, Next, StatusCode, href,
        request::{method, uri},
        response::{IntoResponse, Response},
    },
    view::{Length, View, ViewExt, component, view},
};

use crate::{
    app::document,
    components::button::{ButtonSize, ButtonVariant, button_variants},
    ui::{PAGE_WIDE, icons},
};

/// The layer to register on the router.
pub fn layer() -> LayerFn {
    LayerFn::new(None::<&str>, handle)
}

fn handle<'a>(cx: &'a Cx, body: Body, next: Next<'a>) -> LayerFuture<'a> {
    Box::pin(async move {
        let started = Instant::now();
        let response = match next.run(cx, body).await {
            Ok(response) => response,
            Err(error) => {
                // Router errors (redirects, 403, 405, ...) become their usual
                // responses; only misses and unexpected errors get a page.
                let response = error.clone().into_response(cx)?;
                match response.status() {
                    StatusCode::NOT_FOUND => not_found_page(cx).await?,
                    StatusCode::INTERNAL_SERVER_ERROR => {
                        // The message can contain secrets or submitted data, so
                        // it is only logged at debug level.
                        tracing::debug!(message = "request.error", error = %error);
                        error_page(cx).await?
                    }
                    _ => response,
                }
            }
        };
        log_request(cx, &response, started);
        Ok(response)
    })
}

fn log_request(cx: &Cx, response: &Response, started: Instant) {
    let status = response.status().as_u16();
    let duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    let duration_ms = (duration_ms * 100.0).round() / 100.0;
    // The query string is dropped: it can carry user input.
    let (method, path) = (method(cx).as_str(), uri(cx).path());
    if status >= 500 {
        tracing::error!(message = "request", method, path, status, duration_ms);
    } else {
        tracing::info!(message = "request", method, path, status, duration_ms);
    }
}

/// "Page not found" for URLs that match no route. Rendered as a complete
/// document, because no layout runs for a miss.
async fn not_found_page(cx: &Cx) -> Result<Response> {
    let cx = &cx.with(Metadata::new().title("Page not found | Task Manager"));
    let page = view! { document(not_found()) }.first().await?;
    with_status(page.into_response(cx)?, StatusCode::NOT_FOUND)
}

/// The "unexpected error" page, with a Retry link for `GET` requests.
async fn error_page(cx: &Cx) -> Result<Response> {
    let retry = (method(cx) == Method::GET).then(|| uri(cx).to_string());
    let cx = &cx.with(Metadata::new().title("Error | Task Manager"));
    let page = view! { document(unexpected_error(retry: retry)) }
        .first()
        .await?;
    with_status(page.into_response(cx)?, StatusCode::INTERNAL_SERVER_ERROR)
}

fn with_status(mut response: Response, status: StatusCode) -> Result<Response> {
    *response.status_mut() = status;
    Ok(response)
}

#[component]
async fn not_found(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <section
            class="flex min-h-[50vh] flex-col items-center justify-center px-6 text-center"
        >
            <div
                class="mb-3 grid size-[46px] place-items-center rounded-2xl bg-secondary text-secondary-foreground"
            >
                icon(data: icons::LIST_TODO, size: Length::px(22.0))
            </div>
            <h1 class="mb-2 text-2xl font-bold">"Page not found"</h1>
            <p class="mb-4 text-xs text-muted-foreground">
                "We couldn’t find the page you were looking for."
            </p>
            <a
                href=(href!(crate::app::_main::home).resolve(cx))
                class=(button_variants(ButtonVariant::Primary, ButtonSize::Md))
            >
                "Return to tasks"
            </a>
        </section>
    })
}

#[component]
async fn unexpected_error(cx: &Cx, retry: Option<String>) -> Result<impl View> {
    let (href, label) = match retry {
        Some(uri) => (uri, "Retry"),
        None => (
            href!(crate::app::_main::home).resolve(cx),
            "Return to tasks",
        ),
    };
    Ok(view! {
        <section class=(PAGE_WIDE)>
            <div
                role="alert"
                class="flex w-full flex-wrap items-center justify-between gap-3 rounded-lg border bg-card px-2.5 py-2 text-sm text-destructive"
            >
                <span class="inline-flex items-center gap-2">
                    icon(data: icons::CIRCLE_ALERT)
                    "An unexpected error occurred. Please try again."
                </span>
                <a
                    href=(href)
                    class=(button_variants(ButtonVariant::Outline, ButtonSize::Sm))
                >
                    (label)
                </a>
            </div>
        </section>
    })
}
