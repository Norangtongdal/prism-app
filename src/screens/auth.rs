//! Start/login account views using the existing email-password API contract.
use super::{
    account::{self, AccountContext},
    account_data::SSO_BUTTONS,
    interests::AuthTopBar,
};
use crate::{core, types::Screen};
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

#[derive(Clone, Copy, PartialEq, Eq)]
enum AuthFixture {
    None,
    PasswordStep,
    Processing,
    #[cfg(debug_assertions)]
    Failure,
}

fn auth_fixture() -> AuthFixture {
    #[cfg(debug_assertions)]
    {
        match crate::debug::frame_from_query() {
            Some(crate::debug::DebugFrame::LoginProcessing) => AuthFixture::Processing,
            Some(crate::debug::DebugFrame::LoginFailure) => AuthFixture::Failure,
            Some(crate::debug::DebugFrame::LoginPassword | crate::debug::DebugFrame::RegisterPassword) => {
                AuthFixture::PasswordStep
            },
            _ => AuthFixture::None,
        }
    }
    #[cfg(not(debug_assertions))]
    {
        AuthFixture::None
    }
}

fn debug_mode() -> bool {
    #[cfg(debug_assertions)]
    {
        crate::debug::frame_from_query().is_some()
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

#[component]
pub fn Account(
    screen: RwSignal<Screen>,
    token: RwSignal<Option<String>>,
    restore_error: RwSignal<String>,
    email: RwSignal<String>,
    password: RwSignal<String>,
) -> impl IntoView {
    let fixture = auth_fixture();
    let password_step =
        RwSignal::new(screen.get_untracked() == Screen::Register || fixture == AuthFixture::PasswordStep);
    let context = AccountContext {
        screen,
        token,
        restore_error,
        email,
        password,
        submitting: RwSignal::new(fixture == AuthFixture::Processing),
        error: RwSignal::new(String::new()),
        session_notice: RwSignal::new(String::new()),
        route_error: RwSignal::new(String::new()),
        debug_fixture: debug_mode(),
    };
    #[cfg(debug_assertions)]
    if fixture == AuthFixture::Failure {
        email.set("nayeon@example".into());
        context
            .error
            .set("이메일 또는 비밀번호를 다시 확인해 주세요.".into());
    } else if fixture == AuthFixture::PasswordStep {
        email.set("nayeon@example.com".into());
    }

    view! {
        <section class="auth-screen login-screen" aria-labelledby="account-title">
            <AuthTopBar on_back=move |_| back_from_account(context, password_step)/>
            {move || if context.screen.get() == Screen::Register || password_step.get() {
                view! { <PasswordEntry context=context password_step=password_step/> }.into_any()
            } else {
                view! { <EmailLoginFrame context=context password_step=password_step/> }.into_any()
            }}
        </section>
    }
}

fn back_from_account(context: AccountContext, password_step: RwSignal<bool>) {
    context.error.set(String::new());
    context.password.set(String::new());
    if context.screen.get_untracked() == Screen::Register {
        context.screen.set(Screen::Login);
        password_step.set(false);
    } else if password_step.get_untracked() {
        password_step.set(false);
    } else {
        context.email.set(String::new());
        context.screen.set(Screen::Start);
    }
}

#[component]
fn EmailLoginFrame(context: AccountContext, password_step: RwSignal<bool>) -> impl IntoView {
    let on_submit = move |event: SubmitEvent| {
        event.prevent_default();
        if context.debug_fixture || context.submitting.get_untracked() {
            return;
        }
        if core::valid_email(&context.email.get_untracked()) {
            context.error.set(String::new());
            password_step.set(true);
        } else {
            context
                .error
                .set("이메일 또는 비밀번호를 다시 확인해 주세요.".into());
        }
    };
    view! {
        <main class="login-body">
            <header class="login-heading">
                <h1 id="account-title">"로그인하고 시작해요"</h1>
                <p>"저장한 이슈와 내 생각 기록을"<br/>"어느 기기에서나 이어서 볼 수 있어요"</p>
            </header>
            <form class="auth-form" class:is-submitting=move || context.submitting.get()
                class:is-error=move || !context.error.get().is_empty() on:submit=on_submit novalidate>
                <div class="auth-email-group">
                    <input class="auth-email-input" type="email" maxlength="254" autocomplete="email" aria-label="이메일"
                        aria-invalid=move || (!context.error.get().is_empty()).to_string()
                        prop:disabled=move || context.submitting.get() prop:value=move || context.email.get()
                        placeholder="이메일 주소" on:input=move |event| context.email.set(event_target_value(&event))/>
                    <Show when=move || !context.error.get().is_empty()>
                        <p class="auth-error" role="alert">{move || context.error.get()}</p>
                    </Show>
                </div>
                <button type="submit" class="prism-button prism-button--primary auth-submit"
                    disabled=move || context.submitting.get() aria-busy=move || context.submitting.get().to_string()>
                    {move || if context.submitting.get() {
                        view! { <><img class="auth-spinner" src="public/brand/icons/loader-circle.svg" alt=""/>"처리 중"</> }.into_any()
                    } else { view! { "이메일로 로그인" }.into_any() }}
                </button>
                <Show when=move || !context.restore_error.get().is_empty()>
                    <p class="auth-error" role="alert">{move || context.restore_error.get()}</p>
                </Show>
                <Show when=move || !context.session_notice.get().is_empty()>
                    <p class="auth-session-notice" role="status">{move || context.session_notice.get()}</p>
                </Show>
            </form>
            <AccountSwitch context=context password_step=password_step/>
            <div class="auth-divider"><span></span><span>"또는"</span><span></span></div>
            <SocialButtons submitting=context.submitting/>
            <RouteError context=context/>
        </main>
    }
}

#[component]
fn PasswordEntry(context: AccountContext, password_step: RwSignal<bool>) -> impl IntoView {
    let register = move || context.screen.get() == Screen::Register;
    let on_submit = move |event: SubmitEvent| {
        event.prevent_default();
        if context.debug_fixture || context.submitting.get_untracked() {
            return;
        }
        if !core::valid_credentials(
            &context.email.get_untracked(),
            &context.password.get_untracked(),
        ) {
            let message = if core::valid_email(&context.email.get_untracked()) {
                "비밀번호는 12자 이상 입력해 주세요."
            } else {
                "이메일 주소를 다시 확인해 주세요."
            };
            context.error.set(message.into());
            return;
        }
        context.submitting.set(true);
        let is_register = register();
        if !is_register {
            password_step.set(false);
        }
        spawn_local(async move {
            account::submit_credentials(context, is_register).await;
        });
    };
    view! {
        <main class="password-body">
            <header class="login-heading">
                <h1>{move || if register() { "이메일로 가입하기" } else { "비밀번호를 입력해 주세요" }}</h1>
                <p class="password-email">{move || context.email.get()}</p>
            </header>
            <form class="auth-form password-form" on:submit=on_submit novalidate>
                <Show when=register>
                    <input class="auth-email-input" type="email" maxlength="254" autocomplete="email" aria-label="이메일"
                        aria-invalid=move || (!context.error.get().is_empty()).to_string()
                        prop:disabled=move || context.submitting.get() prop:value=move || context.email.get()
                        placeholder="이메일 주소" on:input=move |event| context.email.set(event_target_value(&event))/>
                </Show>
                <input type="password" minlength="12" maxlength="128"
                    autocomplete=move || if register() { "new-password" } else { "current-password" }
                    aria-label=move || if register() { "비밀번호 (12자 이상)" } else { "비밀번호" }
                    aria-invalid=move || (!context.error.get().is_empty()).to_string()
                    prop:disabled=move || context.submitting.get() prop:value=move || context.password.get()
                    placeholder=move || if register() { "비밀번호 (12자 이상)" } else { "비밀번호" }
                    on:input=move |event| context.password.set(event_target_value(&event))/>
                <p class="auth-error" role="alert">{move || context.error.get()}</p>
                <button type="submit" class="prism-button prism-button--primary auth-submit"
                    disabled=move || context.submitting.get() aria-busy=move || context.submitting.get().to_string()>
                    {move || if context.submitting.get() { "처리 중" } else if register() { "이메일로 가입하기" } else { "로그인하기" }}
                </button>
            </form>
        </main>
    }
}

#[component]
fn AccountSwitch(context: AccountContext, password_step: RwSignal<bool>) -> impl IntoView {
    view! {
        <p class="account-switch">
            <span>"아직 계정이 없나요?"</span>
            <button type="button" class="account-switch-link" disabled=move || context.submitting.get()
                on:click=move |_| {
                    context.error.set(String::new());
                    context.password.set(String::new());
                    context.screen.set(Screen::Register);
                    password_step.set(true);
                }>
                "회원가입하기"
            </button>
        </p>
    }
}

#[component]
fn SocialButtons(submitting: RwSignal<bool>) -> impl IntoView {
    let notice = RwSignal::new(String::new());
    let buttons = SSO_BUTTONS
        .into_iter()
        .map(|(_, label)| {
            view! {
                <button type="button" class="social-button" disabled=move || submitting.get()
                    on:click=move |_| notice.set("준비 중".into())>{label}</button>
            }
        })
        .collect_view();
    view! {
        <section class="social-login" aria-label="소셜 로그인">
            {buttons}
            <p class="social-notice" role="status">{move || notice.get()}</p>
        </section>
    }
}

#[component]
fn RouteError(context: AccountContext) -> impl IntoView {
    view! {
        <Show when=move || !context.route_error.get().is_empty()>
            <div class="inline-alert" role="alert">
                <p>{move || context.route_error.get()}</p>
                <button type="button" on:click=move |_| {
                    if context.debug_fixture { return; }
                    let Some(key) = context.token.get_untracked() else { return; };
                    context.route_error.set(String::new());
                    spawn_local(async move { account::route_after_login(key, context.screen, context.route_error).await; });
                }>
                    "다시 시도"
                </button>
            </div>
        </Show>
    }
}
