//! Section 06 saved issues: account-scoped list, confirmed removal with undo, and detail navigation.
use super::states::{ConfirmDialog, DialogTone, EmptyState, ErrorState, InlineAlert, SkeletonList};
use crate::{
    api,
    records::{ActivityTabs, Load},
    types::{Article, Items, Screen},
};
use leptos::{prelude::*, task::spawn_local};

const SAVED_SKELETON_ROWS: usize = 3;

fn current_request(run: u64, generation: u64, active: Option<&str>, sent: &str) -> bool {
    run == generation && active == Some(sent)
}

/// M12 removal request awaiting explicit confirmation; nothing is deleted until `confirm`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct RemovalPrompt(Option<Article>);

impl RemovalPrompt {
    fn ask(&mut self, article: Article) {
        self.0 = Some(article);
    }

    fn cancel(&mut self) {
        self.0 = None;
    }

    /// Returns the article to delete, keeping the prompt open until the request settles.
    fn target(&self) -> Option<Article> {
        self.0.clone()
    }

    fn is_open(&self) -> bool {
        self.0.is_some()
    }
}

#[component]
pub fn Saved(
    screen: RwSignal<Screen>,
    token: RwSignal<Option<String>>,
    selected: RwSignal<Option<Article>>,
) -> impl IntoView {
    let state = RwSignal::new(Load::<Vec<Article>>::Loading);
    let generation = RwSignal::new(0_u64);
    let retry = RwSignal::new(0_u32);
    let busy = RwSignal::new(None::<i64>);
    let notice = RwSignal::new(String::new());
    let action_error = RwSignal::new(String::new());
    let undo = RwSignal::new(None::<Article>);
    let removal = RwSignal::new(RemovalPrompt::default());

    Effect::new(move |_| {
        let _ = retry.get();
        let key = token.get();
        generation.update(|g| *g += 1);
        let run = generation.get_untracked();
        // Never keep another account's list on screen across token changes.
        state.set(Load::Loading);
        busy.set(None);
        action_error.set(String::new());
        undo.set(None);
        notice.set(String::new());
        removal.update(RemovalPrompt::cancel);
        let Some(key) = key else {
            return;
        };
        spawn_local(async move {
            let result =
                api::request::<Items<Article>>("GET", "/v1/me/saved", Some(&key), None::<&()>)
                    .await;
            if current_request(
                run,
                generation.get_untracked(),
                token.get_untracked().as_deref(),
                &key,
            ) {
                state.set(
                    result
                        .map(|d| d.items)
                        .map_or_else(Load::Failed, Load::Ready),
                );
            }
        });
    });

    // POST saves, DELETE removes; the server answers with the authoritative list.
    let mutate = move |article: Article, remove: bool| {
        let Some(key) = token.get_untracked() else {
            screen.set(Screen::Login);
            return;
        };
        let run = generation.get_untracked();
        let method = if remove { "DELETE" } else { "POST" };
        let uri = format!("/v1/me/saved/{}", article.id);
        busy.set(Some(article.id));
        action_error.set(String::new());
        spawn_local(async move {
            let result =
                api::request::<Items<Article>>(method, &uri, Some(&key), None::<&()>).await;
            if !current_request(
                run,
                generation.get_untracked(),
                token.get_untracked().as_deref(),
                &key,
            ) {
                return;
            }
            busy.set(None);
            if remove {
                removal.update(RemovalPrompt::cancel);
            }
            match result {
                Ok(data) => {
                    state.set(Load::Ready(data.items));
                    if remove {
                        notice.set("저장을 해제했어요.".into());
                        undo.set(Some(article));
                    } else {
                        notice.set("다시 저장했어요.".into());
                        undo.set(None);
                    }
                }
                Err(message) => action_error.set(message),
            }
        });
    };

    let open = move |article: Article| {
        selected.set(Some(article));
        screen.set(Screen::Briefing);
    };

    let card = move |article: Article| {
        let id = article.id;
        let meta = format!(
            "{} · {} · {}",
            article.category, article.provider, article.published_at
        );
        let title = article.title.clone();
        let (for_open, for_remove) = (article.clone(), article);
        view! { <li class="saved-item">
            <button class="article-card" on:click=move |_| open(for_open.clone())>
                <small>{meta}</small><strong>{title}</strong>
            </button>
            <button class="text-button saved-remove" aria-label="저장 해제"
                disabled=move || busy.get() == Some(id)
                on:click=move |_| removal.update(|prompt| prompt.ask(for_remove.clone()))>
                {move || if busy.get() == Some(id) { "해제 중…" } else { "저장 해제" }}
            </button>
        </li> }
    };

    let list_view = move || {
        match state.get() {
    Load::Loading => view! { <div role="status" aria-busy="true" aria-label="저장한 이슈를 불러오는 중">
        <SkeletonList rows=SAVED_SKELETON_ROWS/></div> }
    .into_any(),
    Load::Failed(message) => view! {
        <ErrorState title="저장한 이슈를 불러오지 못했어요" message=message retry_label="다시 시도"
            on_retry=move |()| retry.update(|n| *n = n.wrapping_add(1))/>
    }
    .into_any(),
    Load::Ready(items) if items.is_empty() => view! {
        <EmptyState title="저장한 이슈가 없어요"
            message="관심 있는 이슈를 저장하면 여기서 다시 볼 수 있어요."
            action_label="이슈 둘러보기" on_action=move |()| screen.set(Screen::Home)/>
    }
    .into_any(),
    Load::Ready(items) => view! { <ul class="saved-list">{items.into_iter().map(card).collect_view()}</ul> }.into_any(),
  }
    };

    let toast = move || {
        (!notice.get().is_empty()).then(|| view! { <div class="toast" role="status">
            <span>{notice.get()}</span>
            {move || undo.get().map(|article| view! {
                <button class="text-button" on:click=move |_| mutate(article.clone(), false)>"되돌리기"</button>
            })}
            <button class="text-button" aria-label="알림 닫기" on:click=move |_| { notice.set(String::new()); undo.set(None); }>"닫기"</button>
        </div> })
    };

    view! { <section class="page activity">
        <h1>"내 활동"</h1>
        <ActivityTabs screen=screen current=Screen::Saved/>
        {move || if token.get().is_none() {
            view! { <EmptyState title="로그인하고 내 활동을 모아보세요"
                message="저장한 이슈와 댓글, 생각 기록을 한곳에서 볼 수 있어요."
                action_label="로그인하기" on_action=move |()| screen.set(Screen::Login)/> }
            .into_any()
        } else {
            view! {
                {move || (!action_error.get().is_empty()).then(|| view! { <InlineAlert message=action_error.get()/> })}
                {list_view}{toast}
            }
            .into_any()
        }}
        <ConfirmDialog open=Signal::derive(move || removal.with(RemovalPrompt::is_open))
            id="saved-remove" tone=DialogTone::Danger
            title="저장을 해제할까요?"
            message="목록에서 사라지지만 바로 되돌릴 수 있어요."
            confirm_label="저장 해제" cancel_label="취소"
            pending=Signal::derive(move || busy.get().is_some())
            on_confirm=move |()| {
                if let Some(article) = removal.with_untracked(RemovalPrompt::target) {
                    mutate(article, true);
                }
            }
            on_cancel=move |()| removal.update(RemovalPrompt::cancel)/>
    </section> }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn article(id: i64) -> Article {
        Article {
            id,
            title: format!("기사 {id}"),
            url: format!("https://news.example.com/{id}"),
            provider: "언론사".into(),
            category: "사회".into(),
            published_at: "2026-10-19".into(),
            summary: None,
            ai_generated: false,
            summary_model: None,
        }
    }

    #[test]
    fn saved_responses_require_current_generation_and_session_token() {
        assert!(current_request(4, 4, Some("account-a"), "account-a"));
        assert!(!current_request(3, 4, Some("account-b"), "account-a"));
        assert!(!current_request(4, 4, Some("account-b"), "account-a"));
    }

    #[test]
    fn removal_requires_confirmation_and_cancel_keeps_item() {
        let mut prompt = RemovalPrompt::default();
        assert!(!prompt.is_open());
        assert_eq!(prompt.target(), None);

        prompt.ask(article(7));
        assert!(prompt.is_open());
        prompt.cancel();
        assert!(!prompt.is_open());
        assert_eq!(
            prompt.target(),
            None,
            "cancel must not yield a delete target"
        );
    }

    #[test]
    fn confirm_targets_the_latest_requested_item() {
        let mut prompt = RemovalPrompt::default();
        prompt.ask(article(1));
        prompt.ask(article(2));
        assert_eq!(prompt.target().map(|a| a.id), Some(2));
        assert!(
            prompt.is_open(),
            "prompt stays open while the delete is pending"
        );
    }
}
