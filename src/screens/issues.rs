//! Public issue-feed screen: multi-outlet summary with its source article list.

use {
    super::{
        states::{ErrorState, LoadingState},
        summaries::{ArticleSummary, IssueSummary},
    },
    crate::{
        api,
        core::RequestEpoch,
        types::{Issue, Items, Screen},
    },
    leptos::{prelude::*, task::spawn_local},
};

#[component]
fn IssueBody(
    loading: RwSignal<bool>,
    error: RwSignal<String>,
    items: RwSignal<Vec<Issue>>,
    retry: RwSignal<u32>,
) -> impl IntoView {
    move || {
        if loading.get() {
            view! { <LoadingState label="이슈를 불러오는 중…"/> }.into_any()
        } else if !error.get().is_empty() {
            view! { <ErrorState title="이슈를 불러오지 못했어요" message=error.get()
                retry_label="다시 시도" on_retry=move |()| retry.update(|n| *n = n.wrapping_add(1))/> }.into_any()
        } else if items.with(Vec::is_empty) {
            view! { <p class="state">"비교할 이슈가 아직 없습니다. 새 이슈가 등록되면 여기에 보여드릴게요."</p> }.into_any()
        } else {
            view! { <IssueCards items=items.get()/> }.into_any()
        }
    }
}

#[component]
fn IssueCards(items: Vec<Issue>) -> impl IntoView {
    view! { <ul class="issue-cards" aria-label="다매체 이슈">
        {items.into_iter().map(|issue| view! { <IssueCard issue/> }).collect_view()}
    </ul> }
}

#[component]
fn IssueCard(issue: Issue) -> impl IntoView {
    let source_count = issue.articles.len();
    let articles = issue.articles.clone();
    view! { <li class="issue-card">
        <p class="eyebrow">{issue.category.clone()} " · " {source_count} "개 매체"</p>
        <h2>{issue.title.clone()}</h2>
        <IssueSummary summary=issue.summary.clone() ai_generated=issue.ai_generated articles=articles/>
        <h3>"포함된 기사"</h3>
        <ul class="issue-members" aria-label="이슈 구성 기사">
            {issue.articles.into_iter().map(|article| view! { <li>
                <p class="issue-member-meta">{article.provider.clone()} " · " {article.published_at.clone()}</p>
                <h4>{article.title.clone()}</h4>
                <ArticleSummary article=article/>
            </li> }).collect_view()}
        </ul>
    </li> }
}

#[component]
pub fn Issues(screen: RwSignal<Screen>) -> impl IntoView {
    let items = RwSignal::new(Vec::<Issue>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(String::new());
    let retry = RwSignal::new(0_u32);
    let epoch = RwSignal::new(RequestEpoch::default());
    Effect::new(move |_| {
        retry.track();
        epoch.update(|state| {
            state.next();
        });
        let generation = epoch.get_untracked().current();
        loading.set(true);
        error.set(String::new());
        spawn_local(async move {
            let result = api::request::<Items<Issue>>("GET", "/v1/issues", None, None::<&()>).await;
            if !epoch.get_untracked().accepts(generation) {
                return;
            }
            match result {
                Ok(response) => items.set(response.items),
                Err(message) => error.set(message),
            }
            loading.set(false);
        });
    });
    view! { <section class="page issue-page" aria-labelledby="issues-title">
        <header class="issue-page-heading">
            <button class="back" on:click=move |_| screen.set(Screen::Home)>"← 홈으로"</button>
            <h1 id="issues-title">"이슈 비교"</h1>
        </header>
        <IssueBody loading=loading error=error items=items retry=retry/>
    </section> }
}
