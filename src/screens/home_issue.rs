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
pub fn navigation_target_article(issue: &Issue) -> Option<Article> {
  issue.articles.first().cloned()
}

#[component]
pub fn HomeIssueCard(
  context: HomeContext,
  issue: Issue,
  #[prop(default = false)] is_saved: bool,
  #[prop(default = false)] is_new: bool,
  #[prop(optional)] unsaving: Option<RwSignal<Option<i64>>>,
  #[prop(optional)] on_unsave: Option<Callback<()>>,
  #[prop(optional)] on_save: Option<Callback<()>>,
) -> impl IntoView {
  let issue_for_open = issue.clone();
  let on_open = move |_| {
    if let Some(article) = navigation_target_article(&issue_for_open) {
      context.selected_article.set(Some(article));
      context.screen.set(Screen::Briefing);
    }
  };
  let issue_for_comments = issue.clone();
  let on_comments = move |_| {
    if let Some(article) = navigation_target_article(&issue_for_comments) {
      context.selected_article.set(Some(article));
      context.screen.set(Screen::Comments);
    }
  };
  let issue_for_map = issue.clone();
  let on_opinion_map = move |_| {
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
  let issue_id = issue.id;
  let category = issue.category.clone();
  let reference_time = if is_saved { (js_sys::Date::now() / 1000.0) as i64 } else { context.state.snapshot_at.get_untracked() };
  let updated = relative_update_time(issue.updated_at, reference_time);
  let source_count = issue.articles.len();
  let meta = if is_saved && is_new { format!("새 소식 · {updated} · 출처 {source_count}") } else { format!("{updated} · 출처 {source_count}") };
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
                       <span class="home-issue-time">{meta}</span>
                      {show_reason.then(|| view! {
                          <button type="button" class="home-reason-trigger" aria-label="추천 이유 보기"
                              on:click=recommendation_click>
                              <img src="public/brand/icons/info.svg" alt=""/>
                          </button>
                      })}
                  </div>
              </div>
              <button type="button" class="home-issue-open" on:click=on_open>
                  <strong class="home-issue-title">{title}</strong>
                  {summary.map(|text| view! {
                      <div class="home-issue-summary">
                          <span class="home-summary-attribution">"AI 생성 요약"</span>
                          <p>{text}</p>
                      </div>
                  })}
              </button>
              {interest.clone().map(|category| view! {
                  <span class="visually-hidden">{format!("관심 분야 {category}와 일치하는 추천 이슈")}</span>
              })}
              <div class="home-issue-actions" aria-label="이슈 활동">
                  <button type="button" class="home-issue-action" aria-label=format!("댓글 {comment_count}개")
                      on:click=on_comments>
                      <img src="public/brand/icons/message-circle.svg" alt=""/><span>{comment_count}</span>
                  </button>
                  <button type="button" class="home-issue-action" aria-label="의견 지도"
                      on:click=on_opinion_map>
                      <img src="public/brand/icons/waypoints.svg" alt=""/><span>"의견 지도"</span>
                  </button>
                   {if is_saved {
                       let pending = unsaving;
                       view! { <button type="button" class="home-issue-action home-save-active" aria-label="Saved=Yes, 저장 해제"
                           disabled=move || pending.is_some_and(|signal| signal.get() == Some(issue_id))
                           on:click=move |_| if let Some(callback) = on_unsave { callback.run(()); }>
                           <img src="public/brand/icons/bookmark.svg" alt=""/>
                           <span>{move || if pending.is_some_and(|signal| signal.get() == Some(issue_id)) { "해제 중…" } else { "저장됨" }}</span>
                       </button> }.into_any()
                   } else if let Some(callback) = on_save {
                       let pending = unsaving;
                       view! { <button type="button" class="home-issue-action home-save" aria-label="저장하기"
                           disabled=move || pending.is_some_and(|signal| signal.get() == Some(issue_id))
                           on:click=move |_| callback.run(())>
                           <img src="public/brand/icons/bookmark.svg" alt=""/>
                           <span>{move || if pending.is_some_and(|signal| signal.get() == Some(issue_id)) { "저장 중…" } else { "저장" }}</span>
                       </button> }.into_any()
                   } else {
                       // Call sites without a save handler (Saved, Explore) keep the
                       // inert placeholder instead of an active-looking control.
                       view! { <span class="home-issue-action home-save-placeholder" role="img" aria-label="저장 기능 결정 대기">
                           <img src="public/brand/icons/bookmark.svg" alt=""/>
                       </span> }.into_any()
                   }}
              </div>
              {fresh.then(|| view! { <span class="visually-hidden">"최근 1시간 안에 새 소식이 더해졌어요"</span> })}
          </article>
      </li>
  }
}

#[cfg(test)]
mod tests {
  use super::navigation_target_article;
  use crate::types::{Article, Issue};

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
    }
  }

  fn issue(articles: Vec<Article>) -> Issue {
    Issue {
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

  #[test]
  fn navigation_target_uses_the_first_article() {
    let target = navigation_target_article(&issue(vec![article(901), article(902)]));
    assert_eq!(target.map(|article| article.id), Some(901));
  }

  #[test]
  fn navigation_target_is_none_without_articles() {
    assert!(navigation_target_article(&issue(Vec::new())).is_none());
  }
}
