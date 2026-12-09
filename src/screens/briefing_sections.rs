//! Briefing body for the 브리핑 tab: today's question, the numbered 30초 상황 정리
//! items, the 누구에게 어떤 영향이 있을까요? chips with their three notes, then
//! related articles (DEC-261124-briefing-redesign-4a1c).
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
  // The AI marker belongs to the generated facts only: when an older cached
  // briefing has no `facts`, the numbered items are the team-written body
  // fallback and carry no AI claim (2026-12-08 feedback).
  let has_facts = !content.facts.is_empty();
  let impacts = content.impacts.clone();
  let related = content.related.clone();
  let related_reasons = content.related_reasons.clone();
  let situation_items = content.situation_items();
  let related_error = content.related_error.clone();
  view! { <div class="briefing-body">
      {content.image.clone().map(|src| view! {
          <div class="br-photo"><img src=src alt="" loading="lazy"/></div>
      })}
      {question.map(|question| view! {
          <section class="briefing-question" aria-labelledby="briefing-question-label">
              <p id="briefing-question-label" class="briefing-question-label">"오늘의 질문"</p>
              <p class="briefing-question-text">{question}</p>
          </section>
      })}

      {(!lines.is_empty()).then(|| view! {
          <section class="briefing-situation" aria-labelledby="briefing-situation-title">
              <h2 id="briefing-situation-title">"30초 상황 정리"
                  {has_facts.then(|| view! { <span class="briefing-ai-badge">"AI"</span> })}
              </h2>
              <ol class="briefing-situation-list">
                  {situation_items.into_iter().map(|(title, body)| view! { <li>
                      {(!title.is_empty()).then(|| view! { <strong class="briefing-situation-title">{title}</strong> })}
                      <p>{body}</p>
                  </li> }).collect_view()}
              </ol>
          </section>
      })}

      {(!impacts.is_empty()).then(|| render_impacts(impacts))}
      {(!lines.is_empty()).then(|| view! {
          <div class="briefing-confirm-note">
              <img src="public/brand/demo/circle-check.svg" alt=""/>
              <div><strong>"확인된 사실과 의심을 구분해요"</strong>
                  <p>"브리핑에 적힌 확인된 내용만으로 판단하고, 확인되지 않은 의심은 따로 표시했어요."</p></div>
          </div>
      })}

      {if content.related_loading {
          view! { <p role="status">"관련 기사·영상을 찾고 있어요."</p> }.into_any()
      } else if let Some(message) = related_error {
          view! { <section class="related" aria-labelledby="briefing-related-title">
              <h2 id="briefing-related-title">"관련 기사·영상"</h2>
              <SectionError message=message retry_label="다시 시도"
                  on_retry=move |()| retry.run(())/>
          </section> }.into_any()
      } else if related.is_empty() { view! { <section class="related"><h2>"관련 기사·영상"</h2><p>"현재 보여드릴 관련 콘텐츠가 없어요."</p></section> }.into_any() }
      else { render_related(related, related_reasons) }}
  </div> }
}

/// The 영향 card. The selected chip is local state and starts on the first
/// chip, so the three notes are never empty on first view. Each chip names the
/// people an issue affects (수험생, 대학생, …), so the section asks who is
/// affected rather than about the reader alone.
fn render_impacts(impacts: Vec<BriefingImpact>) -> AnyView {
  let selected = RwSignal::new(0_usize);
  let chips = impacts
    .iter()
    .enumerate()
    .map(|(index, impact)| {
      let label = impact.situation.clone();
      let log_label = label.clone();
      view! { <button type="button" class="impact-chip"
          class:is-selected=move || selected.get() == index
          aria-pressed=move || (selected.get() == index).to_string()
          on:click=move |_| { crate::events::log(crate::types::Screen::Briefing, "chip", log_label.clone()); selected.set(index); }>{label}</button> }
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
      <h2 id="briefing-impact-title">"나와는 어떤 관련이 있을까요?"</h2>
      <p class="briefing-impact-sub">"궁금한 사람을 골라 보세요."</p>
      <div class="impact-chips" role="group" aria-label="궁금한 사람">{chips}</div>
      <div class="impact-detail">{detail}</div>
      <crate::components::coach::Coach key="brChip" text="다른 사람도 눌러서 비교해 보세요" class="coach-br-chip".to_owned()/>
  </section> }
  .into_any()
}

fn render_related(items: Vec<Article>, reasons: Vec<crate::types::RelatedReason>) -> AnyView {
  view! { <section class="related" aria-labelledby="briefing-related-title">
      <h2 id="briefing-related-title">"관련 기사·영상"</h2>
      <ul class="related-list">{items.into_iter().enumerate().map(|(index, article)| {
          // A video item (prism-api `video_url`, migration 0031) links to its video
          // page and renders with the play icon and a `영상` meta line; article items
          // keep the file-text icon and link to the article (2026-12-08 feedback).
          let href = safe_source(article.video_url.as_deref().unwrap_or(&article.url));
          let (icon, kind) = if article.video_url.is_some() {
              ("public/brand/icons/play.svg", "영상")
          } else {
              ("public/brand/icons/file-text.svg", "기사")
          };
          let meta = format!("{} · {}", kind, article.provider);
          let reason = reasons.iter().find(|item| item.id == article.id).map(|item| item.reason.clone());
          let thumbnail = article.image_url.clone();
          let primary = index == 0;
          view! { <li class=if primary { "related-card is-primary" } else { "related-card" }>{href.map(|url| view! {
              <a href=url target="_blank" rel="noopener noreferrer">
                  {thumbnail.map(|src| view! { <img class="related-thumb" src=src alt=""/> })}
                  <img class="related-icon" src=icon alt=""/>
                  <span class="related-body"><strong class="related-kind">{kind}</strong><strong>{article.title.clone()}</strong>
                      <span class="related-meta">{meta}</span>
                      {reason.map(|reason| view! { <span class="related-reason">{reason}</span> })}
                  </span>
                  <img class="related-open" src="public/brand/demo/external-link.svg" alt=""/>
              </a>
          })}</li> }
      }).collect_view()}</ul>
  </section> }
  .into_any()
}
