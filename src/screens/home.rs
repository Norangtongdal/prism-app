//! Figma Home section `4091:13920`: layout and presentation only; request and
//! cursor side effects stay in `home_feed`.
use {
  crate::{
    pagination::Pagination,
    types::{ActivitySavedIssue, Article, Issue, Screen},
  },
  leptos::{html, prelude::*},
};

/// Saved issue ids carried by a `/v1/me/saved-issues` payload. Items without an
/// `issue_id` are article-only saves and cannot match a Home issue card, so
/// they are dropped here (briefing.rs:126 matches the same `issue_id` field).
pub fn saved_issue_ids(items: &[ActivitySavedIssue]) -> Vec<i64> {
  items.iter().filter_map(|item| item.issue_id).collect()
}

/// Whether `issue_id` is currently in the saved set.
pub fn is_issue_saved(ids: &[i64], issue_id: i64) -> bool {
  ids.contains(&issue_id)
}

/// Apply one optimistic save/unsave to the saved set without duplicates. The
/// same call restores the prior state on failure, so rollback is exact.
pub fn apply_saved_toggle(ids: &mut Vec<i64>, issue_id: i64, saved: bool) {
  if saved {
    if !ids.contains(&issue_id) {
      ids.push(issue_id);
    }
  } else {
    ids.retain(|id| *id != issue_id);
  }
}

#[allow(dead_code)] // Home frames are constructed exclusively by debug-only URL fixtures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeFixture {
  Member,
  Guest,
  Environment,
  InitialLoading,
  LoadMoreNewIssues,
  NetworkError,
  EmptyEducation,
  CategorySheet,
  SortSheet,
  RecommendationReason,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HomeOverlay {
  #[default]
  None,
  Category,
  Sort,
  Recommendation,
}

#[derive(Clone, Copy)]
pub struct HomeState {
  pub issues:          RwSignal<Vec<Issue>>,
  pub new_issue_count: RwSignal<usize>,
  pub interests:       RwSignal<Vec<String>>,
  pub saved_issue_ids: RwSignal<Vec<i64>>,
  pub loading:         RwSignal<bool>,
  pub loading_more:    RwSignal<bool>,
  pub error:           RwSignal<String>,
  pub cursor_error:    RwSignal<String>,
  pub pagination:      RwSignal<Pagination>,
  pub refresh:         RwSignal<u32>,
  pub request_epoch:   RwSignal<crate::core::RequestEpoch>,
  pub overlay:         RwSignal<HomeOverlay>,
  pub reason_issue:    RwSignal<Option<Issue>>,
  pub snapshot_at:     RwSignal<i64>,
  pub scroll_top:      RwSignal<i32>,
  pub fixture:         Option<HomeFixture>,
}

impl HomeState {
  pub fn new(fixture: Option<HomeFixture>) -> Self {
    let state = Self {
      issues: RwSignal::new(Vec::new()),
      new_issue_count: RwSignal::new(0),
      interests: RwSignal::new(Vec::new()),
      saved_issue_ids: RwSignal::new(Vec::new()),
      loading: RwSignal::new(true),
      loading_more: RwSignal::new(false),
      error: RwSignal::new(String::new()),
      cursor_error: RwSignal::new(String::new()),
      pagination: RwSignal::new(Pagination::default()),
      refresh: RwSignal::new(0),
      request_epoch: RwSignal::new(crate::core::RequestEpoch::default()),
      overlay: RwSignal::new(HomeOverlay::None),
      reason_issue: RwSignal::new(None),
      snapshot_at: RwSignal::new(0),
      scroll_top: RwSignal::new(0),
      fixture,
    };
    #[cfg(debug_assertions)]
    if let Some(fixture) = fixture {
      super::home_fixtures::populate(state, fixture);
    }
    state
  }

