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

/// Apply one optimistic save/unsave to a saved-id set without duplicates.
pub fn apply_saved_toggle(ids: &mut Vec<i64>, issue_id: i64, saved: bool) {
  if saved {
    if !ids.contains(&issue_id) {
      ids.push(issue_id);
    }
  } else {
    ids.retain(|id| *id != issue_id);
  }
}

/// One issue's locally-known saved value. `pending` marks the in-flight request
/// that owns the value; `prior` restores the previous value if that request
/// fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SavedOverride {
  issue_id: i64,
  saved: bool,
  pending: bool,
  prior: Option<bool>,
}

/// Saved-issue state shared by Home, Explore, Saved and Briefing.
///
/// Ownership is per issue and no network ordering is assumed. `authoritative` is
/// the last full-load snapshot, and a load owns the set. `overrides` is the
/// local truth for the issues a mutation touched: the optimistic intent while
/// its request is in flight, and the server's answer for that issue once it
/// completes. A mutation owns exactly one issue, so two mutation responses can
/// never overwrite each other; and because an override always wins over the
/// snapshot, a load (or a mutation response) that started earlier can never
/// regress a newer result, no matter which response lands first.
///
/// `begin_load` invalidates everything so a previous account's private saves can
/// never show for the next one, including when that account's load fails.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavedState {
  authoritative: Vec<i64>,
  overrides: Vec<SavedOverride>,
}

impl SavedState {
  fn override_for(&self, issue_id: i64) -> Option<&SavedOverride> {
    self.overrides.iter().find(|entry| entry.issue_id == issue_id)
  }

  /// Ids the cards may show: the snapshot with every override applied.
  pub fn visible(&self) -> Vec<i64> {
    let mut ids: Vec<i64> = self
      .authoritative
      .iter()
      .copied()
      .filter(|issue_id| !self.override_for(*issue_id).is_some_and(|entry| !entry.saved))
      .collect();
    for entry in &self.overrides {
      apply_saved_toggle(&mut ids, entry.issue_id, entry.saved);
    }
    ids
  }

  pub fn is_saved(&self, issue_id: i64) -> bool {
    is_issue_saved(&self.visible(), issue_id)
  }

  /// A request for this issue is already in flight; a second tap must not start
  /// another one (it would toggle twice and could land out of order).
  pub fn is_pending(&self, issue_id: i64) -> bool {
    self.override_for(issue_id).is_some_and(|entry| entry.pending)
  }

  /// Replace the full-load snapshot. Issues a mutation owns keep their value.
  pub fn apply_snapshot(&mut self, ids: Vec<i64>) {
    self.authoritative = ids;
  }

  /// Record the optimistic intent the in-flight request for this issue owns.
  pub fn begin(&mut self, issue_id: i64, saved: bool) {
    let prior = self.override_for(issue_id).map(|entry| entry.saved);
    self.overrides.retain(|entry| entry.issue_id != issue_id);
    self.overrides.push(SavedOverride { issue_id, saved, pending: true, prior });
  }

  /// Record the server's answer for one issue after a successful mutation. The
  /// value persists so an older load cannot regress it.
  pub fn settle(&mut self, issue_id: i64, saved: bool) {
    self.overrides.retain(|entry| entry.issue_id != issue_id);
    self.overrides.push(SavedOverride { issue_id, saved, pending: false, prior: None });
  }

  /// A mutation failed: restore the value this issue had before it started.
  pub fn abandon(&mut self, issue_id: i64) {
    let prior = self.override_for(issue_id).and_then(|entry| entry.prior);
    self.overrides.retain(|entry| entry.issue_id != issue_id);
    if let Some(saved) = prior {
      self.overrides.push(SavedOverride { issue_id, saved, pending: false, prior: None });
    }
  }

  /// Start a session load: forget everything from the previous session.
  pub fn begin_load(&mut self) {
    self.authoritative.clear();
    self.overrides.clear();
  }
}

