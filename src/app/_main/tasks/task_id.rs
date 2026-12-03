//! `/tasks/{task_id}`: one task.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    router::{href, module_param, page},
    view::{View, ViewExt, class, view},
};

use super::{delete_confirmation, status_badge, task_not_found};
use crate::{
    auth::require_user,
    components::button::{ButtonSize, ButtonVariant, button_variants},
    tasks::find_visible,
    ui::{CARD, PAGE_NARROW, back_link, icons},
};

pub mod delete;
pub mod edit;

module_param!(pub task_id);

#[page]
pub async fn show(cx: &Cx) -> Result<impl View> {
    let user = require_user(cx).await?;
    let Some(task) = find_visible(cx, user, task_id(cx)).await? else {
        return Ok(view! { task_not_found() }.boxed());
    };
    let id = task.id.to_string();
    Ok(view! {
        <section class=(PAGE_NARROW)>
            back_link(
                href: href!(crate::app::_main::home).resolve(cx),
                label: "Back to tasks"
            )
            <div class=(class!(CARD, "p-7 max-md:p-5"))>
                <div class="mb-5 flex items-center gap-3">
                    status_badge(status: task.status)
                </div>
                <h1
                    class="mb-3 text-[28px] font-bold tracking-tight break-words max-md:text-2xl"
                >
                    (&task.title)
                </h1>
                <p
                    class="mb-6 min-h-10 text-sm leading-relaxed whitespace-pre-wrap text-muted-foreground"
                >
                    (task
                        .description
                        .as_deref()
                        .unwrap_or("No description has been added."))
                </p>
                <div class="flex justify-end gap-2 border-t pt-5">
                    <form
                        method="post"
                        action=(href!(delete::destroy, task_id: id.clone()))
                        data-confirm=(delete_confirmation(&task))
                    >
                        <button
                            type="submit"
                            aria-label=(format!("Delete {}", task.title))
                            class=(class!(
                                button_variants(ButtonVariant::Outline, ButtonSize::Md),
                                "text-destructive hover:bg-destructive/10",
                            ))
                        >
                            icon(data: icons::TRASH)
                            "Delete"
                        </button>
                    </form>
                    <a
                        href=(href!(edit::edit, task_id: id))
                        class=(button_variants(ButtonVariant::Primary, ButtonSize::Md))
                    >
                        "Edit task"
                    </a>
                </div>
            </div>
        </section>
    }
    .boxed())
}
