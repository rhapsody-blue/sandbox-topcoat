//! A small in-process HTTP client with a cookie jar, and data helpers.

use std::{collections::HashMap, path::Path};

use http::{Request, header};
use sandbox_topcoat::{
    app, db,
    models::{Role, Task, TaskStatus, User, user::hash_password},
};
use toasty::{Db, stmt::Uuid};
use topcoat::{
    asset::AssetBundle,
    router::{Body, Router, to_bytes},
};

/// The password of every test user.
pub const PASSWORD: &str = "password";

/// The application with one browser's cookies.
pub struct TestApp {
    router: Router,
    pub db: Db,
    cookies: HashMap<String, String>,
}

/// The app binary's asset bundle, written to `target/test-assets` by
/// `topcoat asset bundle --out target/test-assets` in `bin/test`.
fn asset_bundle() -> AssetBundle {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-assets");
    AssetBundle::load_dir(&dir).unwrap_or_else(|error| {
        panic!(
            "no asset bundle at {}: run `topcoat asset bundle --out target/test-assets` ({error})",
            dir.display()
        )
    })
}

/// A response with its body read into a string.
#[derive(Debug)]
pub struct TestResponse {
    pub status: u16,
    pub location: Option<String>,
    pub body: String,
}

impl TestApp {
    pub async fn new() -> Self {
        let db = db::connect()
            .await
            .expect("DATABASE_URL must name a migrated test database");
        let router = app::router_with_assets(asset_bundle())
            .with(db.clone())
            .build();
        Self {
            router,
            db,
            cookies: HashMap::new(),
        }
    }

    pub async fn get(&mut self, path: &str) -> TestResponse {
        self.send("GET", path, None).await
    }

    /// Posts `fields` as an HTML form would, from this site's origin.
    pub async fn post(&mut self, path: &str, fields: &[(&str, &str)]) -> TestResponse {
        let body = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(fields)
            .finish();
        self.send("POST", path, Some(body)).await
    }

    /// Signs in through the login form.
    pub async fn sign_in(&mut self, user: &User) {
        let response = self
            .post(
                "/login",
                &[
                    ("email_address", &user.email_address),
                    ("password", PASSWORD),
                ],
            )
            .await;
        assert_eq!(response.status, 303, "sign in failed: {response:?}");
    }

    pub fn has_session_cookie(&self) -> bool {
        self.cookies.contains_key("__Host-session")
    }

    /// Posts an empty form from another site's `origin`; returns the status.
    pub async fn post_from(&mut self, origin: &str, path: &str) -> u16 {
        self.send_from(origin, "POST", path, Some(String::new()))
            .await
            .status
    }

    async fn send(&mut self, method: &str, path: &str, body: Option<String>) -> TestResponse {
        self.send_from("http://localhost", method, path, body).await
    }

    async fn send_from(
        &mut self,
        origin: &str,
        method: &str,
        path: &str,
        body: Option<String>,
    ) -> TestResponse {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, "localhost");
        if body.is_some() {
            request = request
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .header(header::ORIGIN, origin);
        }
        if !self.cookies.is_empty() {
            let cookies: Vec<String> = self
                .cookies
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect();
            request = request.header(header::COOKIE, cookies.join("; "));
        }
        let request = request
            .body(body.map(Body::from).unwrap_or_default())
            .unwrap();

        let response = self.router.handle(request).await;
        for set_cookie in response.headers().get_all(header::SET_COOKIE) {
            self.store_cookie(set_cookie.to_str().unwrap());
        }
        let status = response.status().as_u16();
        let location = response
            .headers()
            .get(header::LOCATION)
            .map(|value| value.to_str().unwrap().to_owned());
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        TestResponse {
            status,
            location,
            body: String::from_utf8(bytes.to_vec()).unwrap(),
        }
    }

    /// A browser would keep the `Secure` cookie only over HTTPS (or on
    /// localhost); the test jar keeps every cookie and drops expired ones.
    fn store_cookie(&mut self, set_cookie: &str) {
        let mut parts = set_cookie.split(';').map(str::trim);
        let Some((name, value)) = parts.next().and_then(|pair| pair.split_once('=')) else {
            return;
        };
        if parts.any(|attribute| attribute.eq_ignore_ascii_case("Max-Age=0")) {
            self.cookies.remove(name);
        } else {
            self.cookies.insert(name.to_owned(), value.to_owned());
        }
    }
}

impl TestResponse {
    pub fn assert_redirect(&self, status: u16, location: &str) {
        assert_eq!(self.status, status, "{self:?}");
        assert_eq!(self.location.as_deref(), Some(location), "{self:?}");
    }
}

/// A user with a unique email address and the password [`PASSWORD`].
pub async fn create_user(db: &Db, role: Role) -> User {
    let email_address = format!("user-{}@example.com", Uuid::new_v4());
    toasty::create!(User {
        email_address,
        password_digest: hash_password(PASSWORD),
        role,
    })
    .exec(&mut db.clone())
    .await
    .unwrap()
}

pub async fn create_task(db: &Db, owner: &User, title: &str) -> Task {
    toasty::create!(Task {
        title,
        owner_id: owner.id,
    })
    .exec(&mut db.clone())
    .await
    .unwrap()
}

pub async fn find_task(db: &Db, id: Uuid) -> Option<Task> {
    Task::filter_by_id(id)
        .first()
        .exec(&mut db.clone())
        .await
        .unwrap()
}

pub async fn set_status(db: &Db, task: &mut Task, status: TaskStatus) {
    task.update()
        .status(status)
        .exec(&mut db.clone())
        .await
        .unwrap();
}
