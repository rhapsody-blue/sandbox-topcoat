//! `/logout`: ends the session.

use topcoat::{
    Result,
    context::Cx,
    router::{
        error::{SeeOther, see_other},
        href, route,
    },
};

use crate::auth::sign_out;

#[route(POST)]
pub async fn logout(cx: &Cx) -> Result<SeeOther> {
    sign_out(cx).await?;
    Ok(see_other(href!(crate::app::login::new).resolve(cx)))
}
