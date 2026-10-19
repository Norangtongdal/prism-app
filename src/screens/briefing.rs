//! Section 04 (Figma 18:1707): metadata-only briefing, related sources and save state.
//! Shows provider metadata and outbound links only; never synthesizes summaries,
//! facts, scores or opposing arguments.
use super::states::{ConfirmDialog, DialogTone, InlineAlert, SectionError, SkeletonList};
use crate::{
    api, core,
    types::{Article, Items, Screen},
};

const SOURCE_SKELETON_ROWS: usize = 2;
use leptos::{prelude::*, task::spawn_local};

/// Lifecycle of the related-source request.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Sources {
    Loading,
    Ready(Vec<Article>),
    Failed(String),
}

/// Server-confirmed save state; `Unknown` until the account list is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveState {
    Unknown,
    Saved,
    NotSaved,
}

/// Allows only absolute https links without whitespace/control characters or quotes.
fn safe_link(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let clean = !url
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '<' | '>' | '\\'));
    (clean && !host.is_empty() && !host.contains('@')).then(|| url.to_string())
}

fn contains(items: &[Article], id: i64) -> SaveState {
    if items.iter().any(|item| item.id == id) {
        SaveState::Saved
    } else {
        SaveState::NotSaved
    }
}

#[component]
pub fn Briefing(
    screen: RwSignal<Screen>,
    token: RwSignal<Option<String>>,
    selected: RwSignal<Option<Article>>,
) -> impl IntoView {
    let sources = RwSignal::new(Sources::Loading);
    let retry = RwSignal::new(0_u32);
    let source_epoch = RwSignal::new(core::RequestEpoch::default());
    let save = RwSignal::new(SaveState::Unknown);
    let save_busy = RwSignal::new(false);
    let save_error = RwSignal::new(String::new());
    let save_epoch = RwSignal::new(core::RequestEpoch::default());
    // M11: guests confirm before leaving the briefing for login; cancel keeps them here.
    let login_prompt = RwSignal::new(false);

    // Related sources: re-run on article change or retry; stale responses are dropped.
    Effect::new(move |_| {
        let _attempt = retry.get();
        let Some(article) = selected.get() else {
            return;
        };
        source_epoch.update(|epoch| {
            epoch.next();
        });
        let generation = source_epoch.get_untracked().current();
        sources.set(Sources::Loading);
        spawn_local(async move {
            let path = format!("/v1/articles/{}/perspectives", article.id);
            let result = api::request::<Items<Article>>("GET", &path, None, None::<&()>).await;
            if !source_epoch.get_untracked().accepts(generation) {
                return;
            }
            sources.set(match result {
                Ok(items) => Sources::Ready(items.items),
                Err(message) => Sources::Failed(message),
            });
        });
    });

    // Initial save state comes from the server list; guests stay `NotSaved` (gated on click).
    Effect::new(move |_| {
        let key = token.get();
        let Some(id) = selected.get().map(|article| article.id) else {
            return;
        };
        save_epoch.update(|epoch| {
            epoch.next();
        });
        let generation = save_epoch.get_untracked().current();
        save_error.set(String::new());
        save_busy.set(false);
        let Some(key) = key else {
            save.set(SaveState::NotSaved);
            return;
        };
        save.set(SaveState::Unknown);
        spawn_local(async move {
            let result =
                api::request::<Items<Article>>("GET", "/v1/me/saved", Some(&key), None::<&()>)
                    .await;
            if !save_epoch.get_untracked().accepts(generation) {
                return;
            }
            match result {
                Ok(items) => save.set(contains(&items.items, id)),
                Err(message) => save_error.set(message),
            }
        });
    });

    let toggle_save = move |_| {
        let Some(key) = token.get_untracked() else {
            login_prompt.set(true);
            return;
        };
        let Some(id) = selected.get_untracked().map(|article| article.id) else {
            return;
        };
        if save_busy.get_untracked() || save.get_untracked() == SaveState::Unknown {
            return;
        }
        let method = if save.get_untracked() == SaveState::Saved {
            "DELETE"
        } else {
            "POST"
        };
        save_epoch.update(|epoch| {
            epoch.next();
        });
        let generation = save_epoch.get_untracked().current();
        save_busy.set(true);
        save_error.set(String::new());
        spawn_local(async move {
            let path = format!("/v1/me/saved/{id}");
            let result =
                api::request::<Items<Article>>(method, &path, Some(&key), None::<&()>).await;
            if !save_epoch.get_untracked().accepts(generation) {
                return;
            }
            save_busy.set(false);
            match result {
                Ok(items) => save.set(contains(&items.items, id)),
                Err(message) => save_error.set(message),
            }
        });
    };

    let gate = move |target: Screen| match core::require_account(
        token.get_untracked().is_some(),
        target,
    ) {
        Screen::Login if target != Screen::Login => login_prompt.set(true),
        next => screen.set(next),
    };

    view! { <section class="page briefing">
        <header class="briefing-bar">
            <button class="back" aria-label="목록으로" on:click=move |_| screen.set(Screen::Home)>"← 목록"</button>
            <button class="save-toggle" aria-pressed=move || (save.get() == SaveState::Saved).to_string()
                disabled=move || save_busy.get() || (token.get().is_some() && save.get() == SaveState::Unknown)
                on:click=toggle_save>
                {move || match (save_busy.get(), save.get()) {
                    (true, _) => "처리 중…",
                    (_, SaveState::Saved) => "저장 취소",
                    (_, SaveState::Unknown) => "저장 상태 확인 중",
                    (_, SaveState::NotSaved) => "저장하기",
                }}
            </button>
        </header>
        <nav class="briefing-tabs" aria-label="브리핑 메뉴">
            <button class="tab active" aria-current="page">"브리핑"</button>
            <button class="tab" on:click=move |_| gate(Screen::Comments)>"댓글"</button>
            <button class="tab" on:click=move |_| gate(Screen::Thoughts)>"생각 기록"</button>
        </nav>
        {move || (!save_error.get().is_empty())
            .then(|| view! { <InlineAlert message=save_error.get()/> })}
        {move || match selected.get() {
            None => view! { <div class="state empty">
                <p>"선택된 기사가 없습니다."</p>
                <button on:click=move |_| screen.set(Screen::Home)>"목록으로 돌아가기"</button>
            </div> }.into_any(),
            Some(article) => view! { <ArticleMeta article /> }.into_any(),
        }}
        <h2 class="section-title">"관련 기사"</h2>
        <p class="description">"같은 분야의 다른 매체 기사 링크입니다. 서로 다른 주장이나 사실 관계를 자동으로 판정하지 않습니다."</p>
        {move || match sources.get() {
            Sources::Loading => view! { <div role="status" aria-busy="true" aria-label="관련 기사를 불러오는 중"><SkeletonList rows=SOURCE_SKELETON_ROWS/></div> }.into_any(),
            Sources::Failed(message) => view! {
                <SectionError message=message retry_label="다시 시도"
                    on_retry=move |()| retry.update(|n| *n = n.wrapping_add(1))/>
            }.into_any(),
            Sources::Ready(items) if items.is_empty() => view! { <p class="state empty">"관련 기사가 아직 없습니다."</p> }.into_any(),
            Sources::Ready(items) => view! { <ul class="source-list">
                {items.into_iter().map(|item| view! { <li><SourceCard item /></li> }).collect_view()}
            </ul> }.into_any(),
        }}
        <button class="primary cta" on:click=move |_| gate(Screen::Thoughts)>"내 생각 정리하기"</button>
        <ConfirmDialog open=login_prompt id="briefing-login" tone=DialogTone::Confirm
            title="로그인이 필요해요"
            message="저장, 댓글, 생각 기록은 로그인 후 이용할 수 있어요."
            confirm_label="로그인하기" cancel_label="취소"
            on_confirm=move |()| { login_prompt.set(false); screen.set(Screen::Login); }
            on_cancel=move |()| login_prompt.set(false)/>
    </section> }
}

