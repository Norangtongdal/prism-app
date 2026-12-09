//! Figma Content `IssuePost` rendering for Home; unavailable optional media and
//! perspective data stay hidden rather than fabricated.
use {
  super::{
    home::HomeContext,
    home_logic::{fresh_issue_reason, relative_update_time},
  },
  crate::types::{Article, Issue, Screen, visible_summary},
  leptos::prelude::*,
};

/// The article every Home issue-card navigation opens with: the issue's first
/// article is its canonical entry point (Figma IA04 cards always carry at least
/// one). An issue without articles cannot open a detail screen.
pub fn navigation_target_article(issue: &Issue) -> Option<Article> { issue.articles.first().cloned() }

/// 카드 대표 사진 매핑표: 프로덕션 팀 이슈 id → 앱에 번들된 사진 경로.
/// 순서가 아니라 id로 묶어 두어 앞뒤에 이슈가 추가돼도 다른 카드의 사진이
/// 밀리지 않는다. 표에 없는 이슈는 API가 준 `image_url`로 폴백한다.
const ISSUE_PHOTOS: &[(i64, &str)] = &[
  (10049, "public/issue-photos/tuition.jpg"),
  (10050, "public/issue-photos/hacking.jpg"),
  (10051, "public/issue-photos/ai-glasses.jpg"),
];

/// 카드에 그릴 대표 사진. 매핑표에 있는 id는 표의 경로를 쓰고(API `image_url`
/// 보다 우선), 표에 없는 이슈는 기존처럼 `image_url`을 그대로 쓴다.
pub(super) fn card_image(issue: &Issue) -> Option<String> {
  ISSUE_PHOTOS
    .iter()
    .find(|(id, _)| *id == issue.id)
    .map(|(_, path)| (*path).to_owned())
    .or_else(|| issue.image_url.clone())
}

