//! Figma section 05 (IA02 login, IA02-1 mock terms, IA03 interests).
//! Email accounts have no ownership verification or password recovery; SSO is
//! display-only.
use {
    super::account_data::SSO_PROVIDERS,
    crate::{
        api, core, session,
        types::{Auth, CATEGORIES, Items, Screen},
    },
    leptos::{ev::SubmitEvent, prelude::*, task::spawn_local},
    serde::Deserialize,
    serde_json::json,
};

#[derive(Deserialize)]
struct SessionRevocation {
    status: String,
}

async fn persist_session(token: &str) -> Result<bool, String> {
    match session::store(token).await {
        Ok(persisted) => Ok(persisted),
        Err(storage_error) => {
            let revoke = api::request::<SessionRevocation>("POST", "/v1/auth/logout", Some(token), None::<&()>).await;
            match revoke {
                Ok(reply) if reply.status == "ok" => Err(storage_error),
                _ => Err(format!(
                    "{storage_error} 서버 세션을 해제하지 못했을 수 있습니다. 다시 로그인해 주세요."
                )),
            }
        },
    }
}

/// Routes a signed-in user by whether interests exist; errors are surfaced,
/// never defaulted.
async fn route_after_login(key: String, screen: RwSignal<Screen>, error: RwSignal<String>) {
    match api::request::<Items<String>>("GET", "/v1/me/interests", Some(&key), None::<&()>).await {
        Ok(data) if data.items.is_empty() => screen.set(Screen::Interests),
        Ok(_) => screen.set(Screen::Home),
        Err(message) => error.set(format!(
            "로그인은 완료됐지만 관심 분야를 불러오지 못했어요. {message}"
        )),
    }
}

