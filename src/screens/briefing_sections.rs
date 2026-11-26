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
pub(super) fn BudgetGlossary(issue_id: i64) -> impl IntoView {
  (issue_id == 8314).then(|| view! { <details class="budget-glossary"><summary>"이 이슈의 예산 용어 4개 풀어보기"</summary>
      <p>"두 보도의 제목과 공개 요약을 대조해 쉽게 풀어 쓴 설명이에요. 법령의 공식 정의는 아니에요."</p>
      <dl>{[
        ("초과세수", "정부가 예상보다 더 걷은 세금", "더 걷힌 세금을 나랏빚을 갚는 데 쓸지, 일부를 미래 산업과 지역 지원에도 쓸지가 쟁점이었어요."),
        ("일반회계", "정부가 세금 등을 모아 여러 분야의 기본 사업에 쓰는 회계", "심사 당시에는 AI·대학 지원 사업 예산을 미래대응기금에 넣을지, 일반회계에 넣을지 정해지지 않았어요."),
        ("자체 변경 한도", "정부가 기금 운용계획을 스스로 바꿀 수 있는 범위", "국민의힘은 정부가 계획을 어디까지 바꿀 수 있는지 따지며 국회의 예산 심사 권한이 줄어들 수 있다고 우려했어요."),
        ("재정건전성", "정부가 필요한 지출을 하고 빚도 감당하면서 나라 살림을 안정적으로 꾸려 갈 수 있는 정도", "국민의힘은 해마다 얼마나 더 걷힐지 모르는 세금을 기금 재원으로 삼으면 나라 살림에 부담이 될 수 있다고 봤어요."),
      ].into_iter().map(|(term, meaning, context)| view! { <dt>{term}</dt><dd>{meaning}<br/>{context}</dd> }).collect_view()}</dl>
      <a href="https://v.daum.net/v/20261126175737820" target="_blank" rel="noopener noreferrer">"연합뉴스 보도"</a>" · "
      <a href="https://v.daum.net/v/20261126225707427" target="_blank" rel="noopener noreferrer">"뉴스1 보도"</a>
  </details> })
}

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

      {if impacts.is_empty() {
          applies_to.map(|text| view! { <p class="impact-applies">{text}</p> }).into_any()
      } else { render_impacts(impacts, applies_to) }}
      {content.issue_id.filter(|_| !content.briefing_missing).map(|issue_id| view! { <BudgetGlossary issue_id=issue_id/> })}

      {if content.related_loading {
          view! { <p role="status">"추가 추천 기사를 찾고 있어요."</p> }.into_any()
      } else if let Some(message) = related_error {
          view! { <section class="related" aria-labelledby="briefing-related-title">
              <h2 id="briefing-related-title">"추가 추천 기사"</h2>
              <SectionError message=message retry_label="다시 시도"
                  on_retry=move |()| retry.run(())/>
          </section> }.into_any()
      } else if related.is_empty() { view! { <section class="related" aria-labelledby="briefing-related-title">
          <h2 id="briefing-related-title">"추가 추천 기사"</h2>
          <p>"현재 보여드릴 관련 콘텐츠가 없어요."</p>
      </section> }.into_any() }
      else { render_related(related, &content) }}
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
      <p class="briefing-impact-sub">"브리핑에 나온 대상 중 궁금한 대상을 골라 보세요. 내 정보를 선택하는 것은 아니에요."</p>
      <div class="impact-chips" role="group" aria-label="궁금한 사람">{chips}</div>
      <div class="impact-detail">{detail}</div>
      {applies_to.map(|text| view! { <div class="impact-applies">
          <h3 class="impact-applies-title"><img src="public/brand/icons/check.svg" alt=""/>"나도 해당될까?"</h3>
          <p>{text}</p>
      </div> })}
  </section> }
  .into_any()
}

fn render_related(items: Vec<Article>, content: &BriefingContent) -> AnyView {
  let title_words: std::collections::HashSet<_> = std::iter::once(content.title.as_str())
    .chain(content.sources.iter().map(|source| source.title.as_str()))
    .flat_map(|title| title.split(|c: char| !c.is_alphanumeric()))
    .filter(|word| word.chars().count() >= 2).collect();
  view! { <section class="related" aria-labelledby="briefing-related-title">
      <h2 id="briefing-related-title">"추가 추천 기사"</h2>
      <p>"요약 출처와 별도로, 비슷한 주제를 더 읽고 싶을 때 보는 기사예요."</p>
      <ul class="related-list">{items.into_iter().map(|article| {
          let href = safe_source(&article.url);
          let meta = format!("기사 · {}", article.provider);
          let mut common = Vec::new();
          for word in article.title.split(|c: char| !c.is_alphanumeric()) {
              if title_words.contains(word) && !common.contains(&word) { common.push(word); }
              if common.len() == 2 { break; }
          }
          let why = (!common.is_empty()).then(|| format!("제목에 함께 나온 말: {}", common.join(" · ")));
          view! { <li class="related-card">{href.map(|url| view! {
              <a href=url target="_blank" rel="noopener noreferrer">
                  <img class="related-icon" src="public/brand/icons/file-text.svg" alt=""/>
                  <span class="related-body"><strong>{article.title.clone()}</strong><span class="related-meta">{meta}</span>{why.map(|text| view! { <span class="related-meta">{text}</span> })}</span>
                  <img class="related-open" src="public/brand/icons/external-link.svg" alt=""/>
              </a>
          })}</li> }
      }).collect_view()}</ul>
  </section> }
  .into_any()
}