#[component]
pub fn HomeIssueCard(
  context: HomeContext,
  issue: Issue,
  /// Whether `issue.id` is a real API issue id. Home and Saved issue cards
  /// pass true; Search renders synthetic per-article issues whose ids must
  /// never drive the per-issue detail fetch.
  #[prop(default = true)]
  carries_issue_id: bool,
  #[prop(default = false)] is_saved: bool,
  #[prop(default = false)] is_new: bool,
  /// Per-card in-flight flag: the save/unsave request this card owns. Callers
  /// that do not manage save state omit it.
  #[prop(optional)]
  pending: Option<Signal<bool>>,
  #[prop(optional)] on_unsave: Option<Callback<()>>,
  #[prop(optional)] on_save: Option<Callback<()>>,
) -> impl IntoView {
  // Every detail entry needs an article; an issue without one is explicitly
  // disabled instead of silently ignoring the tap.
  let navigable = navigation_target_article(&issue).is_some();
  let issue_for_open = issue.clone();
  let on_open = Callback::new(move |()| {
    // The carried id decides the detail fetch path: real issue cards go to
    // `/v1/issues/{id}`, synthetic article cards clear it so a stale id from
    // a previous issue can never be applied.
    context
      .selected_issue
      .set(super::briefing_data::detail_issue_id(
        carries_issue_id.then_some(issue_for_open.id),
      ));
    if let Some(article) = navigation_target_article(&issue_for_open) {
      context.selected_article.set(Some(article));
    }
    context.screen.set(Screen::Briefing);
  });
  // MVP tier 2 (4-6): the source count opens the briefing with the sources sheet.
  let on_sources = move |_| {
    context.state.sources_intent.set(true);
    on_open.run(());
  };
  let issue_for_comments = issue.clone();
  let on_comments = move |_| {
    // Comments and Opinion Map can tab back to the briefing: carry the same
    // issue identity the open action would (real id, synthetic clears).
    context
      .selected_issue
      .set(super::briefing_data::detail_issue_id(
        carries_issue_id.then_some(issue_for_comments.id),
      ));
    if let Some(article) = navigation_target_article(&issue_for_comments) {
      context.selected_article.set(Some(article));
      context.screen.set(Screen::Comments);
    }
  };
  let issue_for_map = issue.clone();
  let on_opinion_map = move |_| {
    context
      .selected_issue
      .set(super::briefing_data::detail_issue_id(
        carries_issue_id.then_some(issue_for_map.id),
      ));
    if let Some(article) = navigation_target_article(&issue_for_map) {
      context.selected_article.set(Some(article));
      context.screen.set(Screen::OpinionMap);
    }
  };
  let issue_for_reason = issue.clone();
  let matched_interest = issue
    .recommendation_interest
    .clone()
    .filter(|interest| context.state.interests.get().contains(interest));
  let show_reason = matched_interest.is_some();
  let title = issue.title.clone();
  let image = card_image(&issue);
  let category = issue.category.clone();
  let reference_time = if is_saved {
    (js_sys::Date::now() / 1000.0) as i64
  } else {
    context.state.snapshot_at.get_untracked()
  };
  let updated = relative_update_time(issue.updated_at, reference_time);
  let source_count = issue.articles.len();
  let meta = if is_saved && is_new {
    format!("새 소식 · {updated}")
  } else {
    updated
  };
  let comment_count = issue.comment_count;
  let interest = matched_interest;
  let fresh = fresh_issue_reason(issue.updated_at, context.state.snapshot_at.get_untracked());
  let summary = visible_summary(issue.summary.as_deref(), issue.ai_generated).map(str::to_owned);
  let recommendation_click = move |_| {
    context
      .state
      .reason_issue
      .set(Some(issue_for_reason.clone()));
    context
      .state
      .overlay
      .set(super::home::HomeOverlay::Recommendation);
  };

  view! {
      <li class="home-issue-list-item">
          <article class="prism-card home-issue-card">
              <div class="home-issue-meta">
                  <span class="home-issue-category">{category}</span>
                  <div class="home-issue-meta-right">
                       <span class="home-issue-time">{meta}" · "<button type="button" class="home-source-count" on:click=on_sources>{format!("출처 {source_count}")}</button></span>
                      // HIDDEN (MVP D2): 추천 이유 진입점. 추천 사유 시트는
                      // home_sheet.rs에 보존하고 카드에서는 노출하지 않는다.
                      {show_reason.then(|| view! {
                          <button type="button" class="home-reason-trigger" hidden=true aria-label="추천 이유 보기"
                              on:click=recommendation_click>
                              <img src="public/brand/icons/info.svg" alt=""/>
                          </button>
                      })}
                  </div>
              </div>
              <button type="button" class="home-issue-open" disabled=!navigable on:click=move |_| on_open.run(())>
                  // The representative photo is a full-width 3:1 banner above the title; cards without one show none.
                  {image.map(|src| view! { <img class="home-issue-thumb" src=src alt="" loading="lazy"/> })}
                  <strong class="home-issue-title">{title}</strong>
                  {summary.map(|text| view! {
                      <div class="home-issue-summary">
                          <p>{text}</p>
                      </div>
                  })}
              </button>
              {interest.clone().map(|category| view! {
                  <span class="visually-hidden" hidden=true>{format!("관심 분야 {category}와 일치하는 추천 이슈")}</span>
              })}
              <div class="home-issue-actions" aria-label="이슈 활동">
                  <button type="button" class="home-issue-action" aria-label=format!("댓글 {comment_count}개")
                      disabled=!navigable on:click=on_comments>
                      <img src="public/brand/icons/message-circle.svg" alt=""/><span>{comment_count}</span>
                  </button>
                  <button type="button" class="home-issue-action" aria-label="의견 지도"
                      disabled=!navigable on:click=on_opinion_map>
                      <img src="public/brand/icons/waypoints.svg" alt=""/><span>"의견 지도"</span>
                  </button>
                   // HIDDEN (MVP D2): 카드 저장 진입점. 저장 상태·요청 배선
                   // (is_saved/pending/on_save/on_unsave)은 사후 삭제 패스까지 보존한다.
                   {if is_saved {
                       view! { <button type="button" class="home-issue-action home-save-active" hidden=true aria-label="Saved=Yes, 저장 해제"
                           disabled=move || pending.is_some_and(|signal| signal.get())
                           on:click=move |_| if let Some(callback) = on_unsave { callback.run(()); }>
                           <img src="public/brand/icons/bookmark.svg" alt=""/>
                           <span>{move || if pending.is_some_and(|signal| signal.get()) { "해제 중…" } else { "저장됨" }}</span>
                       </button> }.into_any()
                   } else if let Some(callback) = on_save {
                       view! { <button type="button" class="home-issue-action home-save" hidden=true aria-label="저장하기"
                           disabled=move || pending.is_some_and(|signal| signal.get())
                           on:click=move |_| callback.run(())>
                           <img src="public/brand/icons/bookmark.svg" alt=""/>
                           <span>{move || if pending.is_some_and(|signal| signal.get()) { "저장 중…" } else { "저장" }}</span>
                       </button> }.into_any()
                   } else {
                       // Call sites without a save handler (Saved, Explore) keep the
                       // inert placeholder instead of an active-looking control.
                       view! { <span class="home-issue-action home-save-placeholder" hidden=true role="img" aria-label="저장 기능 결정 대기">
                           <img src="public/brand/icons/bookmark.svg" alt=""/>
                       </span> }.into_any()
                   }}
              </div>
              {(!navigable).then(|| view! { <span class="visually-hidden">"이 이슈는 열 수 있는 기사가 없어요"</span> })}
              {fresh.then(|| view! { <span class="visually-hidden">"최근 1시간 안에 새 소식이 더해졌어요"</span> })}
          </article>
      </li>
  }
}

