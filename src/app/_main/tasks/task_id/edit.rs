//! `/tasks/{task_id}/edit`: the edit form and its submission.

use topcoat::{
    Result,
    context::Cx,
    router::{StatusCode, content::Form, error::see_other, href, page},
    view::{View, ViewExt, class, component, view},
};

use super::{super::task_form, super::task_href, super::task_not_found, task_id};
use crate::{
    auth::require_user,
    db::db,
    models::Task,
    tasks::{FieldErrors, TaskForm, find_visible},
    ui::{CARD, PAGE_NARROW, back_link, page_header},
};

#[page(with(crate::app::title("Edit task")))]
pub async fn edit(cx: &Cx) -> Result<impl View> {
    let user = require_user(cx).await?;
    let Some(task) = find_visible(cx, user, task_id(cx)).await? else {
        return Ok(view! { task_not_found() }.boxed());
    };
    let form = TaskForm::from_task(&task);
    Ok(view! { edit_task_page(task: task, form: form, errors: FieldErrors::default()) }.boxed())
}

#[page(POST, with(crate::app::title("Edit task")))]
async fn update(cx: &Cx, Form(mut form): Form<TaskForm>) -> Result<impl View> {
    let user = require_user(cx).await?;
    let Some(mut task) = find_visible(cx, user, task_id(cx)).await? else {
        return Ok(view! { task_not_found() }.boxed());
    };
    // A form without the status field keeps the current status.
    form.status
        .get_or_insert_with(|| task.status.as_str().to_owned());
    let valid = match form.validate() {
        Ok(valid) => valid,
        Err(errors) => {
            return Ok(view! {
                (StatusCode::UNPROCESSABLE_ENTITY)
                edit_task_page(task: task, form: form, errors: errors)
            }
            .boxed());
        }
    };
    let mut update = task
        .update()
        .title(valid.title)
        .description(valid.description);
    if let Some(status) = valid.status {
        update = update.status(status);
    }
    update.exec(&mut db(cx)).await?;
    Err(see_other(task_href(cx, &task)).into())
}

#[component]
async fn edit_task_page(
    cx: &Cx,
    task: Task,
    form: TaskForm,
    errors: FieldErrors,
) -> Result<impl View> {
    let task_url = task_href(cx, &task);
    Ok(view! {
        <section class=(PAGE_NARROW)>
            back_link(href: task_url.clone(), label: "Back to task")
            page_header(
                title: "Edit task",
                subtitle: "Make changes to keep things up to date."
            )
            <div class=(class!(CARD, "p-6 max-md:p-4"))>
                task_form(
                    action: href!(update, task_id: task.id.to_string()).resolve(cx),
                    form: form,
                    errors: errors,
                    submit_label: "Save changes",
                    cancel_href: task_url
                )
            </div>
        </section>
    })
}
