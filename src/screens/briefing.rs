//! Section 04 (Figma 18:1707): issue briefing, perspectives and related
//! sources. API summary text stays plain text; private article bodies are never
//! rendered (DEC-005).
use {
    super::{
        home_sheet::{lock_body, restore_sheet},
        states::{ConfirmDialog, DialogTone, SectionError, SkeletonList},
        summaries::safe_source,
    },
    crate::{
        api, core,
        types::{Article, Items, Screen},
    },
    leptos::{ev::KeyboardEvent, html, prelude::*, task::spawn_local},
};

const SOURCE_SKELETON_ROWS: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
struct BriefingContent {
    title: String,
    category: String,
    provider: String,
    updated_at: String,
    source_count: usize,
    hero_image: Option<String>,
    hero_credit: Option<String>,
    summary: Option<String>,
    body: Vec<String>,
    unconfirmed: Vec<String>,
    perspectives: Vec<Perspective>,
    related: Vec<Article>,
    perspectives_expanded: bool,
    sources_sheet_open: bool,
    unavailable: bool,
    loading: bool,
    related_error: Option<String>,
    updated_at_epoch: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Perspective {
    name: String,
    claim: String,
    evidence: String,
    alternative: Option<String>,
    source: Option<Article>,
}

impl Default for BriefingContent {
    fn default() -> Self {
        Self {
            title: String::new(),
            category: String::new(),
            provider: String::new(),
            updated_at: String::new(),
            source_count: 1,
            hero_image: None,
            hero_credit: None,
            summary: None,
            body: Vec::new(),
            unconfirmed: Vec::new(),
            perspectives: Vec::new(),
            related: Vec::new(),
            perspectives_expanded: false,
            sources_sheet_open: false,
            unavailable: false,
            loading: false,
            related_error: None,
            updated_at_epoch: 0,
        }
    }
}

fn debug_content() -> Option<BriefingContent> {
    #[cfg(debug_assertions)]
    {
        let fixture = crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::briefing_fixture)?;
        Some(match fixture {
            crate::debug::BriefingFixture::Collapsed => BriefingContent {
                title: "주말 도심 차량 통행 제한 검토".into(),
                category: "사회 · 환경".into(),
                provider: "출처 1".into(),
                updated_at: "2026-10-27T10:00:00Z".into(),
                source_count: 4,
                hero_image: Some("public/brand/character-wave.png".into()),
                hero_credit: Some("출처 1".into()),
                summary: Some("지자체가 대기질 개선을 위해 주말 통행 제한을 검토 중이다.".into()),
                body: vec!["지자체는 주말 도심 차량 통행 제한을 검토하고 있다.".into(), "적용 구간과 예외 차량은 아직 정해지지 않았다.".into()],
                unconfirmed: vec!["예외 차량 범위는 아직 확정되지 않았다.".into()],
                perspectives: vec![
                    Perspective { name: "환경 단체".into(), claim: "통행 제한이 대기질 개선에 효과적이다.".into(), evidence: "주말 차량 감소가 미세먼지 농도를 낮춘다.".into(), alternative: Some("대중교통 확충 병행".into()), source: None },
                    Perspective { name: "상인 단체".into(), claim: "상권 매출이 감소할 수 있다.".into(), evidence: "주말 방문객이 차량 의존적이다.".into(), alternative: None, source: None },
                ],
                related: vec![],
                perspectives_expanded: false,
                sources_sheet_open: false,
                unavailable: false,
                loading: false,
                related_error: None,
                updated_at_epoch: js_sys::Date::parse("2026-10-28T01:20:00Z") as i64 / 1000,
            },
            crate::debug::BriefingFixture::Expanded => {
                let mut c = debug_content_for(crate::debug::BriefingFixture::Collapsed);
                c.perspectives_expanded = true;
                c
            },
            crate::debug::BriefingFixture::Loading => BriefingContent { loading: true, title: "주말 도심 차량 통행 제한 검토".into(), category: "사회 · 환경".into(), provider: "출처 1".into(), updated_at: "2026-10-28T01:20:00Z".into(), updated_at_epoch: js_sys::Date::parse("2026-10-28T01:20:00Z") as i64 / 1000, source_count: 4, ..Default::default() },
            crate::debug::BriefingFixture::RelatedError => {
                let mut c = debug_content_for(crate::debug::BriefingFixture::Collapsed);
                c.related_error = Some("관련 자료를 불러오지 못했어요".into());
                c
            },
            crate::debug::BriefingFixture::Unavailable => BriefingContent { unavailable: true, ..Default::default() },
            crate::debug::BriefingFixture::SourcesSheet => {
                let mut c = debug_content_for(crate::debug::BriefingFixture::Collapsed);
                c.sources_sheet_open = true;
                c
            },
        })
    }
    #[cfg(not(debug_assertions))]
    { None }
}

