//! `/tasks/{task_id}/delete`: deletes a task.

use topcoat::{
    Result,
    context::Cx,
    router::{error::see_other, href, page},
    view::{View, view},
};

use super::{super::task_not_found, task_id};
use crate::{auth::require_user, db::db, models::Task, tasks::find_visible};

#[page(POST)]
pub async fn destroy(cx: &Cx) -> Result<impl View> {
    let user = require_user(cx).await?;
    let Some(task) = find_visible(cx, user, task_id(cx)).await? else {
        return Ok(view! { task_not_found() });
    };
    Task::filter_by_id(task.id)
        .delete()
        .exec(&mut db(cx))
        .await?;
    Err(see_other(href!(crate::app::_main::home).resolve(cx)).into())
}
