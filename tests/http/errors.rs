use topcoat::{Error, Result, context::Cx, router::route};

use crate::support::TestApp;

/// Fails on purpose. `discover()` in `app::router()` registers it for every
/// test router, because it has an explicit path; it never reaches the app
/// binary, which does not link the tests.
#[route(GET "/test/boom")]
async fn boom(cx: &Cx) -> Result<&'static str> {
    Err(Error::msg("boom"))
}

#[tokio::test]
async fn renders_the_global_404_page_for_an_unknown_route() {
    let mut app = TestApp::new().await;

    let response = app.get("/no/such/page").await;
    assert_eq!(response.status, 404);
    assert!(response.body.contains("Page not found"));
    assert!(
        response
            .body
            .contains("<title>Page not found | Task Manager</title>")
    );
}

#[tokio::test]
async fn renders_the_500_page_with_a_retry_link_for_an_unexpected_error() {
    let mut app = TestApp::new().await;

    let response = app.get("/test/boom?page=2").await;
    assert_eq!(response.status, 500);
    assert!(
        response
            .body
            .contains("An unexpected error occurred. Please try again.")
    );
    assert!(response.body.contains(r#"href="/test/boom?page=2""#));
    assert!(!response.body.contains("boom\n"));
}

#[tokio::test]
async fn answers_the_health_check() {
    let mut app = TestApp::new().await;

    let response = app.get("/up").await;
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "OK");
}

#[tokio::test]
async fn answers_405_for_an_unsupported_method() {
    let mut app = TestApp::new().await;
    assert_eq!(app.post("/up", &[]).await.status, 405);
}
