//! Structured Briefing body, unconfirmed content, perspective cards, and
//! related articles.
//!
//! Presentational core for the Briefing body: the summary/body/unconfirmed
//! sections, the IA09 perspective cards, and the IA10 related list. All markup
//! follows the Figma fidelity pass (styles.css tokens) while the data model and
//! API wiring live in `briefing_data`/`briefing`. The component is pure view
//! composition — it takes callbacks for expand, source open, and retry so the
//! screen keeps ownership of state.
use {
  super::states::SectionError,
  crate::{
    screens::{
      briefing_data::{BriefingContent, Perspective},
      summaries::safe_source,
    },
    types::Article,
  },
  leptos::prelude::*,
};

/// MVP(D2) / Figma 8010:305 메모: 브리핑에서 "아직 확인되지 않은 내용", "관점 비교",
/// "관련 기사·영상"은 빼기로 했다(관점은 의견 지도에서 보여 준다). 마크업과 데이터
/// 배선은 사후 삭제 패스까지 보존하고 렌더만 끈다.
const SHOW_SECONDARY_SECTIONS: bool = false;

#[component]
pub fn BriefingSections(
  content: BriefingContent,
  expanded: RwSignal<bool>,
  toggle: Callback<()>,
  open_source: Callback<i64>,
  retry: Callback<()>,
) -> impl IntoView {
  let summary = content.summary.clone();
  let body = content.body.clone();
  let unconfirmed = content.unconfirmed.clone();
  let perspectives = content.perspectives.clone();
  let related = content.related.clone();
  let related_error = content.related_error.clone();
  view! { <>
      // 핵심 요약
      {summary.map(|summary| view! {
          <section class="summary-box" aria-label="핵심 요약">
              <h2>"핵심 요약"</h2>
              <p>{summary}</p>
          </section>
      })}

      // 뉴스 본문
      {(!body.is_empty()).then(|| {
          let body = body.clone();
          view! {
              // Figma 8010:214: 본문은 별도 제목 없이 요약 카드 아래에 이어진다.
              <section class="briefing-body" aria-label="뉴스 본문">
                  {body.into_iter().map(|paragraph| view! { <p>{paragraph}</p> }).collect_view()}
              </section>
          }
      })}

      {SHOW_SECONDARY_SECTIONS.then(|| view! { <>
      // 아직 확인되지 않은 내용
      {(!unconfirmed.is_empty()).then(|| {
          let items = unconfirmed.clone();
          view! {
              <section class="unconfirmed" aria-label="아직 확인되지 않은 내용">
                  <img class="unconfirmed-icon" src="public/brand/icons/info.svg" alt=""/>
                  <div class="unconfirmed-text">
                      <h2>"아직 확인되지 않은 내용"</h2>
                      {items.into_iter().map(|item| view! { <p>{item}</p> }).collect_view()}
                  </div>
              </section>
          }
      })}

      // IA09 perspectives
      {(!perspectives.is_empty()).then(|| {
          let perspectives = perspectives.clone();
          let perspective_count = perspectives.len();
          view! {
              <section class="perspectives" aria-label="관점 비교">
                  <button class="perspectives-toggle" aria-expanded=move || expanded.get().to_string() on:click=move |_| toggle.run(())>
                      <span class="perspectives-copy">
                          <span class="perspectives-title">"관점 비교"</span>
                          <span class="perspectives-sub">{format!("{}개 관점의 주장과 근거를 비교해요", perspective_count)}</span>
                      </span>
                      <img class="perspectives-chevron" src=move || if expanded.get() { "public/brand/icons/chevron-up.svg" } else { "public/brand/icons/chevron-down.svg" } alt=""/>
                  </button>
                  {move || if expanded.get() {
                      let perspectives = perspectives.clone();
                      render_perspectives(perspectives, open_source)
                  } else { view! { <span></span> }.into_any() }}
              </section>
          }
      })}

      // IA10 related
      {if let Some(message) = related_error {
          view! { <section class="related" aria-label="관련 기사·영상">
              <h2>"관련 기사·영상"</h2>
              <SectionError message=message retry_label="다시 시도"
                  on_retry=move |()| retry.run(())/>
          </section> }.into_any()
      } else if related.is_empty() { view! { <span></span> }.into_any() }
      else { render_related(related) }}
      </> })}
  </> }
}

fn render_perspectives(perspectives: Vec<Perspective>, open_source: Callback<i64>) -> AnyView {
  view! { <div class="perspective-list">
      {perspectives.into_iter().map(|perspective| view! {
          <article class="perspective-card">
              <h3>{perspective.name.clone()}</h3>
              <p class="perspective-keyword">{perspective.keyword.clone()}</p>
              <div class="perspective-field">
                  <span class="perspective-label">"주장"</span>
                  <p>{perspective.claim.clone()}</p>
              </div>
              <div class="perspective-field">
                  <span class="perspective-label">"근거"</span>
                  <p>{perspective.evidence.clone()}</p>
              </div>
              {perspective.alternative.clone().map(|alternative| view! {
                  <div class="perspective-field">
                      <span class="perspective-label">"대안"</span>
                      <p>{alternative}</p>
                  </div>
              })}
              {perspective.source.clone().map(|source| { let id = source.id; view! {
                  <button class="source-link" on:click=move |_| open_source.run(id)>
                      <img src="public/brand/icons/file-text.svg" alt=""/>
                      "근거 출처 보기"
                  </button>
              }})}
          </article>
      }).collect_view()}
  </div> }
  .into_any()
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
  </section> }
  .into_any()
}
