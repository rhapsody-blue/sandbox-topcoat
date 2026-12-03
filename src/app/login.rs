//! `/login`: the login form and its submission.

use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    router::{StatusCode, content::Form, error::see_other, href, page, query_params},
    view::{View, attributes, class, component, view},
};

use crate::{
    auth::{allow_login_attempt, authenticate, current_user, safe_return_path, sign_in},
    components::{
        button::{ButtonSize, ButtonVariant, button_variants},
        input::input,
    },
    ui::{alert, logo},
};

#[query_params(error = bad_request)]
struct LoginQuery {
    return_to: Option<String>,
}

#[derive(Deserialize)]
struct LoginForm {
    email_address: String,
    password: String,
    return_to: Option<String>,
}

/// Where to go after signing in.
fn after_login(return_to: Option<&str>) -> &str {
    safe_return_path(return_to).unwrap_or("/")
}

#[page(with(crate::app::title("Log in")))]
pub async fn new(cx: &Cx) -> Result<impl View> {
    let return_to = query_params::<LoginQuery>(cx)?.return_to.clone();
    if current_user(cx).await?.is_some() {
        return Err(see_other(after_login(return_to.as_deref())).into());
    }
    Ok(view! {
        login_card(alert: None, email_address: String::new(), return_to: return_to)
    })
}

#[page(POST, with(crate::app::title("Log in")))]
async fn create(cx: &Cx, Form(form): Form<LoginForm>) -> Result<impl View> {
    let (status, message) = if !allow_login_attempt(cx) {
        (
            StatusCode::TOO_MANY_REQUESTS,
            "Too many attempts. Try again later.",
        )
    } else if let Some(user) = authenticate(cx, &form.email_address, &form.password).await? {
        sign_in(cx, &user).await?;
        return Err(see_other(after_login(form.return_to.as_deref())).into());
    } else {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            "Try another email address or password.",
        )
    };
    Ok(view! {
        (status)
        login_card(
            alert: Some(message),
            email_address: form.email_address,
            return_to: form.return_to
        )
    })
}

#[component]
async fn login_card(
    cx: &Cx,
    alert: Option<&'static str>,
    email_address: String,
    return_to: Option<String>,
) -> Result<impl View> {
    let return_to = safe_return_path(return_to.as_deref()).map(str::to_owned);
    Ok(view! {
        <main class="grid min-h-screen place-items-center px-6 py-12">
            <section
                class="w-full max-w-sm rounded-xl border bg-card p-8 text-card-foreground shadow-sm"
            >
                <div class="mb-6">logo(size: 44.0)</div>
                <h1 class="text-2xl font-bold">"Welcome to Task Manager"</h1>
                <p class="mt-2 text-sm leading-6 text-muted-foreground">
                    "Sign in to create and manage your tasks."
                </p>

                if let Some(message) = alert {
                    <div class="mt-4">alert((message))</div>
                }

                <form method="post" action=(href!(create)) class="mt-6 grid gap-4">
                    if let Some(return_to) = return_to {
                        <input type="hidden" name="return_to" value=(return_to)>
                    }
                    <div class="grid gap-2 text-xs font-semibold text-foreground/80">
                        <label for="email_address">"Email address"</label>
                        input(
                            attrs: attributes! {
                                type="email"
                                id="email_address"
                                name="email_address"
                                required=(true)
                                autofocus=(true)
                                autocomplete="username"
                                value=(email_address)
                            }
                        )
                    </div>
                    <div class="grid gap-2 text-xs font-semibold text-foreground/80">
                        <label for="password">"Password"</label>
                        input(
                            attrs: attributes! {
                                type="password"
                                id="password"
                                name="password"
                                required=(true)
                                autocomplete="current-password"
                                maxlength="72"
                            }
                        )
                    </div>
                    <button
                        type="submit"
                        class=(class!(
                            button_variants(ButtonVariant::Primary, ButtonSize::Md),
                            "mt-2 w-full",
                        ))
                    >
                        "Log in"
                    </button>
                </form>
            </section>
        </main>
    })
}
