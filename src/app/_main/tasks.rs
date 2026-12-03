//! `/tasks/...`: the task pages, and view pieces they share.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    router::{StatusCode, href},
    runtime::signal,
    view::{StaticClass, View, attributes, class, component, element_id, view},
};

use crate::{
    components::{
        button::{ButtonSize, ButtonVariant, button_variants},
        input::input,
    },
    models::{Task, TaskStatus},
    tasks::{FieldErrors, TITLE_MAX_LENGTH, TaskForm},
    ui::{FIELD, PAGE_NARROW, alert, back_link, icons},
};

pub mod new;
pub mod task_id;

/// The URL of a task's page.
pub fn task_href(cx: &Cx, task: &Task) -> String {
    href!(task_id::show, task_id: task.id.to_string()).resolve(cx)
}

/// The URL that deletes a task (`POST`).
pub fn delete_href(cx: &Cx, task: &Task) -> String {
    href!(task_id::delete::destroy, task_id: task.id.to_string()).resolve(cx)
}

/// The confirmation text for deleting the task titled `title`.
pub fn delete_confirmation(title: &str) -> String {
    format!("Delete “{title}”? This action cannot be undone.")
}

/// The delete buttons. Their colors are spelled out instead of
/// layered on a Topcoat UI variant, because there is no tailwind-merge to
/// resolve conflicting `text-*` and `hover:bg-*` classes.
const DELETE_BUTTON: StaticClass = class!(
    "inline-flex shrink-0 items-center justify-center border text-sm font-medium whitespace-nowrap transition-colors outline-none select-none",
    "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
    "h-9 gap-2 rounded-lg border-border bg-background px-4 text-destructive hover:bg-destructive/10",
);
const DELETE_ICON_BUTTON: StaticClass = class!(
    "inline-flex shrink-0 items-center justify-center border text-sm font-medium whitespace-nowrap transition-colors outline-none select-none",
    "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
    "size-8 rounded-lg border-transparent text-muted-foreground hover:bg-destructive/10 hover:text-destructive",
);

/// A Delete button that asks for confirmation in a modal before posting to
/// the task's delete URL. `compact` renders the icon-only button of the list.
///
/// The modal's visibility is a Topcoat runtime signal, toggled in the browser
/// without a server round trip. Each button has its own signal, so loops that
/// render it need `#[key(...)]`.
#[component]
pub async fn delete_button(
    cx: &Cx,
    title: String,
    action: String,
    compact: bool,
) -> Result<impl View> {
    let open = signal(cx, || false);
    let title_id = element_id(cx);
    let message_id = element_id(cx);
    let trigger_class = if compact {
        DELETE_ICON_BUTTON
    } else {
        DELETE_BUTTON
    };
    Ok(view! {
        <button
            type="button"
            aria-label=(format!("Delete {title}"))
            aria-haspopup="dialog"
            class=(trigger_class)
            @click=$(|_e| open.set(true))
        >
            icon(data: icons::TRASH)
            if !compact {
                "Delete"
            }
        </button>
        <div
            class="fixed inset-0 z-50 grid place-items-center bg-black/10 p-4 text-left whitespace-normal backdrop-blur-xs"
            :hidden=$(!open.get())
            @click=$(|_e| open.set(false))
        >
            <div
                role="alertdialog"
                aria-modal="true"
                aria-labelledby=(&title_id)
                aria-describedby=(&message_id)
                class="w-full max-w-sm rounded-xl bg-popover p-4 text-popover-foreground shadow-lg ring-1 ring-foreground/10"
                @click="event.stopPropagation()"
            >
                <div class="grid gap-1.5">
                    <h2 id=(&title_id) class="text-base font-medium">"Delete task?"</h2>
                    <p id=(&message_id) class="text-sm text-muted-foreground">
                        (delete_confirmation(&title))
                    </p>
                </div>
                <form
                    method="post"
                    action=(action)
                    class="-mx-4 mt-4 -mb-4 flex flex-col-reverse gap-2 rounded-b-xl border-t bg-muted/50 p-4 sm:flex-row sm:justify-end"
                >
                    <button
                        type="button"
                        class=(button_variants(ButtonVariant::Outline, ButtonSize::Md))
                        @click=$(|_e| open.set(false))
                    >
                        "Cancel"
                    </button>
                    <button
                        type="submit"
                        class=(button_variants(
                            ButtonVariant::Destructive,
                            ButtonSize::Md,
                        ))
                    >
                        "Delete task"
                    </button>
                </form>
            </div>
        </div>
    })
}