  pub fn clear(&self) {
    self.request_epoch.update(|epoch| {
      epoch.next();
    });
    self.issues.set(Vec::new());
    self.new_issue_count.set(0);
    self.interests.set(Vec::new());
    self.saved_issue_ids.set(Vec::new());
    self.loading.set(false);
    self.loading_more.set(false);
    self.error.set(String::new());
    self.cursor_error.set(String::new());
    self.pagination.set(Pagination::default());
    self.overlay.set(HomeOverlay::None);
    self.reason_issue.set(None);
    self.snapshot_at.set(0);
    self.scroll_top.set(0);
  }
}

#[derive(Clone, Copy)]
pub struct HomeContext {
  pub screen:             RwSignal<Screen>,
  pub token:              RwSignal<Option<String>>,
  pub selected_article:   RwSignal<Option<Article>>,
  pub category:           RwSignal<String>,
  pub sort:               RwSignal<String>,
  pub interest_return_to: RwSignal<Screen>,
  pub state:              HomeState,
}

#[component]
pub fn Home(context: HomeContext) -> impl IntoView {
  let scroll_ref = NodeRef::<html::Div>::new();
  Effect::new(move |_| {
    let position = context.state.scroll_top.get();
    if let Some(element) = scroll_ref.get() {
      element.set_scroll_top(position);
    }
  });
  view! {
      <section class="home-screen" aria-label="홈 피드">
          <div class="home-scroll" node_ref=scroll_ref
              on:scroll=move |_| {
                  if let Some(element) = scroll_ref.get() {
                      context.state.scroll_top.set(element.scroll_top());
                  }
              }>
              <div class="home-statusbar-space" aria-hidden="true"></div>
              <header class="home-topbar">
                  <img class="home-logo" src="public/brand/prism-lockup.png" alt="Prism"/>
                  // TODO: Enable notification navigation after the behavior in Figma memo is approved.
                  <button type="button" class="home-bell" aria-label="알림 동작 확인 필요" aria-disabled="true">
                      <img src="public/brand/icons/bell.svg" alt=""/>
                  </button>
              </header>
              <Greeting context=context/>
              {fixture_attendance_banner(context)}
              <HomeFilters context=context/>
              <super::home_feed::HomeFeedBody context=context/>
          </div>
          <super::home_sheet::HomeSheet context=context/>
          {move || if context.state.new_issue_count.get() > 0 {
              view! { <button type="button" class="home-new-issues-pill" aria-label="새 이슈 목록 맨 위로"
                  on:click=move |_| {
                      context.state.scroll_top.set(0);
                      context.state.pagination.set(Pagination::default());
                      context.state.refresh.update(|value| *value = value.wrapping_add(1));
                  }>
                  <img src="public/brand/icons/arrow-left.svg" alt=""/>
                  <span>{format!("새 이슈 {}개", context.state.new_issue_count.get())}</span>
              </button> }.into_any()
          } else { view! { <span></span> }.into_any() }}
      </section>
  }
}

#[component]
fn Greeting(context: HomeContext) -> impl IntoView {
  let signed_in = move || context.token.get().is_some() || fixture_member(context.state.fixture);
  view! {
      <div class="home-greeting">
          <img src="public/brand/character-wave.png" class="home-character" alt=""/>
          <div class="home-greeting-copy">
              {move || if signed_in() {
                  view! { <>
                      // NOTE: The API has no nickname field; do not substitute the user's email.
                      <h1>"반가워요!"</h1>
                      <p>"오늘도 새로운 관점을 만나볼까요?"</p>
                  </> }.into_any()
              } else {
                  view! { <>
                      <h1>"반가워요!"</h1>
                      <p>"로그인하면 관심 분야에 맞춘"<br/>"이슈를 먼저 볼 수 있어요"</p>
                  </> }.into_any()
              }}
          </div>
      </div>
  }
}

fn fixture_member(fixture: Option<HomeFixture>) -> bool {
  matches!(
    fixture,
    Some(
      HomeFixture::Member
        | HomeFixture::Environment
        | HomeFixture::InitialLoading
        | HomeFixture::LoadMoreNewIssues
        | HomeFixture::NetworkError
        | HomeFixture::EmptyEducation
        | HomeFixture::CategorySheet
        | HomeFixture::SortSheet
        | HomeFixture::RecommendationReason
    )
  )
}