/// Spawn one issue-unit save/unsave shared by Home, Explore and Briefing. The
/// request owns exactly one per-issue override, and the response is accepted
/// only for the same session — so overlapping requests cannot clobber each other
/// and a session switch cannot apply a stale result.
pub fn spawn_issue_save(
  saved: RwSignal<SavedState>,
  token: RwSignal<Option<String>>,
  screen: RwSignal<Screen>,
  issue_id: i64,
  save: bool,
  on_error: Callback<String>,
) {
  let Some(credential) = token.get_untracked() else { screen.set(Screen::Login); return; };
  if saved.with(|state| state.is_pending(issue_id)) { return; }
  let generation = crate::session::generation();
  saved.update(|state| state.begin(issue_id, save));
  leptos::task::spawn_local(async move {
    let result = if save {
      crate::api::save_issue(issue_id, &credential).await
    } else {
      crate::api::unsave_issue(issue_id, &credential).await
    };
    if crate::session::generation() != generation || token.get_untracked().as_deref() != Some(credential.as_str()) {
      return;
    }
    match result {
      // A mutation owns exactly this issue: it settles that issue's value and
      // never rewrites the whole set from a response that may be stale.
      Ok(items) => {
        let server_saved = saved_issue_ids(&items.items).contains(&issue_id);
        saved.update(|state| state.settle(issue_id, server_saved));
      },
      Err(message) => {
        saved.update(|state| state.abandon(issue_id));
        on_error.run(message);
      },
    }
  });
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
  pub saved:           RwSignal<SavedState>,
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
      saved: RwSignal::new(SavedState::default()),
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
    self.saved.set(SavedState::default());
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
    super::{apply_saved_toggle, is_issue_saved, saved_issue_ids, SavedState},
    crate::types::{ActivitySavedIssue, Article, Issue},
  };

  #[test]
  fn account_switch_never_shows_the_previous_account_saves() {
    let mut state = SavedState::default();
    state.apply_snapshot(vec![1, 2]);
    assert_eq!(state.visible(), vec![1, 2]);
    // New account: invalidate, then the load FAILS → nothing from account A shows.
    state.begin_load();
    assert!(state.visible().is_empty());
    assert!(!state.is_saved(1));
    // New account: invalidate, then the load succeeds → only its own saves.
    state.begin_load();
    state.apply_snapshot(vec![9]);
    assert_eq!(state.visible(), vec![9]);
  }

  #[test]
  fn mutation_results_never_overwrite_each_other_in_any_order() {
    for reverse in [false, true] {
      let mut state = SavedState::default();
      state.apply_snapshot(vec![1, 2]);
      state.begin(1, false);
      state.begin(2, false);
      assert!(state.visible().is_empty());
      // Each mutation owns one issue, so the landing order cannot matter.
      let order = if reverse { [2, 1] } else { [1, 2] };
      for issue_id in order {
        state.settle(issue_id, false);
      }
      assert!(state.visible().is_empty(), "reverse={reverse}");
    }
  }

  #[test]
  fn a_stale_load_cannot_regress_a_settled_mutation() {
    let mut state = SavedState::default();
    state.apply_snapshot(vec![1]);
    state.begin(1, false);
    state.settle(1, false); // the user's unsave is confirmed by the server
    assert!(!state.is_saved(1));
    // A load that started before the mutation lands afterwards and still lists
    // issue 1. The settled override must win; the load still adds issue 2.
    state.apply_snapshot(vec![1, 2]);
    assert!(!state.is_saved(1));
    assert!(state.is_saved(2));
  }

  #[test]
  fn a_failed_mutation_restores_the_value_it_started_with() {
    let mut state = SavedState::default();
    state.apply_snapshot(vec![1]);
    state.begin(1, false);
    state.abandon(1); // request failed → still saved
    assert!(state.is_saved(1));

    // A failure after an earlier success restores that success, not the snapshot.
    state.begin(1, true);
    state.settle(1, true);
    state.begin(1, false);
    state.abandon(1);
    assert!(state.is_saved(1));
  }

  #[test]
  fn one_issue_owns_at_most_one_in_flight_request() {
    let mut state = SavedState::default();
    state.begin(7, true);
    assert!(state.is_pending(7));
    assert!(!state.is_pending(8));
    state.settle(7, true);
    assert!(!state.is_pending(7));
    // A different issue may still be in flight at the same time.
    state.begin(8, true);
    assert!(state.is_pending(8));
  }

  #[test]
  fn a_session_load_forgets_every_override() {
    let mut state = SavedState::default();
    state.apply_snapshot(vec![1]);
    state.settle(2, true);
    state.begin_load();
    assert!(state.visible().is_empty());
    assert!(!state.is_pending(2));
  }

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