#[cfg(test)]
mod tests {
  use {
    super::{card_image, navigation_target_article},
    crate::types::{Article, Issue},
  };

  fn article(id: i64) -> Article {
    Article {
      id,
      title: "기사".into(),
      url: "https://example.com/a".into(),
      provider: "출처".into(),
      category: "사회".into(),
      published_at: "2026-10-29".into(),
      summary: None,
      ai_generated: false,
      summary_model: None,
      image_url: None,
      video_url: None,
    }
  }

  fn issue(articles: Vec<Article>) -> Issue {
    Issue {
      updates: Vec::new(),
      image_url: None,
      change_note: None,
      id: 90,
      title: "이슈".into(),
      category: "사회".into(),
      updated_at: 0,
      summary: None,
      ai_generated: false,
      summary_model: None,
      comment_count: 0,
      recommendation_interest: None,
      articles,
      briefing: None,
    }
  }

  fn issue_with(id: i64, image_url: Option<&str>) -> Issue {
    Issue {
      id,
      image_url: image_url.map(str::to_owned),
      ..issue(Vec::new())
    }
  }

  #[test]
  fn navigation_target_uses_the_first_article() {
    let target = navigation_target_article(&issue(vec![article(901), article(902)]));
    assert_eq!(target.map(|article| article.id), Some(901));
  }

  #[test]
  fn navigation_target_is_none_without_articles() {
    assert!(navigation_target_article(&issue(Vec::new())).is_none());
  }

  #[test]
  fn card_image_prefers_the_id_mapping_over_image_url() {
    // 표에 있는 id는 image_url이 없든, 다른 URL이든 표의 번들 사진이 이긴다.
    assert_eq!(
      card_image(&issue_with(10049, None)).as_deref(),
      Some("public/issue-photos/tuition.jpg")
    );
    assert_eq!(
      card_image(&issue_with(10050, Some("https://example.com/other.jpg"))).as_deref(),
      Some("public/issue-photos/hacking.jpg")
    );
    assert_eq!(
      card_image(&issue_with(10051, Some("https://example.com/other.jpg"))).as_deref(),
      Some("public/issue-photos/ai-glasses.jpg")
    );
  }

  #[test]
  fn card_image_falls_back_to_image_url_for_unmapped_ids() {
    assert_eq!(
      card_image(&issue_with(101, Some("https://wprism.bdev.io/photo.jpg"))).as_deref(),
      Some("https://wprism.bdev.io/photo.jpg")
    );
  }

  #[test]
  fn card_image_is_none_without_mapping_or_image_url() {
    assert_eq!(card_image(&issue_with(101, None)), None);
  }
}
