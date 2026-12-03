//! The signed-in part of the app: pages with the sidebar. A group, so it adds
//! no URL segment.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    router::{Slot, href, layout, page},
    view::{View, view},
};

use crate::{
    auth::{current_user, require_user},
    components::button::{ButtonSize, ButtonVariant, button_variants},
    ui::{icons, logo},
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

/// Placeholder until the task list arrives in Phase 4.
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let user = require_user(cx).await?;
    Ok(view! {
        <section class="mx-auto w-full max-w-[1120px] px-6 pt-10 pb-6 md:px-[42px]">
            <h1 class="text-2xl font-bold">"Tasks"</h1>
            <p class="mt-2 text-sm text-muted-foreground">
                "Signed in as "
                (&user.email_address)
                "."
            </p>
        </section>
    })
}