#[cfg(debug_assertions)]
fn debug_content_for(f: crate::debug::BriefingFixture) -> BriefingContent {
    // Re-enter debug_content by matching; simpler: rebuild collapsed.
    let _ = f;
    BriefingContent {
        title: "주말 도심 차량 통행 제한 검토".into(),
        category: "사회 · 환경".into(),
        provider: "출처 1".into(),
        updated_at: "2026-10-27T10:00:00Z".into(),
        source_count: 4,
        hero_image: Some("public/brand/character-wave.png".into()),
        hero_credit: Some("출처 1".into()),
        summary: Some("지자체가 대기질 개선을 위해 주말 통행 제한을 검토 중이다.".into()),
        body: vec!["지자체는 주말 도심 차량 통행 제한을 검토하고 있다.".into(), "적용 구간과 예외 차량은 아직 정해지지 않았다.".into()],
        unconfirmed: vec!["예외 차량 범위는 아직 확정되지 않았다.".into()],
        perspectives: vec![
            Perspective { name: "환경 단체".into(), claim: "통행 제한이 대기질 개선에 효과적이다.".into(), evidence: "주말 차량 감소가 미세먼지 농도를 낮춘다.".into(), alternative: Some("대중교통 확충 병행".into()), source: None },
            Perspective { name: "상인 단체".into(), claim: "상권 매출이 감소할 수 있다.".into(), evidence: "주말 방문객이 차량 의존적이다.".into(), alternative: None, source: None },
        ],
        related: vec![],
        perspectives_expanded: false,
        sources_sheet_open: false,
        unavailable: false,
        loading: false,
        related_error: None,
        updated_at_epoch: js_sys::Date::parse("2026-10-28T01:20:00Z") as i64 / 1000,
    }
}

fn from_article(article: &Article) -> BriefingContent {
    BriefingContent {
        title: article.title.clone(),
        category: article.category.clone(),
        provider: article.provider.clone(),
        updated_at: article.published_at.clone(),
        source_count: 1,
        hero_image: None,
        hero_credit: None,
        summary: article.summary.clone(),
        body: article.summary.clone().map(|s| vec![s]).unwrap_or_default(),
        unconfirmed: Vec::new(),
        perspectives: Vec::new(),
        related: Vec::new(),
        perspectives_expanded: false,
        sources_sheet_open: false,
        unavailable: false,
        loading: false,
        related_error: None,
        updated_at_epoch: 0,
    }
}

