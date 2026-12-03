//! The signed-in part of the app: pages with the sidebar. A group, so it adds
//! no URL segment.

pub mod tasks;

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    router::{Slot, href, layout, page},
    view::{Length, View, class, view},
};

use tasks::{delete_confirmation, delete_href, status_badge, task_href};

use crate::{
    auth::{current_user, require_user},
    components::button::{ButtonSize, ButtonVariant, button_variants},
    ui::{CARD, PAGE_WIDE, icons, logo},
};

#[layout]
async fn sidebar(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    let user = current_user(cx).await?.as_ref();
    Ok(view! {
        <div class="min-h-screen">
            <aside
                class="relative border-b bg-sidebar px-4 py-3 md:fixed md:inset-y-0 md:left-0 md:w-56 md:border-r md:border-b-0 md:p-5"
            >
                <a
                    href=(href!(home))
                    class="inline-flex items-center gap-2.5 text-lg font-bold tracking-tight"
                >
                    logo(size: 28.0)
                    <span>"Task Manager"</span>
                </a>
                <nav
                    class="mt-8 max-md:absolute max-md:top-2.5 max-md:right-4 max-md:mt-0"
                >
                    <a
                        href=(href!(home))
                        class="inline-flex items-center gap-2 rounded-md px-2.5 py-2 text-sm font-medium hover:bg-sidebar-accent"
                    >
                        icon(data: icons::LIST_TODO)
                        "Tasks"
                    </a>
                </nav>
                if let Some(user) = user {
                    <div
                        class="mt-8 border-t pt-4 md:absolute md:inset-x-5 md:bottom-5"
                    >
                        <p class="mb-2 truncate text-xs text-muted-foreground">
                            "Signed in as "
                            <span class="font-medium">(&user.email_address)</span>
                            if user.is_admin() {
                                " (admin)"
                            }
                        </p>
                        <form method="post" action=(href!(crate::app::logout::logout))>
                            <button
                                type="submit"
                                class=(button_variants(ButtonVariant::Ghost, ButtonSize::Sm))
                            >
                                icon(data: icons::LOG_OUT)
                                "Log out"
                            </button>
                        </form>
                    </div>
                }
            </aside>
            <main class="min-h-screen md:ml-56">(slot)</main>
        </div>
    })
}

/// `/`: the task list.
#[page]
pub async fn home(cx: &Cx) -> Result<impl View> {
    let user = require_user(cx).await?;
    let tasks = crate::tasks::visible_to(cx, user).await?;
    let new_task = href!(tasks::new::new).resolve(cx);
    Ok(view! {
        <section class=(PAGE_WIDE)>
            <div class="mb-6 flex items-center justify-between gap-4">
                <div>
                    <h1 class="mb-1 text-2xl font-bold">"Tasks"</h1>
                    <p class="m-0 text-sm text-muted-foreground">
                        "Create and manage your tasks."
                    </p>
                </div>
                <a
                    href=(&new_task)
                    class=(button_variants(ButtonVariant::Primary, ButtonSize::Md))
                >
                    icon(data: icons::PLUS)
                    "New task"
                </a>
            </div>

            <div class=(class!(CARD, "rounded-lg"))>
                if tasks.is_empty() {
                    <div
                        class="flex min-h-56 flex-col items-center justify-center p-8 text-center"
                    >
                        <span class="mb-3 text-muted-foreground">
                            icon(data: icons::LIST_TODO, size: Length::px(32.0))
                        </span>
                        <h2 class="mb-1 text-base font-semibold">"No tasks yet"</h2>
                        <p class="mb-4 text-sm text-muted-foreground">
                            "Create a task to get started."
                        </p>
                        <a
                            href=(&new_task)
                            class=(button_variants(
                                ButtonVariant::Outline,
                                ButtonSize::Md,
                            ))
                        >
                            "Create task"
                        </a>
                    </div>
                } else {
                    <div class="relative w-full overflow-x-auto">
                        <table class="w-full text-sm">
                            <thead>
                                <tr class="border-b bg-foreground/[0.02]">
                                    <th
                                        class="h-10 py-0 pr-2 pl-5 text-left align-middle font-medium whitespace-nowrap"
                                    >
                                        "Task"
                                    </th>
                                    <th
                                        class="h-10 px-2 text-left align-middle font-medium whitespace-nowrap"
                                    >
                                        "Status"
                                    </th>
                                    <th class="h-10 py-0 pr-4 pl-2 text-right align-middle">
                                        <span class="sr-only">"Actions"</span>
                                    </th>
                                </tr>
                            </thead>
                            <tbody class="[&_tr:last-child]:border-0">
                                for task in &tasks {
                                    <tr
                                        class="border-b transition-colors hover:bg-foreground/[0.03]"
                                    >
                                        <td class="max-w-0 py-2 pr-2 pl-5 align-middle">
                                            <a href=(task_href(cx, task)) class="grid gap-1">
                                                <strong class="truncate font-medium hover:text-primary">
                                                    (&task.title)
                                                </strong>
                                                if let Some(description) = &task.description {
                                                    <span class="truncate text-xs text-muted-foreground">
                                                        (description)
                                                    </span>
                                                }
                                            </a>
                                        </td>
                                        <td class="p-2 align-middle whitespace-nowrap">
                                            status_badge(status: task.status)
                                        </td>
                                        <td
                                            class="py-2 pr-4 pl-2 text-right align-middle whitespace-nowrap"
                                        >
                                            <form
                                                method="post"
                                                action=(delete_href(cx, task))
                                                data-confirm=(delete_confirmation(task))
                                                class="inline-flex"
                                            >
                                                <button
                                                    type="submit"
                                                    aria-label=(format!("Delete {}", task.title))
                                                    class=(button_variants(
                                                        ButtonVariant::Ghost,
                                                        ButtonSize::Icon,
                                                    ))
                                                >
                                                    icon(data: icons::TRASH)
                                                </button>
                                            </form>
                                        </td>
                                    </tr>
                                }
                            </tbody>
                        </table>
                    </div>
                }
            </div>
        </section>
    })
}
