use std::time::Duration;

use sandbox_topcoat::models::{Role, Session};
use toasty::stmt::Timestamp;

use crate::support::{PASSWORD, TestApp, create_user};

#[tokio::test]
async fn redirects_signed_out_visitors_to_login_and_back_after_signing_in() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;

    let response = app.get("/tasks/new?from=test").await;
    response.assert_redirect(303, "/login?return_to=%2Ftasks%2Fnew%3Ffrom%3Dtest");

    let login = app.get(response.location.as_deref().unwrap()).await;
    assert_eq!(login.status, 200);
    assert!(
        login
            .body
            .contains(r#"name="return_to" value="/tasks/new?from=test""#)
    );

    let response = app
        .post(
            "/login",
            &[
                ("email_address", &user.email_address),
                ("password", PASSWORD),
                ("return_to", "/tasks/new?from=test"),
            ],
        )
        .await;
    response.assert_redirect(303, "/tasks/new?from=test");
}

#[tokio::test]
async fn ignores_return_paths_to_other_sites() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;

    let response = app
        .post(
            "/login",
            &[
                ("email_address", &user.email_address),
                ("password", PASSWORD),
                ("return_to", "//evil.example/"),
            ],
        )
        .await;
    response.assert_redirect(303, "/");
}

#[tokio::test]
async fn signs_in_with_a_normalized_email_address_and_starts_a_session() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;

    let email = format!("  {}  ", user.email_address.to_uppercase());
    let response = app
        .post(
            "/login",
            &[("email_address", &email), ("password", PASSWORD)],
        )
        .await;
    response.assert_redirect(303, "/");
    assert!(app.has_session_cookie());

    let home = app.get("/").await;
    assert_eq!(home.status, 200);
    assert!(home.body.contains(&user.email_address));
    assert!(!home.body.contains("(admin)"));
}

#[tokio::test]
async fn rejects_a_wrong_password() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;

    let response = app
        .post(
            "/login",
            &[
                ("email_address", &user.email_address),
                ("password", "wrong"),
            ],
        )
        .await;
    assert_eq!(response.status, 422);
    assert!(
        response
            .body
            .contains("Try another email address or password.")
    );
    assert!(
        response
            .body
            .contains(&format!(r#"value="{}""#, user.email_address))
    );
    assert!(!app.has_session_cookie());
}

#[tokio::test]
async fn rejects_an_unknown_email_address() {
    let mut app = TestApp::new().await;

    let response = app
        .post(
            "/login",
            &[
                ("email_address", "nobody@example.com"),
                ("password", PASSWORD),
            ],
        )
        .await;
    assert_eq!(response.status, 422);
    assert!(
        response
            .body
            .contains("Try another email address or password.")
    );
}

#[tokio::test]
async fn redirects_signed_in_users_away_from_the_login_page() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;
    app.sign_in(&user).await;

    app.get("/login").await.assert_redirect(303, "/");
}

#[tokio::test]
async fn signs_out_and_ends_the_session() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;
    app.sign_in(&user).await;

    app.post("/logout", &[])
        .await
        .assert_redirect(303, "/login");
    assert!(!app.has_session_cookie());
    app.get("/").await.assert_redirect(303, "/login");

    let sessions = Session::filter_by_user_id(user.id)
        .exec(&mut app.db.clone())
        .await
        .unwrap();
    assert!(sessions.is_empty());
}

#[tokio::test]
async fn rejects_an_expired_session() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;
    app.sign_in(&user).await;

    let mut db = app.db.clone();
    for mut session in Session::filter_by_user_id(user.id)
        .exec(&mut db)
        .await
        .unwrap()
    {
        session
            .update()
            .expires_at(Timestamp::now() - Duration::from_secs(60))
            .exec(&mut db)
            .await
            .unwrap();
    }
    app.get("/").await.assert_redirect(303, "/login");
}

#[tokio::test]
async fn rate_limits_login_attempts() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;

    for _ in 0..10 {
        let response = app
            .post(
                "/login",
                &[
                    ("email_address", &user.email_address),
                    ("password", "wrong"),
                ],
            )
            .await;
        assert_eq!(response.status, 422);
    }
    let response = app
        .post(
            "/login",
            &[
                ("email_address", &user.email_address),
                ("password", PASSWORD),
            ],
        )
        .await;
    assert_eq!(response.status, 429);
    assert!(
        response
            .body
            .contains("Too many attempts. Try again later.")
    );
    assert!(!app.has_session_cookie());
}

#[tokio::test]
async fn rejects_cross_site_form_posts() {
    let mut app = TestApp::new().await;
    assert_eq!(app.post_from("https://evil.example", "/logout").await, 403);
}