#[component]
pub fn Account(
    screen: RwSignal<Screen>,
    token: RwSignal<Option<String>>,
    restore_error: RwSignal<String>,
) -> impl IntoView {
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let session_notice = RwSignal::new(String::new());
    let route_error = RwSignal::new(String::new());
    let submitting = RwSignal::new(false);
    let register = move || screen.get() == Screen::Register;
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let (email_value, password_value) = (email.get_untracked(), password.get_untracked());
        if !core::valid_credentials(&email_value, &password_value) {
            error.set("이메일 형식과 12자 이상 비밀번호를 다시 확인해 주세요.".into());
            return;
        }
        let is_register = screen.get_untracked() == Screen::Register;
        submitting.set(true);
        error.set(String::new());
        session_notice.set(String::new());
        route_error.set(String::new());
        spawn_local(async move {
            let path = if is_register {
                "/v1/auth/register"
            } else {
                "/v1/auth/login"
            };
            let body = json!({"email": email_value.trim(), "password": password_value});
            match api::request::<Auth>("POST", path, None, Some(&body)).await {
                Ok(auth) => {
                    let persisted = match persist_session(&auth.token).await {
                        Ok(persisted) => persisted,
                        Err(message) => {
                            error.set(message);
                            submitting.set(false);
                            return;
                        },
                    };
                    password.set(String::new());
                    session::advance_generation();
                    token.set(Some(auth.token.clone()));
                    if !persisted {
                        session_notice.set("웹 미리보기에서는 로그인 정보를 이 실행 동안만 보관합니다.".into());
                    }
                    restore_error.set(String::new());
                    if is_register {
                        screen.set(Screen::Terms);
                    } else {
                        route_after_login(auth.token, screen, route_error).await;
                    }
                },
                Err(message) => error.set(message),
            }
            submitting.set(false);
        });
    };
    let retry_route = move |_| {
        let Some(key) = token.get_untracked() else {
            return;
        };
        route_error.set(String::new());
        spawn_local(async move { route_after_login(key, screen, route_error).await });
    };
    view! { <section class="page account" aria-labelledby="account-title">
        <button class="back" on:click=move |_| screen.set(Screen::Home)>"← 게스트로 둘러보기"</button>
        <img class="account-symbol" src="public/brand/prism-symbol.png" alt="" width="48" height="48"/>
        <h1 id="account-title">{move || if register() { "이메일로 가입하기" } else { "로그인하고 시작해요" }}</h1>
        <p class="description">"로그인하면 이슈 저장과 생각 기록을 연결된 Prism 서버의 내 계정에 남길 수 있어요."</p>
        <p class="state">"이메일 소유 확인과 비밀번호 찾기는 제공되지 않아요. 비밀번호를 잊으면 계정을 복구할 수 없어요."</p>
        <Show when=move || !restore_error.get().is_empty()>
            <p class="inline-alert" role="alert">{move || restore_error.get()}</p>
        </Show>
        <Show when=move || !session_notice.get().is_empty()>
            <p class="state" role="status">{move || session_notice.get()}</p>
        </Show>
        <form on:submit=submit novalidate>
            <label for="email">"이메일"</label>
            <input id="email" type="email" required maxlength="254" autocomplete="email" placeholder="이메일 주소"
                aria-invalid=move || (!error.get().is_empty()).to_string() aria-describedby="account-error"
                prop:disabled=move || submitting.get() prop:value=move || email.get()
                on:input=move |ev| email.set(event_target_value(&ev))/>
            <label for="password">"비밀번호 (12자 이상)"</label>
            <input id="password" type="password" required minlength="12" maxlength="128"
                autocomplete=move || if register() { "new-password" } else { "current-password" }
                aria-invalid=move || (!error.get().is_empty()).to_string() aria-describedby="account-error"
                prop:disabled=move || submitting.get() prop:value=move || password.get()
                on:input=move |ev| password.set(event_target_value(&ev))/>
            <p id="account-error" class="field-error" role="alert">{move || error.get()}</p>
            <button type="submit" disabled=move || submitting.get() aria-busy=move || submitting.get().to_string()>
                {move || match (submitting.get(), register()) {
                    (true, _) => "처리 중",
                    (false, true) => "이메일로 가입하기",
                    (false, false) => "이메일로 로그인",
                }}
            </button>
        </form>
        {move || (!route_error.get().is_empty()).then(|| view! {
            <div class="state" role="alert"><p>{route_error.get()}</p>
                <button on:click=retry_route>"다시 시도"</button>
                <button class="text-button" on:click=move |_| screen.set(Screen::Interests)>"관심 분야 고르기"</button>
                <button class="text-button" on:click=move |_| screen.set(Screen::Home)>"홈으로"</button>
            </div>
        })}
        <p class="row">{move || if register() { "이미 계정이 있나요?" } else { "아직 계정이 없나요?" }}
            <button class="text-button" disabled=move || submitting.get() on:click=move |_| {
                error.set(String::new());
                screen.set(if register() { Screen::Login } else { Screen::Register });
            }>{move || if register() { "로그인하기" } else { "회원가입하기" }}</button>
        </p>
        <p class="divider" aria-hidden="true">"또는"</p>
        <div class="sso-list" aria-label="소셜 로그인 (준비 중)">
            {SSO_PROVIDERS.into_iter().map(|name| view! {
                <button class="sso-button" type="button" disabled aria-disabled="true">{name} "로 계속하기 · 준비 중"</button>
            }).collect_view()}
        </div>
        <p class="description">"소셜 로그인은 아직 연결되지 않은 디자인 확인용 버튼입니다."</p>
    </section> }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Load {
    Loading,
    Ready,
    Failed,
}

