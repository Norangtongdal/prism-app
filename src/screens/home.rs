//! Figma section 02 (node 13:186, IA04): Home feed for signed-in and guest
//! readers.
//!
//! Additive AI summaries are rendered as plain text with explicit attribution.
use {
    super::{
        states::{EmptyState, ErrorState, LoadingState, SkeletonList},
        summaries::ArticleSummary,
    },
    crate::{
        pagination::Pagination,
        types::{Article, CATEGORIES, Screen},
    },
    leptos::prelude::*,
};

const FEED_SKELETON_ROWS: usize = 3;

/// Single recovery action offered by the empty feed (A-S03).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EmptyAction {
    ShowAllCategories,
    Reload,
}

/// A filtered empty feed offers clearing the filter; an unfiltered one offers a
/// reload.
fn empty_action(filtered: bool) -> (&'static str, EmptyAction) {
    if filtered {
        ("전체 분야 보기", EmptyAction::ShowAllCategories)
    } else {
        ("새로고침", EmptyAction::Reload)
    }
}

/// Returns the calendar date portion of an ISO-like timestamp, or the raw value
/// when shorter.
fn date_label(published_at: &str) -> String { published_at.get(..10).unwrap_or(published_at).to_string() }

#[component]
pub fn Home(
    screen: RwSignal<Screen>,
    token: RwSignal<Option<String>>,
    articles: RwSignal<Vec<Article>>,
    selected: RwSignal<Option<Article>>,
    category: RwSignal<String>,
    query: RwSignal<String>,
    sort: RwSignal<String>,
    loading: RwSignal<bool>,
    error: RwSignal<String>,
    refresh: RwSignal<u32>,
    pagination: RwSignal<Pagination>,
) -> impl IntoView {
    // NOTE: `query` is owned by Search (section 03); Home only routes there.
    let _ = query;
    let signed_in = move || token.get().is_some();
    view! {
        <section class="page home" aria-labelledby="home-greeting">
            <div class="home-topbar">
                <button type="button" class="text-button issue-shortcut" on:click=move |_| screen.set(Screen::Issues)>
                    "이슈 비교"
                </button>
                <button class="icon-button" aria-label="검색" on:click=move |_| screen.set(Screen::Search)>
                    <img src="public/brand/icons/search.svg" alt=""/>
                </button>
                <button class="icon-button" aria-label="알림 (준비 중)"
                    on:click=move |_| screen.set(if signed_in() { Screen::Notifications } else { Screen::Login })>
                    <img src="public/brand/icons/bell.svg" alt=""/>
                </button>
            </div>
            <Greeting screen=screen signed_in=Signal::derive(signed_in)/>
            <div class="home-filters" role="group" aria-label="피드 필터">
                <label class="visually-hidden" for="home-category">"분야"</label>
                <select id="home-category" class="filter-trigger primary" prop:value=move || category.get()
                    on:change=move |ev| category.set(event_target_value(&ev))>
                    <option value="">"전체 분야"</option>
                    {CATEGORIES.into_iter().map(|name| view! { <option value=name>{name}</option> }).collect_view()}
                </select>
                <label class="visually-hidden" for="home-sort">"정렬"</label>
                <select id="home-sort" class="filter-trigger secondary" prop:value=move || sort.get()
                    on:change=move |ev| sort.set(event_target_value(&ev))>
                    <option value="newest">"최신순"</option>
                    <option value="recommended">"추천순 (최근 등록 기준)"</option>
                </select>
            </div>
            <FeedBody screen=screen articles=articles selected=selected category=category
                loading=loading error=error refresh=refresh pagination=pagination/>
        </section>
    }
}