#[component]
pub fn Briefing(
    screen: RwSignal<Screen>,
    token: RwSignal<Option<String>>,
    selected: RwSignal<Option<Article>>,
) -> impl IntoView {
    #[cfg(debug_assertions)]
    if crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::comments_fixture).is_some() {
        return view! { <super::comments::Comments screen=screen/> }.into_any();
    }
    let login_prompt = RwSignal::new(false);
    let save = RwSignal::new(false);
    let sources_sheet = RwSignal::new(false);
    let perspectives_expanded = RwSignal::new(false);
    let retry = RwSignal::new(0_u32);

    // Seed content from debug fixture or selected article.
    let initial_content = debug_content().unwrap_or_else(|| {
        selected.get_untracked().as_ref().map(from_article).unwrap_or_default()
    });
    let content = RwSignal::new(initial_content.clone());
    if initial_content.perspectives_expanded {
        perspectives_expanded.set(true);
    }
    if initial_content.sources_sheet_open {
        sources_sheet.set(true);
    }

    // Live data: fetch perspectives for the selected article when not a debug fixture.
    #[cfg(debug_assertions)]
    let is_debug = crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::briefing_fixture).is_some();
    #[cfg(not(debug_assertions))]
    let is_debug = false;

    if !is_debug {
        if let Some(article) = selected.get_untracked() {
            let header_content = content;
            spawn_local(async move {
                if let Ok(issues) = api::fetch_issues(None).await {
                    if let Some(issue) = issues.items.into_iter().find(|issue| issue.articles.iter().any(|item| item.id == article.id)) {
                        header_content.update(|value| {
                            value.category = issue.category;
                            value.title = issue.title;
                            value.source_count = issue.articles.len();
                            value.updated_at_epoch = issue.updated_at;
                        });
                    }
                }
            });
        }
        // fetch perspectives
        let sel = selected.get_untracked().clone();
        if let Some(article) = sel {
            spawn_local(async move {
                let path = format!("/v1/articles/{}/perspectives", article.id);
                let result = api::request::<Items<Article>>("GET", &path, None, None::<&()>).await;
                if let Ok(items) = result {
                    content.update(|c| {
                        c.related = items.items.clone();
                        if c.perspectives.is_empty() {
                            c.perspectives = items.items.iter().map(|a| Perspective {
                                name: a.provider.clone(),
                                claim: a.title.clone(),
                                evidence: a.summary.clone().unwrap_or_default(),
                                alternative: None,
                                source: Some(a.clone()),
                            }).collect();
                        }
                    });
                }
            });
        }
    }

    let gate = move |target: Screen| match core::require_account(token.get_untracked().is_some(), target) {
        Screen::Login if target != Screen::Login => login_prompt.set(true),
        next => screen.set(next),
    };

    let toggle_perspectives = move |_| {
        perspectives_expanded.update(|v| *v = !*v);
    };

    view! { <section class="page briefing">
        // Top bar
        <header class="briefing-bar">
            <button class="back" aria-label="목록으로" on:click=move |_| screen.set(Screen::Home)>"← 목록"</button>
            <button class="save-toggle" aria-pressed=move || save.get().to_string()
                on:click=move |_| {
                    if token.get_untracked().is_none() { login_prompt.set(true); } else { save.update(|v| *v = !*v); }
                }>
                {move || if save.get() { "저장 취소" } else { "저장하기" }}
            </button>
        </header>

        // Tabs
        <crate::screens::issue_tabs::IssueTabs active=Screen::Briefing on_navigate=Callback::new(gate)/>

        <Show when=move || content.get().unavailable>
            <div class="briefing-unavailable" role="status">
                <button class="back" on:click=move |_| screen.set(Screen::Home)>"← 목록"</button>
                <h1>"이 이슈를 볼 수 없어요"</h1>
                <p>"삭제되었거나 더 이상 제공되지 않는 이슈예요"</p>
                <button class="primary" on:click=move |_| screen.set(Screen::Home)>"목록으로 돌아가기"</button>
            </div>
        </Show>

        <Show when=move || content.get().loading && !content.get().unavailable>
            <div class="briefing-loading">
                <header class="briefing-bar"><button class="back">"← 목록"</button><span class="save-toggle">"저장하기"</span></header>
                <SkeletonList rows=SOURCE_SKELETON_ROWS/>
            </div>
        </Show>

        <Show when=move || !content.get().unavailable && !content.get().loading>
            {move || {
                let c = content.get();
                view! { <>
                    // Issue header
                    <crate::components::issue_header::IssueHeaderView
                        header=crate::types::IssueHeader { category:c.category.clone(), title:c.title.clone(), source_count:c.source_count as u32, updated_at:c.updated_at_epoch }
                        on_sources=Callback::new(move |()| sources_sheet.set(true))/>

                    // Hero photo
                    {c.hero_image.clone().map(|src| {
                        let credit = c.hero_credit.clone();
                        view! {
                            <figure class="briefing-hero">
                                <img src=src alt="" style="width:353px;height:200px;border-radius:16px;object-fit:cover;"/>
                                {credit.map(|cr| view! { <figcaption>{cr}</figcaption> })}
                            </figure>
                        }
                    })}

                    // 핵심 요약
                    {c.summary.clone().map(|s| view! {
                        <section class="summary-box" aria-label="핵심 요약">
                            <h2>"핵심 요약"</h2>
                            <p>{s}</p>
                        </section>
                    })}

                    // 뉴스 본문
                    {(!c.body.is_empty()).then(|| {
                        let body = c.body.clone();
                        view! {
                            <section class="briefing-body" aria-label="뉴스 본문">
                                <h2>"뉴스 본문"</h2>
                                {body.into_iter().map(|p| view! { <p>{p}</p> }).collect_view()}
                            </section>
                        }
                    })}

                    // 아직 확인되지 않은 내용
                    {(!c.unconfirmed.is_empty()).then(|| {
                        let items = c.unconfirmed.clone();
                        view! {
                            <section class="unconfirmed" aria-label="아직 확인되지 않은 내용">
                                <img class="unconfirmed-icon" src="public/brand/icons/info.svg" alt=""/>
                                <div class="unconfirmed-text">
                                    <h2>"아직 확인되지 않은 내용"</h2>
                                    {items.into_iter().map(|u| view! { <p>{u}</p> }).collect_view()}
                                </div>
                            </section>
                        }
                    })}

                    // IA09 perspectives
                    {let perspectives = c.perspectives.clone();
                    (!perspectives.is_empty()).then(|| {
                        let perspectives = perspectives.clone();
                        let perspective_count = perspectives.len();
                        view! {
                            <section class="perspectives" aria-label="관점 비교">
                                <button class="perspectives-toggle" aria-expanded=move || perspectives_expanded.get().to_string() on:click=toggle_perspectives>
                                    <span class="perspectives-copy">
                                        <span class="perspectives-title">"관점 비교"</span>
                                        <span class="perspectives-sub">{format!("{}개 관점의 주장과 근거를 비교해요", perspective_count)}</span>
                                    </span>
                                    <img class="perspectives-chevron" src=move || if perspectives_expanded.get() { "public/brand/icons/chevron-up.svg" } else { "public/brand/icons/chevron-down.svg" } alt=""/>
                                </button>
                                {move || if perspectives_expanded.get() {
                                    let perspectives = perspectives.clone();
                                    view! { <div class="perspective-list">
                                        {perspectives.into_iter().map(|pe| view! {
                                            <article class="perspective-card">
                                                <h3>{pe.name.clone()}</h3>
                                                <div class="perspective-field">
                                                    <span class="perspective-label">"주장"</span>
                                                    <p>{pe.claim.clone()}</p>
                                                </div>
                                                <div class="perspective-field">
                                                    <span class="perspective-label">"근거"</span>
                                                    <p>{pe.evidence.clone()}</p>
                                                </div>
                                                {pe.alternative.clone().map(|a| view! {
                                                    <div class="perspective-field">
                                                        <span class="perspective-label">"대안"</span>
                                                        <p>{a}</p>
                                                    </div>
                                                })}
                                                {pe.source.clone().map(|_s| view! {
                                                    <button class="source-link" on:click=move |_| sources_sheet.set(true)>
                                                        <img src="public/brand/icons/file-text.svg" alt=""/>
                                                        "근거 출처 보기"
                                                    </button>
                                                })}
                                            </article>
                                        }).collect_view()}
                                    </div> }.into_any()
                                } else { view! { <span></span> }.into_any() }}
                            </section>
                        }
                    })}

                    // IA10 related
                    {if c.related.is_empty() && c.related_error.is_none() {
                        view! { <span></span> }.into_any()
                    } else if let Some(msg) = c.related_error.clone() {
                        view! { <section class="related">
                            <h2>"관련 기사·영상"</h2>
                            <SectionError message=msg retry_label="다시 시도"
                                on_retry=move |()| retry.update(|n| *n = n.wrapping_add(1))/>
                        </section> }.into_any()
                    } else {
                        let related = c.related.clone();
                        view! { <section class="related" aria-label="관련 기사·영상">
                            <h2>"관련 기사·영상"</h2>
                            <ul class="related-list">
                                {related.into_iter().map(|a| {
                                    let href = safe_source(&a.url);
                                    view! { <li class="related-card">
                                        {href.clone().map(|u| view! { <a href=u target="_blank" rel="noopener noreferrer">
                                            <span class="related-type">{a.provider.clone()}</span>
                                            <strong>{a.title.clone()}</strong>
                                        </a> })}
                                    </li> }
                                }).collect_view()}
                            </ul>
                        </section> }.into_any()
                    }}

                    // Bottom CTA
                    <button class="primary cta" on:click=move |_| gate(Screen::Thoughts)>"내 생각 정리하기"</button>
                </> }
            }}
        </Show>

        // Sources sheet — the home_sheet dialog contract (home_sheet.rs:154-188):
        // focus moves to the close button with the body scroll locked, and on
        // close the opener is refocused and the prior overflow restored.
        {move || if sources_sheet.get() {
            let c = content.get();
            let close_ref = NodeRef::<html::Button>::new();
            let opener = RwSignal::new(None::<web_sys::Element>);
            let prior_overflow = RwSignal::new(None::<String>);
            let was_open = RwSignal::new(false);
            Effect::new(move |_| match (sources_sheet.get(), was_open.get_untracked()) {
                (true, false) => {
                    was_open.set(true);
                    opener.set(document().active_element());
                    lock_body(&prior_overflow);
                    if let Some(button) = close_ref.get() {
                        let _ = button.focus();
                    }
                },
                (false, true) => restore_sheet(opener, prior_overflow, was_open),
                _ => {},
            });
            on_cleanup(move || restore_sheet(opener, prior_overflow, was_open));
            let keydown = move |event: KeyboardEvent| {
                if event.key() == "Escape" {
                    event.prevent_default();
                    sources_sheet.set(false);
                }
            };
            view! { <div class="briefing-sheet-overlay" role="presentation" on:click=move |_| sources_sheet.set(false)>
                <div class="briefing-sheet" role="dialog" aria-modal="true" aria-label="출처 · 업데이트"
                    tabindex="-1" on:click=move |event| event.stop_propagation() on:keydown=keydown>
                    <h2>"출처 · 업데이트"</h2>
                    <div class="sources-sheet-body">
                        <p>{format!("출처 {}개", c.source_count)}</p>
                        <p>{format!("최종 업데이트 {}", c.updated_at)}</p>
                    </div>
                    <button node_ref=close_ref on:click=move |_| sources_sheet.set(false)>"닫기"</button>
                </div>
            </div> }.into_any()
        } else { view! { <span></span> }.into_any() }}

        <ConfirmDialog open=login_prompt id="briefing-login" tone=DialogTone::Confirm
            title="로그인이 필요해요"
            message="저장, 댓글, 생각 기록은 로그인 후 이용할 수 있어요."
            confirm_label="로그인하기" cancel_label="취소"
            on_confirm=move |()| { login_prompt.set(false); screen.set(Screen::Login); }
            on_cancel=move |()| login_prompt.set(false)/>
    </section> }.into_any() }

#[cfg(test)]
mod tests {
    use super::safe_source;

    #[test]
    fn only_clean_https_links_pass() {
        assert!(safe_source("https://news.example.com/a?b=1").is_some());
        assert!(safe_source("http://news.example.com").is_none());
        assert!(safe_source("javascript:alert(1)").is_none());
    }
}
