//! Home feed state presentations from Figma frames 35:3640, 35:3879, 35:3933,
//! and 35:4139.
use {
  super::{
    home::{apply_saved_toggle, is_issue_saved, saved_issue_ids, HomeContext},
    home_issue::HomeIssueCard,
    states::SectionError,
  },
  crate::{
    api,
    types::{Issue, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
};

#[component]
pub fn HomeFeedBody(context: HomeContext) -> impl IntoView {
  let next_page = move |_| {
    context.state.pagination.update(|page| {
      page.next_page();
    });
  };
  let saved_generation = RwSignal::new(0_u64);
  let saving = RwSignal::new(None::<i64>);
  let save_error = RwSignal::new(String::new());

  // The card's Saved=Yes state comes from `/v1/me/saved-issues`; load it once per
  // session so the feed agrees with the Saved tab and Briefing (briefing.rs
  // matches the same `issue_id` field).
  Effect::new(move |_| {
    let token = context.token.get();
    saved_generation.update(|value| *value = value.wrapping_add(1));
    let run = saved_generation.get_untracked();
    let Some(token) = token else {
      context.state.saved_issue_ids.set(Vec::new());
      return;
    };
    spawn_local(async move {
      if let Ok(items) = api::fetch_saved_issues(&token).await {
        if run == saved_generation.get_untracked() && context.token.get_untracked().as_deref() == Some(token.as_str()) {
          context.state.saved_issue_ids.set(saved_issue_ids(&items.items));
        }
      }
    });
  });

  // Issue-unit save/unsave: optimistic update with an exact rollback, guarded by
  // the same generation/session check the feed requests use.
  let toggle_save = move |issue: Issue, save: bool| {
    let Some(token) = context.token.get_untracked() else { context.screen.set(Screen::Login); return; };
    let issue_id = issue.id;
    let run = saved_generation.get_untracked();
    saving.set(Some(issue_id));
    save_error.set(String::new());
    context.state.saved_issue_ids.update(|ids| apply_saved_toggle(ids, issue_id, save));
    spawn_local(async move {
      let result = if save { api::save_issue(issue_id, &token).await } else { api::unsave_issue(issue_id, &token).await };
      if run != saved_generation.get_untracked() || context.token.get_untracked().as_deref() != Some(token.as_str()) { return; }
      saving.set(None);
      match result {
        Ok(items) => context.state.saved_issue_ids.set(saved_issue_ids(&items.items)),
        Err(message) => {
          context.state.saved_issue_ids.update(|ids| apply_saved_toggle(ids, issue_id, !save));
          save_error.set(message);
        },
      }
    });
  };

  view! {
      {move || {
          let issues = context.state.issues.get();
          let is_loading = context.state.loading.get();
          let error = context.state.error.get();
          if is_loading && issues.is_empty() {
              return skeleton_posts().into_any();
          }
          if !error.is_empty() && issues.is_empty() {
              return view! {
                  <HomeNetworkError on_retry=move |_| context.state.refresh.update(|value| *value = value.wrapping_add(1))/>
              }.into_any();
          }
          if issues.is_empty() {
              let category = context.category.get();
              let title = if category.is_empty() {
                  "새 이슈가 아직 없어요".to_owned()
              } else {
                  format!("{category} 분야의 새 이슈가 아직 없어요")
              };
              return view! {
                  <HomeEmptyState title=title on_all=move |_| context.category.set(String::new())/>
              }.into_any();
          }
          let cards = issues.into_iter().map(|issue| {
              let issue_id = issue.id;
              let saved = is_issue_saved(&context.state.saved_issue_ids.get(), issue_id);
              let for_save = issue.clone();
              let for_unsave = issue.clone();
              view! { <HomeIssueCard context=context issue
                  is_saved=saved
                  unsaving=saving
                  on_save=Callback::new(move |()| toggle_save(for_save.clone(), true))
                  on_unsave=Callback::new(move |()| toggle_save(for_unsave.clone(), false))/> }
          }).collect_view();
          let can_load_more = context.state.pagination.with(crate::pagination::Pagination::can_load_more);
          view! {
              <ul class="home-issue-list" aria-label="이슈 피드">{cards}</ul>
              {(!error.is_empty()).then(|| view! {
                  <SectionError message=error.clone() retry_label="다시 시도"
                      on_retry=move |_| context.state.refresh.update(|value| *value = value.wrapping_add(1))/>
              })}
              {if context.state.loading_more.get() {
                  view! { <div class="home-load-more" role="status" aria-live="polite">
                      <img src="public/brand/spinner.png" alt=""/><span>"이슈를 더 불러오고 있어요"</span>
                  </div> }.into_any()
              } else if can_load_more {
                  view! { <button type="button" class="home-load-more-button" on:click=next_page>
                      "더 불러오기"
                  </button> }.into_any()
              } else {
                  view! { <p class="home-end-of-feed" role="status">"마지막 이슈입니다."</p> }.into_any()
              }}
              {(!context.state.cursor_error.get().is_empty()).then(|| view! {
                  <p class="home-cursor-warning" role="status">{context.state.cursor_error.get()}</p>
              })}
              {(!save_error.get().is_empty()).then(|| view! {
                  <p class="home-cursor-warning" role="alert">{save_error.get()}</p>
              })}
          }.into_any()
      }}
  }
}

#[component]
fn HomeNetworkError(on_retry: impl Fn(leptos::ev::MouseEvent) + 'static) -> impl IntoView {
  view! {
    <div class="home-state-view home-network-error" role="alert">
      <img class="home-empty-character" src="public/brand/character-pout.png" alt=""/>
      <h2>"연결 상태를 확인해 주세요"</h2>
      <p>"인터넷 연결이 불안정해 이슈를 불러오지 못했어요"</p>
      <button type="button" class="home-secondary-action" on:click=on_retry>"다시 시도"</button>
    </div>
  }
}

#[component]
fn HomeEmptyState(title: String, on_all: impl Fn(leptos::ev::MouseEvent) + 'static) -> impl IntoView {
  view! {
      <div class="home-state-view home-empty-state" role="status">
          <img class="home-empty-character" src="public/brand/character-surprised.png" alt=""/>
          <h2>{title}</h2>
          <p>"다른 분야의 이슈를 먼저 둘러보세요"</p>
          <button type="button" class="home-secondary-action" on:click=on_all>"전체 분야 보기"</button>
      </div>
  }
}

fn skeleton_posts() -> impl IntoView {
  view! {
      <div class="home-skeleton-list" aria-hidden="true">
          {(0..3).map(|_| view! {
              <div class="home-skeleton-post">
                  <div class="home-skeleton-meta"><span/><span/></div>
                  <div class="home-skeleton-content">
                      <div class="home-skeleton-copy"><span/><span/><span/><span/></div>
                      <span class="home-skeleton-image"/>
                  </div>
                  <div class="home-skeleton-actions"><span/><span/></div>
              </div>
          }).collect_view()}
      </div>
  }
}
