//! Briefing body for the 브리핑 tab: today's question, the 30초 상황 정리 lines,
//! the 누구에게 어떤 영향이 있을까요? chips with their three notes and the
//! 나도 해당될까? text, then related articles (DEC-261124-briefing-redesign-4a1c).
//!
//! Presentational only: the screen owns loading and the retry callback. Each
//! block hides itself when its data is absent so older cached briefings still
//! render the sections they have.
use {
  super::{briefing_data::BriefingContent, states::SectionError},
  crate::{
    screens::summaries::safe_source,
    types::{Article, BriefingImpact},
  },
  leptos::prelude::*,
};

#[component]
pub fn BriefingSections(content: BriefingContent, retry: Callback<()>) -> impl IntoView {
  let question = content.question.clone().filter(|text| !text.trim().is_empty());
  let lines = content.situation_lines();
  let impacts = content.impacts.clone();
  let applies_to = content.applies_to.clone().filter(|text| !text.trim().is_empty());
  let related = content.related.clone();
  let related_error = content.related_error.clone();
  view! { <>
      {question.map(|question| view! {
          <section class="briefing-question" aria-labelledby="briefing-question-label">
              <p id="briefing-question-label" class="briefing-question-label">"오늘의 질문"</p>
              <p class="briefing-question-text">{question}</p>
          </section>
      })}

      {(!lines.is_empty()).then(|| view! {
          <section class="briefing-situation" aria-labelledby="briefing-situation-title">
              <h2 id="briefing-situation-title">"30초 상황 정리"</h2>
              {lines.into_iter().map(|line| view! { <p>{line}</p> }).collect_view()}
          </section>
      })}

      {(!impacts.is_empty()).then(|| render_impacts(impacts, applies_to))}

      {if content.related_loading {
          view! { <p role="status">"관련 기사·영상을 찾고 있어요."</p> }.into_any()
      } else if let Some(message) = related_error {
          view! { <section class="related" aria-labelledby="briefing-related-title">
              <h2 id="briefing-related-title">"관련 기사·영상"</h2>
              <SectionError message=message retry_label="다시 시도"
                  on_retry=move |()| retry.run(())/>
          </section> }.into_any()
      } else if related.is_empty() { view! { <section class="related"><h2>"관련 기사·영상"</h2><p>"현재 보여드릴 관련 콘텐츠가 없어요."</p></section> }.into_any() }
      else { render_related(related) }}
  </> }
}

/// The 영향 card. The selected chip is local state and starts on the first
/// chip, so the three notes are never empty on first view. Each chip names the
/// people an issue affects (수험생, 대학생, …), so the section asks who is
/// affected rather than about the reader alone.
fn render_impacts(impacts: Vec<BriefingImpact>, applies_to: Option<String>) -> AnyView {
  let selected = RwSignal::new(0_usize);
  let chips = impacts
    .iter()
    .enumerate()
    .map(|(index, impact)| {
      let label = impact.situation.clone();
      view! { <button type="button" class="impact-chip"
          class:is-selected=move || selected.get() == index
          aria-pressed=move || (selected.get() == index).to_string()
          on:click=move |_| selected.set(index)>{label}</button> }
    })
    .collect_view();
  let detail = move || {
    impacts
      .get(selected.get())
      .cloned()
      .map(|impact| view! { <>
          <div class="impact-box impact-change">
              <h3>"달라질 수 있는 점"</h3>
              <p>{impact.change}</p>
          </div>
          <div class="impact-box impact-worry">
              <h3>"걱정될 수 있는 점"</h3>
              <p>{impact.worry}</p>
          </div>
          <div class="impact-box impact-unknown">
              <h3>"아직 모르는 점"</h3>
              <p>{impact.unknown}</p>
          </div>
      </> })
  };
  view! { <section class="briefing-impact" aria-labelledby="briefing-impact-title">
      <h2 id="briefing-impact-title">"누구에게 어떤 영향이 있을까요?"</h2>
      <p class="briefing-impact-sub">"궁금한 사람을 골라 보세요."</p>
      <div class="impact-chips" role="group" aria-label="궁금한 사람">{chips}</div>
      <div class="impact-detail">{detail}</div>
      {applies_to.map(|text| view! { <div class="impact-applies">
          <h3 class="impact-applies-title"><img src="public/brand/icons/check.svg" alt=""/>"나도 해당될까?"</h3>
          <p>{text}</p>
      </div> })}
  </section> }
  .into_any()
}

fn render_related(items: Vec<Article>) -> AnyView {
  view! { <section class="related" aria-labelledby="briefing-related-title">
      <h2 id="briefing-related-title">"관련 기사·영상"</h2>
      <ul class="related-list">{items.into_iter().map(|article| {
          let href = safe_source(&article.url);
          let meta = format!("기사 · {}", article.provider);
          view! { <li class="related-card">{href.map(|url| view! {
              <a href=url target="_blank" rel="noopener noreferrer">
                  <img class="related-icon" src="public/brand/icons/file-text.svg" alt=""/>
                  <span class="related-body"><strong>{article.title.clone()}</strong><span class="related-meta">{meta}</span></span>
                  <img class="related-open" src="public/brand/icons/external-link.svg" alt=""/>
              </a>
          })}</li> }
      }).collect_view()}</ul>
  </section> }
  .into_any()
}