/// Greeting banner: member vs guest copy from frames 13:187 and 13:422.
#[component]
fn Greeting(screen: RwSignal<Screen>, signed_in: Signal<bool>) -> impl IntoView {
    move || {
        if signed_in.get() {
            view! {
                <div class="home-greeting">
                    <img src="public/brand/character-wave.png" class="home-character" alt=""/>
                    <div>
                        // NOTE: nickname is not provided by the API, so the generic greeting is used.
                        <h1 id="home-greeting">"반가워요!"</h1>
                        <p class="description">"오늘도 새로운 관점을 만나볼까요?"</p>
                    </div>
                </div>
                <div class="home-banner">
                    // NOTE: attendance streak/reward policy is undecided (Figma memo); routes to mock Rewards.
                    <p>"출석 보상은 연구용 예시 화면이며 실제 보상은 지급되지 않아요"</p>
                    <button class="pill-button" on:click=move |_| screen.set(Screen::Rewards)>"예시 화면 보기"</button>
                </div>
            }
            .into_any()
        } else {
            view! {
                <div class="home-greeting">
                    <img src="public/brand/character-wave.png" class="home-character" alt=""/>
                    <div>
                        <h1 id="home-greeting">"반가워요!"</h1>
                        <p class="description">"로그인하면 저장한 이슈와 생각 기록을 내 계정에 모아 둘 수 있어요"</p>
                    </div>
                </div>
                <div class="home-banner">
                    <p>"출석 보상은 연구용 예시 화면이며 실제 보상은 지급되지 않아요"</p>
                    <button class="pill-button" on:click=move |_| screen.set(Screen::Login)>"로그인"</button>
                </div>
            }
            .into_any()
        }
    }
}

/// Loading / error+retry / empty / list branches for the live article feed.
#[component]
fn FeedBody(
    screen: RwSignal<Screen>,
    articles: RwSignal<Vec<Article>>,
    selected: RwSignal<Option<Article>>,
    category: RwSignal<String>,
    loading: RwSignal<bool>,
    error: RwSignal<String>,
    refresh: RwSignal<u32>,
    pagination: RwSignal<Pagination>,
) -> impl IntoView {
    let reload = Callback::new(move |()| refresh.update(|n| *n = n.wrapping_add(1)));
    move || {
        let current_items = articles.get();
        if loading.get() && current_items.is_empty() {
            // A-S01: skeleton rows keep the list layout; LoadingState announces
            // the fetch.
            return view! {
                <LoadingState label="이슈를 불러오는 중…"/>
                <SkeletonList rows=FEED_SKELETON_ROWS/>
            }
            .into_any();
        }
        let message = error.get();
        if !message.is_empty() {
            return view! {
                <ErrorState title="이슈를 불러오지 못했어요" message=message
                    retry_label="다시 시도" on_retry=reload/>
            }
            .into_any();
        }
        let items = current_items;
        if items.is_empty() {
            let (label, action) = empty_action(!category.get().is_empty());
            let on_action = Callback::new(move |()| match action {
                EmptyAction::ShowAllCategories => category.set(String::new()),
                EmptyAction::Reload => reload.run(()),
            });
            return view! {
                <EmptyState title="아직 표시할 이슈가 없어요"
                    message="새 이슈가 등록되면 여기에 보여드릴게요."
                    action_label=label.to_string() on_action=on_action/>
            }
            .into_any();
        }
        let load_more = move |_| {
            pagination.update(|state| {
                state.next_page();
            });
        };
        view! {
            <ul class="article-list issue-list" aria-label="이슈 목록">
                {items.into_iter().map(|article| {
                    let label = format!("{} · {}", article.category, article.provider);
                    let date = date_label(&article.published_at);
                    let title = article.title.clone();
                    let selected_article = article.clone();
                    view! {
                        <li>
                            <button class="article-card issue-post" on:click=move |_| {
                                selected.set(Some(selected_article.clone()));
                                screen.set(Screen::Briefing);
                            }>
                                <small class="issue-category">{label}</small>
                                <strong>{title}</strong>
                                <span>{date} " · 브리핑과 출처 보기 →"</span>
                            </button>
                            <ArticleSummary article=article.clone()/>
                        </li>
                    }
                }).collect_view()}
            </ul>
            {move || if pagination.with(Pagination::can_load_more) {
                view! { <button type="button" class="load-more" disabled=move || loading.get()
                    on:click=load_more>{if loading.get() { "불러오는 중…" } else { "더 불러오기" }}</button> }.into_any()
            } else { view! { <p class="end-of-feed" role="status">"마지막 기사입니다."</p> }.into_any() }}
            {move || (loading.get()).then(|| view! { <p role="status" class="page-loading">"다음 기사를 불러오는 중…"</p> })}
        }
        .into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::{EmptyAction, date_label, empty_action};

    #[test]
    fn empty_feed_action_depends_on_filter() {
        assert_eq!(empty_action(true).1, EmptyAction::ShowAllCategories);
        assert_eq!(empty_action(false).1, EmptyAction::Reload);
    }

    #[test]
    fn date_label_trims_iso_and_keeps_short_input() {
        assert_eq!(date_label("2026-10-19T09:00:00Z"), "2026-10-19");
        assert_eq!(date_label("today"), "today");
        assert_eq!(date_label(""), "");
    }
}
