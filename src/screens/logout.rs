//! Account exit boundary: revoke the server session before dropping local
//! state.
use {
    crate::{
        api, core, session,
        types::{Article, Screen},
    },
    leptos::{prelude::*, task::spawn_local},
    serde::Deserialize,
};

#[derive(Deserialize)]
struct LogoutReply {
    status: String,
}

fn confirmed(reply: &LogoutReply) -> bool { reply.status == "ok" }

fn current_response(epoch: core::RequestEpoch, generation: u64, active: Option<&str>, sent: &str) -> bool {
    epoch.accepts(generation) && active == Some(sent)
}

/// App-owned state that must not survive a local account exit.
pub struct LogoutContext {
    pub selected: RwSignal<Option<Article>>,
    pub articles: RwSignal<Vec<Article>>,
    pub recent:   RwSignal<Vec<String>>,
    pub query:    RwSignal<String>,
    pub category: RwSignal<String>,
}

#[component]
pub fn Logout(screen: RwSignal<Screen>, token: RwSignal<Option<String>>, context: LogoutContext) -> impl IntoView {
    let pending = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let cleanup_error = RwSignal::new(String::new());
    let epoch = RwSignal::new(core::RequestEpoch::default());
    Effect::new(move |_| {
        let _active = token.get();
        epoch.update(|value| {
            value.next();
        });
        pending.set(false);
        error.set(String::new());
    });
    let clear = move || {
        let key_to_delete = token.get_untracked();
        session::advance_generation();
        token.set(None);
        context.selected.set(None);
        context.articles.set(Vec::new());
        context.recent.set(Vec::new());
        context.query.set(String::new());
        context.category.set(String::new());
        screen.set(Screen::Login);
        error.set(String::new());
        cleanup_error.set(String::new());
        spawn_local(async move {
            if let Err(message) = session::delete(key_to_delete.as_deref()).await {
                cleanup_error.set(format!(
                    "세션은 종료했지만 기기 키체인에서 지우지 못했습니다. {message}"
                ));
            }
        });
    };
    let submit = move |_| {
        if pending.get_untracked() {
            return;
        }
        let Some(key) = token.get_untracked() else {
            return;
        };
        pending.set(true);
        error.set(String::new());
        epoch.update(|value| {
            value.next();
        });
        let generation = epoch.get_untracked().current();
        spawn_local(async move {
            let response = api::request::<LogoutReply>("POST", "/v1/auth/logout", Some(&key), None::<&()>).await;
            if !current_response(
                epoch.get_untracked(),
                generation,
                token.get_untracked().as_deref(),
                &key,
            ) {
                return;
            }
            pending.set(false);
            match response {
                Ok(reply) if confirmed(&reply) => clear(),
                Ok(_) => error.set("서버의 로그아웃 확인 응답이 올바르지 않습니다.".into()),
                Err(message) => error.set(message),
            }
        });
    };
    view! {
        <Show when=move || token.get().is_some()>
            <div class="session-controls">
                <button type="button" class="session-logout" disabled=move || pending.get()
                    on:click=submit>{move || if pending.get() { "로그아웃 중…" } else { "로그아웃" }}</button>
                <Show when=move || !error.get().is_empty()>
                    <p role="alert" class="session-error">{move || error.get()}</p>
                    <button type="button" class="session-local-exit" on:click=move |_| clear()>
                        "이 기기에서만 로그아웃 (서버 세션은 만료 전까지 유효할 수 있음)"
                    </button>
                </Show>
            </div>
        </Show>
        <Show when=move || !cleanup_error.get().is_empty()>
            <p role="alert" class="session-error">{move || cleanup_error.get()}</p>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_confirmed_server_reply_completes_logout() {
        assert!(confirmed(&LogoutReply {
            status: "ok".into(),
        }));
        assert!(!confirmed(&LogoutReply {
            status: "pending".into(),
        }));
    }

    #[test]
    fn replaced_session_rejects_old_request_even_after_another_logout_starts() {
        let mut epoch = core::RequestEpoch::default();
        let first = epoch.next();
        assert!(current_response(
            epoch,
            first,
            Some("account-a"),
            "account-a"
        ));
        assert!(!current_response(
            epoch,
            first,
            Some("account-b"),
            "account-a"
        ));
        let second = epoch.next();
        assert!(!current_response(
            epoch,
            first,
            Some("account-b"),
            "account-a"
        ));
        assert!(current_response(
            epoch,
            second,
            Some("account-b"),
            "account-b"
        ));
    }
}
