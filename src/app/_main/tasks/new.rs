//! `/tasks/new`: the new task form and its submission.

use topcoat::{
    Result,
    context::Cx,
    router::{StatusCode, content::Form, error::see_other, href, page},
    view::{View, class, component, view},
};

use super::{task_form, task_href};
use crate::{
    auth::require_user,
    db::db,
    models::Task,
    tasks::{FieldErrors, TaskForm},
    ui::{CARD, PAGE_NARROW, back_link, page_header},
};

#[page(with(crate::app::title("New task")))]
pub async fn new(cx: &Cx) -> Result<impl View> {
    require_user(cx).await?;
    Ok(view! { new_task_page(form: TaskForm::default(), errors: FieldErrors::default()) })
}

#[page(POST, with(crate::app::title("New task")))]
async fn create(cx: &Cx, Form(mut form): Form<TaskForm>) -> Result<impl View> {
    let user = require_user(cx).await?;
    // The status is only set on the edit page; new tasks start as "To do".
    form.status = None;
    let task = match form.validate() {
        Ok(task) => task,
        Err(errors) => {
            return Ok(view! {
                (StatusCode::UNPROCESSABLE_ENTITY)
                new_task_page(form: form, errors: errors)
            });
        }
    };
    let task = toasty::create!(Task {
        title: task.title,
        description: task.description,
        owner_id: user.id,
    })
    .exec(&mut db(cx))
    .await?;
    Err(see_other(task_href(cx, &task)).into())
}

#[component]
async fn new_task_page(cx: &Cx, form: TaskForm, errors: FieldErrors) -> Result<impl View> {
    let home = href!(crate::app::_main::home).resolve(cx);
    Ok(view! {
        <section class=(PAGE_NARROW)>
            back_link(href: home.clone(), label: "Back to tasks")
            page_header(
                title: "Create a task",
                subtitle: "Write it down, then make it happen."
            )
            <div class=(class!(CARD, "p-6 max-md:p-4"))>
                task_form(
                    action: href!(create).resolve(cx),
                    form: form,
                    errors: errors,
                    submit_label: "Create task",
                    cancel_href: home
                )
            </div>
        </section>
    })
}
