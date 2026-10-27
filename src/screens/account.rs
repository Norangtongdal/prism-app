//! Account API boundary helpers for the Leptos auth views.
use crate::{
    api, session,
    types::{Auth, Items, Screen},
};
use leptos::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct SessionRevocation {
    status: String,
}

#[derive(Clone, Copy)]
pub struct AccountContext {
    pub screen: RwSignal<Screen>,
    pub token: RwSignal<Option<String>>,
    pub restore_error: RwSignal<String>,
    pub email: RwSignal<String>,
    pub password: RwSignal<String>,
    pub submitting: RwSignal<bool>,
    pub error: RwSignal<String>,
    pub session_notice: RwSignal<String>,
    pub route_error: RwSignal<String>,
    pub debug_fixture: bool,
}

pub async fn persist_session(token: &str) -> Result<bool, String> {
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

pub async fn route_after_login(key: String, screen: RwSignal<Screen>, error: RwSignal<String>) {
    match api::request::<Items<String>>("GET", "/v1/me/interests", Some(&key), None::<&()>).await {
        Ok(data) if data.items.is_empty() => screen.set(Screen::Interests),
        Ok(_) => screen.set(Screen::Home),
        Err(message) => error.set(format!(
            "로그인은 완료됐지만 관심 분야를 불러오지 못했어요. {message}"
        )),
    }
}

pub async fn submit_credentials(context: AccountContext, register: bool) {
    let email = context.email.get_untracked().trim().to_owned();
    let password = context.password.get_untracked();
    context.error.set(String::new());
    context.session_notice.set(String::new());
    context.route_error.set(String::new());

    let path = if register {
        "/v1/auth/register"
    } else {
        "/v1/auth/login"
    };
    let body = json!({"email": email, "password": password});
    match api::request::<Auth>("POST", path, None, Some(&body)).await {
        Ok(auth) => complete_auth(context, auth, register).await,
        Err(message) => context.error.set(message),
    }
    context.password.set(String::new());
    context.submitting.set(false);
}

async fn complete_auth(context: AccountContext, auth: Auth, register: bool) {
    let persisted = match persist_session(&auth.token).await {
        Ok(persisted) => persisted,
        Err(message) => {
            context.error.set(message);
            return;
        },
    };
    session::advance_generation();
    context.token.set(Some(auth.token.clone()));
    context.email.set(String::new());
    if !persisted {
        context
            .session_notice
            .set("웹 미리보기에서는 로그인 정보를 이 실행 동안만 보관합니다.".into());
    }
    context.restore_error.set(String::new());
    if register {
        context.screen.set(Screen::Terms);
    } else {
        route_after_login(auth.token, context.screen, context.route_error).await;
    }
}
