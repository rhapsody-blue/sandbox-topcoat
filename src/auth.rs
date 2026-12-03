//! Signing in and out, and finding the signed-in user.
//!
//! Topcoat issues the session token in a hardened cookie (`__Host-session`); the
//! `sessions` table holds only the token's SHA-256 hash, the user, and the
//! expiry. There is no middleware: pages and routes call [`require_user`]
//! themselves, as Topcoat recommends ("functions, not middlewares").

use std::{
    collections::{HashMap, VecDeque},
    net::IpAddr,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

use toasty::stmt::Timestamp;
use topcoat::{
    Result,
    context::{Cx, context, memoize},
    router::{
        error::see_other,
        href,
        request::{client_ip, headers, method, uri},
    },
    session,
};

use crate::{
    db::db,
    models::{Session, User, user},
};

/// The signed-in user, or `None` when the request has no valid session.
///
/// The user (and so the role) is read from the database on every request, so
/// granting or revoking admin applies on the next request. Memoized: the
/// layout and the page share one lookup.
#[memoize(as_ref)]
pub async fn current_user(cx: &Cx) -> Result<Option<User>> {
    let Some(token_hash) = session::token_hash(cx).await? else {
        return Ok(None);
    };
    let mut db = db(cx);
    let Some(session) = Session::filter_by_token_hash(token_hash.to_vec())
        .first()
        .exec(&mut db)
        .await?
    else {
        return Ok(None);
    };
    if session.expires_at <= Timestamp::now() {
        return Ok(None);
    }
    Ok(User::filter_by_id(session.user_id)
        .first()
        .exec(&mut db)
        .await?)
}

/// The signed-in user. Without one, redirects to the login page, which sends
/// the user back to this page afterwards (for `GET` requests).
pub async fn require_user(cx: &Cx) -> Result<&User> {
    if let Some(user) = current_user(cx).await?.as_ref() {
        return Ok(user);
    }
    let login = href!(crate::app::login::new);
    let location = match uri(cx).path_and_query() {
        Some(path) if method(cx) == "GET" && path.as_str() != "/" => {
            login.query([("return_to", path.as_str())]).resolve(cx)
        }
        _ => login.resolve(cx),
    };
    Err(see_other(location).into())
}

/// Checks an email address and password, returning the user they belong to.
pub async fn authenticate(cx: &Cx, email_address: &str, password: &str) -> Result<Option<User>> {
    /// Verified against when the email address is unknown, so a wrong address
    /// takes as long as a wrong password and does not reveal which accounts exist.
    static DUMMY_DIGEST: LazyLock<String> = LazyLock::new(|| user::hash_password("dummy"));

    let email_address = user::normalize_email_address(email_address);
    let user = User::filter_by_email_address(&email_address)
        .first()
        .exec(&mut db(cx))
        .await?;
    Ok(match user {
        Some(user) if user.verify_password(password) => Some(user),
        Some(_) => None,
        None => {
            user::verify_password(password, &DUMMY_DIGEST);
            None
        }
    })
}

/// Starts a session for `user`: issues a fresh token cookie and records it.
pub async fn sign_in(cx: &Cx, user: &User) -> Result<()> {
    let session = session::start(cx).await?;
    let user_agent = headers(cx)
        .get("user-agent")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.chars().take(512).collect::<String>());
    toasty::create!(Session {
        token_hash: session.token_hash.to_vec(),
        user_id: user.id,
        expires_at: Timestamp::try_from(session.expires_at)?,
        ip_address: client_ip(cx).map(|ip| ip.to_string()),
        user_agent,
    })
    .exec(&mut db(cx))
    .await?;
    Ok(())
}

/// Ends the current session: deletes its record and clears the cookie.
pub async fn sign_out(cx: &Cx) -> Result<()> {
    if let Some(token_hash) = session::stop(cx).await? {
        Session::filter_by_token_hash(token_hash.to_vec())
            .delete()
            .exec(&mut db(cx))
            .await?;
    }
    Ok(())
}

/// Where to go after signing in: `return_to` when it is a path on this site,
/// otherwise the task list. Rejects absolute and protocol-relative URLs so the
/// login form cannot be used as an open redirect.
pub fn safe_return_path(return_to: Option<&str>) -> Option<&str> {
    return_to.filter(|path| {
        path.starts_with('/')
            && !path.starts_with("//")
            && !path.starts_with("/\\")
            && !path.chars().any(char::is_control)
    })
}

/// Limits login attempts per client IP address: at most `limit` within
/// `window`. Kept in memory, so the count resets when the server restarts and
/// is not shared between instances.
pub struct LoginRateLimiter {
    limit: usize,
    window: Duration,
    attempts: Mutex<HashMap<Option<IpAddr>, VecDeque<Instant>>>,
}

impl LoginRateLimiter {
    pub fn new(limit: usize, window: Duration) -> Self {
        Self {
            limit,
            window,
            attempts: Mutex::default(),
        }
    }

    /// Records an attempt from `ip` and returns whether it is within the limit.
    pub fn allow(&self, ip: Option<IpAddr>, now: Instant) -> bool {
        let mut attempts = self
            .attempts
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let expired = |at: &Instant| now.duration_since(*at) >= self.window;
        // Forget clients whose attempts have all expired, so the map stays small.
        attempts.retain(|_, times| !times.back().is_none_or(expired));

        let times = attempts.entry(ip).or_default();
        while times.front().is_some_and(expired) {
            times.pop_front();
        }
        if times.len() >= self.limit {
            return false;
        }
        times.push_back(now);
        true
    }
}

impl Default for LoginRateLimiter {
    /// 10 attempts per 3 minutes, as in the other sandboxes.
    fn default() -> Self {
        Self::new(10, Duration::from_secs(3 * 60))
    }
}

/// Records a login attempt for the current client; `false` once over the limit.
pub fn allow_login_attempt(cx: &Cx) -> bool {
    context::<LoginRateLimiter>(cx).allow(client_ip(cx), Instant::now())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_local_return_paths() {
        assert_eq!(safe_return_path(Some("/tasks/1?x=y")), Some("/tasks/1?x=y"));
        for rejected in [
            None,
            Some(""),
            Some("https://evil.example"),
            Some("//evil.example"),
            Some("/\\evil.example"),
            Some("tasks"),
            Some("/a\nb"),
        ] {
            assert_eq!(safe_return_path(rejected), None, "{rejected:?}");
        }
    }

    #[test]
    fn limits_attempts_per_ip_within_the_window() {
        let limiter = LoginRateLimiter::new(2, Duration::from_secs(60));
        let ip = Some(IpAddr::from([10, 0, 0, 1]));
        let other = Some(IpAddr::from([10, 0, 0, 2]));
        let start = Instant::now();

        assert!(limiter.allow(ip, start));
        assert!(limiter.allow(ip, start));
        assert!(!limiter.allow(ip, start + Duration::from_secs(59)));
        assert!(limiter.allow(other, start));
        assert!(limiter.allow(ip, start + Duration::from_secs(60)));
    }
}
