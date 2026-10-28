//! Structured Briefing body, unconfirmed content, perspective cards, and related articles.
use crate::{screens::{briefing_data::{BriefingContent, Perspective}, summaries::safe_source}, types::Article};
use leptos::prelude::*;
use super::states::SectionError;

#[component]
pub fn BriefingSections(
    content: BriefingContent,
    expanded: RwSignal<bool>,
    toggle: Callback<()>,
    open_source: Callback<i64>,
    retry: Callback<()>,
) -> impl IntoView {
    let body = content.body.clone();
    let unconfirmed = content.unconfirmed.clone();
    let perspectives = content.perspectives.clone();
    let related = content.related.clone();
    let related_error = content.related_error.clone();
    view! { <>
        {content.summary.clone().map(|summary| view! { <section class="summary-box" aria-label="핵심 요약">
            <h2>"핵심 요약"</h2><p>{summary}</p>
        </section> })}
        {(!body.is_empty()).then(|| view! { <section class="briefing-body" aria-label="뉴스 본문">
            <h2>"뉴스 본문"</h2>{body.into_iter().map(|paragraph| view! { <p>{paragraph}</p> }).collect_view()}
        </section> })}
        {(!unconfirmed.is_empty()).then(|| view! { <section class="unconfirmed" aria-label="아직 확인되지 않은 내용">
            <h2>"아직 확인되지 않은 내용"</h2><ul>{unconfirmed.into_iter().map(|item| view! { <li>{item}</li> }).collect_view()}</ul>
        </section> })}
        {(!perspectives.is_empty()).then(|| view! { <section class="perspectives" aria-label="관점 비교">
            <button class="perspectives-toggle" on:click=move |_| toggle.run(())>
                {move || if expanded.get() { "관점 비교 접기" } else { "관점 비교 펼치기" }}
            </button>
            {move || if expanded.get() { render_perspectives(perspectives.clone(), open_source) } else { view! { <span></span> }.into_any() }}
        </section> })}
        {if let Some(message) = related_error {
            view! { <section class="related"><h2>"관련 기사·영상"</h2>
                <SectionError message=message retry_label="다시 시도" on_retry=move |()| retry.run(())/>
            </section> }.into_any()
        } else if related.is_empty() { view! { <span></span> }.into_any() }
        else { render_related(related) }}
    </> }
}

fn render_perspectives(perspectives: Vec<Perspective>, open_source: Callback<i64>) -> AnyView {
    view! { <div class="perspective-list">
        {perspectives.into_iter().map(|perspective| view! {
            <article class="perspective-card">
                <h3>{perspective.name}</h3><p class="perspective-keyword">{perspective.keyword}</p>
                <p><strong>"주장"</strong> " " {perspective.claim}</p><p><strong>"근거"</strong> " " {perspective.evidence}</p>
                {perspective.alternative.map(|alternative| view! { <p><strong>"대안"</strong> " " {alternative}</p> })}
                {perspective.source.map(|source| { let id=source.id; view! {
                    <button class="source-link" on:click=move |_| open_source.run(id)>"근거 출처 보기"</button>
                }})}
            </article>
        }).collect_view()}
    </div> }.into_any()
}

fn render_related(items: Vec<Article>) -> AnyView {
    view! { <section class="related" aria-label="관련 기사·영상"><h2>"관련 기사·영상"</h2>
        <ul class="related-list">{items.into_iter().map(|article| {
            let href = safe_source(&article.url);
            view! { <li class="related-card">{href.map(|url| view! {
                <a href=url target="_blank" rel="noopener noreferrer">
                    <span class="related-type">{article.provider.clone()}</span><strong>{article.title.clone()}</strong>
                </a>
            })}</li> }
        }).collect_view()}</ul>
    </section> }.into_any()
}