/// The status as a colored pill.
#[component]
pub async fn status_badge(cx: &Cx, status: TaskStatus) -> Result<impl View> {
    let colors = match status {
        TaskStatus::Todo => "bg-secondary text-secondary-foreground",
        TaskStatus::InProgress => "bg-orange-50 text-orange-700",
        TaskStatus::Done => "bg-emerald-50 text-emerald-700",
    };
    Ok(view! {
        <span
            class=(class!(
                "inline-flex h-5 w-fit shrink-0 items-center justify-center rounded-4xl px-2 py-1 text-[10px] font-medium whitespace-nowrap",
                colors,
            ))
        >
            (status.label())
        </span>
    })
}

/// "Task not found." with a 404 status: for unknown IDs and other users' tasks.
#[component]
pub async fn task_not_found(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        (StatusCode::NOT_FOUND)
        <section class=(PAGE_NARROW)>
            back_link(
                href: href!(crate::app::_main::home).resolve(cx),
                label: "Back to tasks"
            )
            alert("Task not found.")
        </section>
    })
}

/// The form shared by the new and edit pages. The status select appears only
/// when editing.
#[component]
pub async fn task_form(
    cx: &Cx,
    action: String,
    form: TaskForm,
    errors: FieldErrors,
    submit_label: &'static str,
    cancel_href: String,
) -> Result<impl View> {
    let selected_status = form.status.as_deref().and_then(TaskStatus::parse);
    Ok(view! {
        <form
            method="post"
            action=(action)
            class="grid gap-5"
            novalidate=(!errors.is_empty())
        >
            <div class="grid gap-2 text-xs font-semibold text-foreground/80">
                <label for="task_title">
                    "Task name "
                    <span class="text-rose-600">"*"</span>
                </label>
                input(
                    attrs: attributes! {
                        type="text"
                        id="task_title"
                        name="title"
                        required=(true)
                        maxlength=(TITLE_MAX_LENGTH)
                        placeholder="e.g. Prepare project proposal"
                        value=(form.title)
                        aria-invalid=(errors.title.is_some().then_some("true"))
                        aria-describedby=(errors
                            .title
                            .is_some()
                            .then_some("task_title_error"))
                    }
                )
                if let Some(message) = errors.title {
                    <p
                        id="task_title_error"
                        class="text-xs font-normal text-destructive"
                    >
                        (message)
                    </p>
                }
            </div>

            <div class="grid gap-2 text-xs font-semibold text-foreground/80">
                <label for="task_description">
                    "Description "
                    <span class="ml-1 text-[11px] font-normal text-muted-foreground">
                        "Optional"
                    </span>
                </label>
                <textarea
                    id="task_description"
                    name="description"
                    rows="5"
                    placeholder="Add a few details to help you get started..."
                    class=(class!(FIELD, "min-h-28 resize-y py-2"))
                    aria-invalid=(errors.description.is_some().then_some("true"))
                    aria-describedby=(errors
                        .description
                        .is_some()
                        .then_some("task_description_error"))
                >
                    (form.description)
                </textarea>
                if let Some(message) = errors.description {
                    <p
                        id="task_description_error"
                        class="text-xs font-normal text-destructive"
                    >
                        (message)
                    </p>
                }
            </div>

            if form.status.is_some() {
                <div class="grid gap-2 text-xs font-semibold text-foreground/80">
                    <label for="task_status">"Status"</label>
                    <div class="relative">
                        <select
                            id="task_status"
                            name="status"
                            class=(class!(FIELD, "h-9 appearance-none pr-8"))
                            aria-invalid=(errors.status.is_some().then_some("true"))
                            aria-describedby=(errors
                                .status
                                .is_some()
                                .then_some("task_status_error"))
                        >
                            for status in TaskStatus::ALL {
                                <option
                                    value=(status.as_str())
                                    selected=(selected_status == Some(status))
                                >
                                    (status.label())
                                </option>
                            }
                        </select>
                        <span
                            class="pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2 text-muted-foreground"
                        >
                            icon(data: icons::CHEVRON_DOWN)
                        </span>
                    </div>
                    if let Some(message) = errors.status {
                        <p
                            id="task_status_error"
                            class="text-xs font-normal text-destructive"
                        >
                            (message)
                        </p>
                    }
                </div>
            }

            <div
                class="flex items-center justify-between gap-4 border-t pt-4 text-[10px] text-muted-foreground max-sm:flex-col max-sm:items-start"
            >
                <span>
                    <span class="text-rose-600">"*"</span>
                    " Required field"
                </span>
                <div class="flex items-center gap-2 self-end">
                    <a
                        href=(cancel_href)
                        class=(button_variants(ButtonVariant::Outline, ButtonSize::Md))
                    >
                        "Cancel"
                    </a>
                    <button
                        type="submit"
                        class=(button_variants(ButtonVariant::Primary, ButtonSize::Md))
                    >
                        icon(data: icons::CHECK)
                        (submit_label)
                    </button>
                </div>
            </div>
        </form>
    })
}