fn fixture_attendance_banner(_context: HomeContext) -> AnyView {
  #[cfg(debug_assertions)]
  if _context.state.fixture.is_some() {
    if let Some(fixture) = _context.state.fixture {
      return super::home_fixtures::attendance_banner(fixture, _context.screen);
    }
  }
  view! { <span></span> }.into_any()
}

#[component]
fn HomeFilters(context: HomeContext) -> impl IntoView {
  let category_label = move || {
    let selected = context.category.get();
    if selected.is_empty() {
      "전체 분야".to_owned()
    } else {
      selected
    }
  };
  let sort_label = move || {
    if context.sort.get() == "newest" {
      "최신순"
    } else {
      "추천순"
    }
  };
  view! {
      <div class="home-filters" role="group" aria-label="피드 필터">
          <button type="button" class="filter-trigger primary"
              aria-haspopup="dialog" aria-expanded=move || (context.state.overlay.get() == HomeOverlay::Category).to_string()
              on:click=move |_| context.state.overlay.set(HomeOverlay::Category)>
              <span>{category_label}</span><img src="public/brand/icons/chevron-down.svg" alt=""/>
          </button>
          <div class="home-sort-anchor">
              <button type="button" class="filter-trigger secondary"
                  aria-haspopup="menu" aria-expanded=move || (context.state.overlay.get() == HomeOverlay::Sort).to_string()
                  on:click=move |_| super::home_sheet::toggle_sort(context.state)>
                  <span>{sort_label}</span><img src="public/brand/icons/chevron-down.svg" alt=""/>
              </button>
              <super::home_sheet::SortMenu context=context/>
          </div>
      </div>
  }
}

#[cfg(test)]
mod tests {
  use {
    super::{apply_saved_toggle, is_issue_saved, saved_issue_ids},
    crate::types::{ActivitySavedIssue, Article, Issue},
  };

  fn saved_item(id: i64, issue_id: Option<i64>) -> ActivitySavedIssue {
    ActivitySavedIssue {
      issue: Issue {
        id,
        title: "제목".into(),
        category: "사회".into(),
        updated_at: 0,
        summary: None,
        ai_generated: false,
        summary_model: None,
        comment_count: 0,
        recommendation_interest: None,
        articles: vec![Article {
          id,
          title: "기사".into(),
          url: "https://example.com/a".into(),
          provider: "출처".into(),
          category: "사회".into(),
          published_at: "2026-10-29".into(),
          summary: None,
          ai_generated: false,
          summary_model: None,
        }],
        briefing: None,
      },
      issue_id,
      saved_at: Some(0),
      is_new: false,
    }
  }

  #[test]
  fn saved_ids_keep_only_issue_level_saves() {
    let items = vec![saved_item(90, Some(90)), saved_item(91, None), saved_item(92, Some(92))];
    assert_eq!(saved_issue_ids(&items), vec![90, 92]);
  }

  #[test]
  fn toggle_adds_then_removes_without_duplicates() {
    let mut ids = Vec::new();
    apply_saved_toggle(&mut ids, 5, true);
    apply_saved_toggle(&mut ids, 5, true);
    assert_eq!(ids, vec![5]);
    assert!(is_issue_saved(&ids, 5));

    apply_saved_toggle(&mut ids, 5, false);
    assert!(ids.is_empty());
    assert!(!is_issue_saved(&ids, 5));
  }

  #[test]
  fn rollback_reuses_the_same_toggle_to_restore_prior_state() {
    let mut ids = vec![7];
    // Optimistic unsave, then a failed request restores exactly one entry.
    apply_saved_toggle(&mut ids, 7, false);
    assert!(!is_issue_saved(&ids, 7));
    apply_saved_toggle(&mut ids, 7, true);
    assert_eq!(ids, vec![7]);
  }
}
