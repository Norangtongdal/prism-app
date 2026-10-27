//! Figma Content `IssuePost` rendering for Home; unavailable optional media and
//! perspective data stay hidden rather than fabricated.
use {
  super::{
    home::HomeContext,
    home_logic::{fresh_issue_reason, relative_update_time},
  },
  crate::types::{Issue, Screen, visible_summary},
  leptos::prelude::*,
};

#[component]
pub fn HomeIssueCard(context: HomeContext, issue: Issue) -> impl IntoView {
  let issue_for_open = issue.clone();
  let on_open = move |_| {
    if let Some(article) = issue_for_open.articles.first().cloned() {
      context.selected_article.set(Some(article));
      context.screen.set(Screen::Briefing);
    }
  };
  let issue_for_reason = issue.clone();
  let matched_interest = issue
    .recommendation_interest
    .clone()
    .filter(|interest| context.state.interests.get().contains(interest));
  let show_reason = matched_interest.is_some();
  let title = issue.title.clone();
  let category = issue.category.clone();
  let updated = relative_update_time(issue.updated_at, context.state.snapshot_at.get_untracked());
  let source_count = issue.articles.len();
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
                      <span class="home-issue-time">{updated} " · 출처 " {source_count}</span>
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
                  // TODO: Link these Home affordances when the out-of-scope Comments and Opinion Map sections are implemented.
                  <span class="home-issue-action" role="img" aria-label=format!("댓글 {comment_count}개")>
                      <img src="public/brand/icons/message-circle.svg" alt=""/><span>{comment_count}</span>
                  </span>
                  <span class="home-issue-action" role="img" aria-label="의견 지도">
                      <img src="public/brand/icons/waypoints.svg" alt=""/><span>"의견 지도"</span>
                  </span>
                  // TODO: Resolve whether Home saves an issue or its source articles before enabling this control.
                  <span class="home-issue-action home-save-placeholder" role="img" aria-label="저장 기능 결정 대기">
                      <img src="public/brand/icons/bookmark.svg" alt=""/>
                  </span>
              </div>
              {fresh.then(|| view! { <span class="visually-hidden">"최근 1시간 안에 새 소식이 더해졌어요"</span> })}
          </article>
      </li>
  }
}