#[component]
pub fn Interests(screen: RwSignal<Screen>, token: RwSignal<Option<String>>) -> impl IntoView {
    let choices = RwSignal::new(Vec::<String>::new());
    let load = RwSignal::new(Load::Loading);
    let load_error = RwSignal::new(String::new());
    let save_error = RwSignal::new(String::new());
    let saving = RwSignal::new(false);
    let reload = RwSignal::new(0_u32);
    let load_epoch = RwSignal::new(crate::core::RequestEpoch::default());
    let save_epoch = RwSignal::new(crate::core::RequestEpoch::default());
    Effect::new(move |_| {
        reload.track();
        let key = token.get();
        load_epoch.update(|epoch| {
            epoch.next();
        });
        let generation = load_epoch.get_untracked().current();
        save_epoch.update(|epoch| {
            epoch.next();
        });
        saving.set(false);
        let Some(key) = key else {
            choices.set(Vec::new());
            load.set(Load::Loading);
            return;
        };
        load.set(Load::Loading);
        spawn_local(async move {
            let result = api::request::<Items<String>>("GET", "/v1/me/interests", Some(&key), None::<&()>).await;
            if !load_epoch.get_untracked().accepts(generation) || token.get_untracked().as_deref() != Some(key.as_str())
            {
                return;
            }
            match result {
                Ok(data) => {
                    choices.set(data.items);
                    load.set(Load::Ready);
                },
                Err(message) => {
                    load_error.set(message);
                    load.set(Load::Failed);
                },
            }
        });
    });
    let count = move || choices.get().len();
    let all_selected = move || {
        CATEGORIES
            .iter()
            .all(|name| choices.get().iter().any(|c| c == name))
    };
    let save = move |_| {
        let Some(key) = token.get_untracked() else {
            screen.set(Screen::Login);
            return;
        };
        let items = choices.get_untracked();
        save_epoch.update(|epoch| {
            epoch.next();
        });
        let generation = save_epoch.get_untracked().current();
        saving.set(true);
        save_error.set(String::new());
        spawn_local(async move {
            let body = json!({"items": items});
            let result = api::request::<Items<String>>("PUT", "/v1/me/interests", Some(&key), Some(&body)).await;
            if !save_epoch.get_untracked().accepts(generation) || token.get_untracked().as_deref() != Some(key.as_str())
            {
                return;
            }
            match result {
                Ok(_) => screen.set(Screen::Home),
                Err(message) => save_error.set(message),
            }
            saving.set(false);
        });
    };
    let chips = move || {
        CATEGORIES
      .into_iter()
      .map(|name| {
        let selected = move || choices.get().iter().any(|c| c == name);
        view! { <button class="interest-chip" class:active=selected aria-pressed=move || selected().to_string()
        disabled=move || saving.get()
        on:click=move |_| choices.update(|items| {
            if items.iter().any(|c| c == name) { items.retain(|c| c != name); } else { items.push(name.to_owned()); }
        })>{name}</button> }
      })
      .collect_view()
    };
    view! { <section class="page interests" aria-labelledby="interests-title">
        <button class="back" on:click=move |_| screen.set(Screen::Home)>"← 둘러보기"</button>
        <h1 id="interests-title">"관심 있는 분야를 골라주세요"</h1>
        <p class="description">"고른 분야는 내 계정의 관심 분야로 저장돼요. 기사 목록의 정렬이나 필터에는 반영되지 않으며, 나중에 언제든 바꿀 수 있어요."</p>
        {move || match (token.get().is_some(), load.get()) {
            (false, _) => view! { <div class="state"><p>"관심 분야를 저장하려면 로그인해 주세요."</p>
                <button on:click=move |_| screen.set(Screen::Login)>"로그인하기"</button>
                <button class="text-button" on:click=move |_| screen.set(Screen::Home)>"계속 둘러보기"</button></div> }.into_any(),
            (true, Load::Loading) => view! { <p class="state" role="status">"관심 분야를 불러오는 중…"</p> }.into_any(),
            (true, Load::Failed) => view! { <div class="state" role="alert"><p>{load_error.get()}</p>
                <button on:click=move |_| reload.update(|n| *n += 1)>"다시 시도"</button>
                <button class="text-button" on:click=move |_| screen.set(Screen::Home)>"나중에 하고 둘러보기"</button></div> }.into_any(),
            (true, Load::Ready) => view! { <div class="interest-picker">
                <div class="heading">
                    <p role="status">{move || if count() == 0 { "선택한 분야 없음".to_string() } else { format!("{}개 선택됨", count()) }}</p>
                    <button class="text-button" disabled=move || saving.get() on:click=move |_| {
                        let clear = all_selected();
                        choices.set(if clear { Vec::new() } else { CATEGORIES.iter().map(|c| c.to_string()).collect() });
                    }>{move || if all_selected() { "전체 해제" } else { "전체 선택" }}</button>
                </div>
                <div class="chips interest-grid" role="group" aria-label="관심 분야">{chips}</div>
                {move || (count() == 0).then(|| view! { <p class="description">"관심 분야를 1개 이상 골라주세요."</p> })}
                <p role="alert">{move || save_error.get()}</p>
                <button disabled=move || count() == 0 || saving.get() aria-busy=move || saving.get().to_string() on:click=save>
                    {move || if saving.get() { "저장 중" } else { "완료" }}</button>
                <button class="text-button" on:click=move |_| screen.set(Screen::Home)>"나중에 선택하기"</button>
            </div> }.into_any(),
        }}
    </section> }
}