#[component]
fn ArticleMeta(article: Article) -> impl IntoView {
    let link = safe_link(&article.url);
    view! { <article class="briefing-head">
        <p class="eyebrow">{article.category} " · " {article.provider}</p>
        <h1>{article.title}</h1>
        <p class="meta">"발행 " {article.published_at}</p>
        <p class="notice">"제목과 출처 정보만 제공합니다. 기사 본문과 요약은 원문에서 확인해 주세요."</p>
        {match link {
            Some(href) => view! { <a class="primary-link" href=href target="_blank" rel="noopener noreferrer">"원문 기사 열기 ↗"</a> }.into_any(),
            None => view! { <p class="state error">"안전한(HTTPS) 원문 링크가 없어 열 수 없습니다."</p> }.into_any(),
        }}
    </article> }
}

#[component]
fn SourceCard(item: Article) -> impl IntoView {
    let body = view! {
        <small class="source-meta">{item.provider} " · " {item.published_at}</small>
        <strong>{item.title}</strong>
    };
    match safe_link(&item.url) {
        Some(href) => view! { <a class="source-card" href=href target="_blank" rel="noopener noreferrer">{body}<span>"원문 보기 ↗"</span></a> }.into_any(),
        None => view! { <div class="source-card disabled">{body}<span>"링크를 열 수 없습니다"</span></div> }.into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::safe_link;

    #[test]
    fn only_clean_https_links_pass() {
        assert!(safe_link("https://news.example.com/a?b=1").is_some());
        assert!(safe_link("http://news.example.com").is_none());
        assert!(safe_link("javascript:alert(1)").is_none());
        assert!(safe_link("https://user@evil.example").is_none());
        assert!(safe_link("https://a.example/\"onmouseover").is_none());
        assert!(safe_link("https:///path").is_none());
    }
}
