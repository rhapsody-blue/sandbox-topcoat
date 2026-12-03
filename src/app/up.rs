//! `/up`: the health check. Answers 200 once the server is running, without
//! touching the database, like Rails' `/up`.

use topcoat::{Result, context::Cx, router::route};

#[route(GET)]
async fn up(cx: &Cx) -> Result<&'static str> {
    Ok("OK")
}
