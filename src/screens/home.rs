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

/// Resolve the owning issue without confusing an article ID for an issue ID.
pub fn issue_id_for_article(issues: &[Issue], article_id: i64) -> Option<i64> {
  issues
    .iter()
    .find(|issue| {
      issue
        .articles
        .iter()
        .any(|article| article.id == article_id)
    })
    .map(|issue| issue.id)
}

/// Whether `issue_id` is currently in the saved set.
pub fn is_issue_saved(ids: &[i64], issue_id: i64) -> bool { ids.contains(&issue_id) }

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

/// One issue's in-flight mutation: the optimistic intent, plus the value the
/// issue had before it started so a failure restores it exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SavedPending {
  issue_id: i64,
  saved:    bool,
  prior:    Option<bool>,
}

/// Saved-issue state shared by Home, Explore, Saved and Briefing.
///
/// Ownership is split so no response ordering is assumed. A mutation owns
/// exactly one issue: it records the optimistic intent while its request is in
/// flight and, once the server answers, edits only that issue in
/// `authoritative`, so two mutation responses can never overwrite each other
/// whatever order they land in. A full load owns the whole set, but only if no
/// mutation settled while it was in flight: a load that started earlier than a
/// settle may predate that mutation, so its snapshot is dropped instead of
/// regressing the set, while a load that starts after every settle is applied
/// so a fresh reload still reflects changes made outside this client.
///
/// `begin_session` invalidates everything so a previous account's private saves
/// can never show for the next one, including when that account's load fails.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavedState {
  authoritative:    Vec<i64>,
  pending:          Vec<SavedPending>,
  /// Bumped whenever a mutation settles. A load remembers it at start and is
  /// applied only if it is unchanged on arrival.
  settle_epoch:     u64,
  /// Load sequencing, so two fetches in one session resolve deterministically:
  /// the ticket of the most recently applied load wins.
  next_load_seq:    u64,
  applied_load_seq: u64,
}

/// What a full load must present to `apply_snapshot` when it arrives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadTicket {
  seq:          u64,
  settle_epoch: u64,
}

impl SavedState {
  fn pending_for(&self, issue_id: i64) -> Option<&SavedPending> {
    self.pending.iter().find(|entry| entry.issue_id == issue_id)
  }

  /// Ids the cards may show: the set with every in-flight intent applied.
  pub fn visible(&self) -> Vec<i64> {
    let mut ids = self.authoritative.clone();
    for entry in &self.pending {
      apply_saved_toggle(&mut ids, entry.issue_id, entry.saved);
    }
    ids
  }

  pub fn is_saved(&self, issue_id: i64) -> bool { is_issue_saved(&self.visible(), issue_id) }

  /// A request for this issue is already in flight; a second tap must not start
  /// another one (it would toggle twice and could land out of order).
  pub fn is_pending(&self, issue_id: i64) -> bool { self.pending_for(issue_id).is_some() }

  /// Start a full load in the current session and hand back its ticket.
  pub fn begin_load(&mut self) -> LoadTicket {
    self.next_load_seq = self.next_load_seq.wrapping_add(1);
    LoadTicket {
      seq:          self.next_load_seq,
      settle_epoch: self.settle_epoch,
    }
  }

  /// Apply a full-load snapshot only if its ticket is still current: no
  /// mutation settled since the load started, and no newer load already
  /// applied. Two fetches in one session therefore cannot overwrite each other
  /// in reverse order, and a load that predates a mutation is dropped.
  pub fn apply_snapshot(&mut self, ids: Vec<i64>, ticket: LoadTicket) {
    if ticket.settle_epoch != self.settle_epoch || ticket.seq <= self.applied_load_seq {
      return;
    }
    self.applied_load_seq = ticket.seq;
    self.authoritative = ids;
  }

  /// Record the optimistic intent the in-flight request for this issue owns.
  pub fn begin(&mut self, issue_id: i64, saved: bool) {
    let prior = self.pending_for(issue_id).map(|entry| entry.saved);
    self.pending.retain(|entry| entry.issue_id != issue_id);
    self.pending.push(SavedPending {
      issue_id,
      saved,
      prior,
    });
  }

  /// Record the server's answer for one issue after a successful mutation. Only
  /// that issue changes, and later loads are held to this epoch.
  pub fn settle(&mut self, issue_id: i64, saved: bool) {
    self.pending.retain(|entry| entry.issue_id != issue_id);
    apply_saved_toggle(&mut self.authoritative, issue_id, saved);
    self.settle_epoch = self.settle_epoch.wrapping_add(1);
  }

  /// A mutation failed: drop the intent, restoring the value this issue had.
  pub fn abandon(&mut self, issue_id: i64) { self.pending.retain(|entry| entry.issue_id != issue_id); }

  /// Start a session: forget everything from the previous session, and hand
  /// back the ticket for the load that will follow.
  pub fn begin_session(&mut self) -> LoadTicket {
    self.authoritative.clear();
    self.pending.clear();
    self.settle_epoch = self.settle_epoch.wrapping_add(1);
    self.begin_load()
  }
}

/// Spawn one issue-unit save/unsave shared by Home, Explore and Briefing. The
/// request owns exactly one per-issue override, and the response is accepted
/// only for the same session — so overlapping requests cannot clobber each
/// other and a session switch cannot apply a stale result.
pub fn spawn_issue_save(
  saved: RwSignal<SavedState>,
  token: RwSignal<Option<String>>,
  screen: RwSignal<Screen>,
  issue_id: i64,
  save: bool,
  on_error: Callback<String>,
) {
  let Some(credential) = token.get_untracked() else {
    screen.set(Screen::Login);
    return;
  };
  if saved.with(|state| state.is_pending(issue_id)) {
    return;
  }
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
  /// Set by a home card's source count (MVP tier 2, 4-6) so the next briefing
  /// mount opens the sources sheet; the briefing clears it on mount.
  pub sources_intent:  RwSignal<bool>,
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
      sources_intent: RwSignal::new(false),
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
  pub selected_issue:     RwSignal<Option<i64>>,
  pub category:           RwSignal<String>,
  pub sort:               RwSignal<String>,
  pub interest_return_to: RwSignal<Screen>,
  pub nickname:           RwSignal<Option<String>>,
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
                  // HIDDEN (MVP D2): 알림 벨. 알림 동작은 Figma 메모 확정 전까지
                  // 범위 밖이므로 진입점만 숨기고 마크업은 보존한다.
                  <button type="button" class="home-bell" hidden=true aria-label="알림 동작 확인 필요" aria-disabled="true">
                      <img src="public/brand/icons/bell.svg" alt=""/>
                  </button>
              </header>
              <Greeting context=context/>
              // HIDDEN (MVP D2): 출석 보상 배너와 필터/정렬 시트 진입점. 홈은
              // 전체 분야·추천순 고정이며, 시트 구현은 home_sheet.rs에 보존한다.
              <super::home_feed::HomeFeedBody context=context/>
          </div>
          // HIDDEN (MVP D2): 새 이슈 알림 pill. 새 소식 개수는 계속 집계하지만
          // MVP 홈에는 진입점을 두지 않는다.
          {move || if context.state.new_issue_count.get() > 0 {
              view! { <button type="button" class="home-new-issues-pill" hidden=true aria-label="새 이슈 목록 맨 위로"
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
  view! {
      <div class="home-greeting">
          <img src="public/brand/character-wave.png" class="home-character" alt=""/>
          <div class="home-greeting-copy">
              {move || match context.nickname.get() {
                  Some(name) if !name.trim().is_empty() => view! { <>
                      <h1>{format!("{} 님 반가워요!", name.trim())}</h1>
                      <p>"오늘도 새로운 관점을 만나볼까요?"</p>
                  </> }.into_any(),
                  _ => view! { <>
                      <h1>"반가워요!"</h1>
                      <p>"오늘의 이슈를 여러 관점으로 살펴봐요"</p>
                  </> }.into_any(),
              }}
          </div>
      </div>
  }
}


/// HIDDEN (MVP D2): 출석 보상 배너. 홈 진입점만 숨기고 fixture는 보존한다.
#[allow(dead_code)]
fn fixture_attendance_banner(_context: HomeContext) -> AnyView {
  #[cfg(debug_assertions)]
  if _context.state.fixture.is_some() {
    if let Some(fixture) = _context.state.fixture {
      return super::home_fixtures::attendance_banner(fixture, _context.screen);
    }
  }
  view! { <span></span> }.into_any()
}

/// HIDDEN (MVP D2): 분야 필터·정렬 트리거. MVP 홈은 전체 분야·추천순 고정이라
/// 렌더하지 않는다. 시트·메뉴 구현은 home_sheet.rs에 그대로 보존한다.
#[allow(dead_code)]
#[component]
fn HomeFilters(_context: HomeContext) -> impl IntoView {
  let category_label = move || {
    let selected = _context.category.get();
    if selected.is_empty() {
      "전체 분야".to_owned()
    } else {
      selected
    }
  };
  let sort_label = move || {
    if _context.sort.get() == "newest" {
      "최신순"
    } else {
      "추천순"
    }
  };
  view! {
      <div class="home-filters" role="group" aria-label="피드 필터">
          <button type="button" class="filter-trigger primary"
              aria-haspopup="dialog" aria-expanded=move || (_context.state.overlay.get() == HomeOverlay::Category).to_string()
              on:click=move |_| _context.state.overlay.set(HomeOverlay::Category)>
              <span>{category_label}</span><img src="public/brand/icons/chevron-down.svg" alt=""/>
          </button>
          <div class="home-sort-anchor">
              <button type="button" class="filter-trigger secondary"
                  aria-haspopup="menu" aria-expanded=move || (_context.state.overlay.get() == HomeOverlay::Sort).to_string()
                  on:click=move |_| super::home_sheet::toggle_sort(_context.state)>
                  <span>{sort_label}</span><img src="public/brand/icons/chevron-down.svg" alt=""/>
              </button>
              <super::home_sheet::SortMenu context=_context/>
          </div>
      </div>
  }
}

#[cfg(test)]
mod tests {
  use {
    super::{SavedState, apply_saved_toggle, is_issue_saved, issue_id_for_article, saved_issue_ids},
    crate::types::{ActivitySavedIssue, Article, Issue},
    leptos::prelude::GetUntracked,
  };

  #[test]
  fn account_switch_never_shows_the_previous_account_saves() {
    let mut state = SavedState::default();
    let ticket = state.begin_load();
    state.apply_snapshot(vec![1, 2], ticket);
    assert_eq!(state.visible(), vec![1, 2]);
    // New account: invalidate, then the load FAILS → nothing from account A
    // shows.
    let _ = state.begin_session();
    assert!(state.visible().is_empty());
    assert!(!state.is_saved(1));
    // New account: invalidate, then the load succeeds → only its own saves.
    let ticket = state.begin_session();
    state.apply_snapshot(vec![9], ticket);
    assert_eq!(state.visible(), vec![9]);
  }

  #[test]
  fn two_loads_in_one_session_resolve_to_the_newest_started() {
    let mut state = SavedState::default();
    let older = state.begin_load();
    let newer = state.begin_load();
    // The newer fetch answers first, then the older one lands late.
    state.apply_snapshot(vec![9], newer);
    assert_eq!(state.visible(), vec![9]);
    state.apply_snapshot(vec![1], older);
    assert_eq!(
      state.visible(),
      vec![9],
      "an older fetch must not overwrite a newer one"
    );
  }

  #[test]
  fn mutation_results_never_overwrite_each_other_in_any_order() {
    for reverse in [false, true] {
      let mut state = SavedState::default();
      let ticket = state.begin_load();
      state.apply_snapshot(vec![1, 2], ticket);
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
    let ticket = state.begin_load();
    state.apply_snapshot(vec![1], ticket);
    let stale = state.begin_load(); // a load that starts now
    state.begin(1, false);
    state.settle(1, false); // the user's unsave is confirmed by the server
    assert!(!state.is_saved(1));
    // That load lands afterwards with the old list: it may predate the release,
    // so it is dropped rather than restoring issue 1.
    state.apply_snapshot(vec![1, 2], stale);
    assert!(!state.is_saved(1));
    assert!(!state.is_saved(2));
  }

  #[test]
  fn a_fresh_reload_still_reflects_changes_made_outside_this_client() {
    let mut state = SavedState::default();
    let ticket = state.begin_load();
    state.apply_snapshot(vec![1], ticket);
    state.begin(1, false);
    state.settle(1, false);
    assert!(!state.is_saved(1));
    // A load that starts after the settle observes it, so it is applied and an
    // external change (issue 5) shows up.
    let fresh = state.begin_load();
    state.apply_snapshot(vec![1, 5], fresh);
    assert!(state.is_saved(1));
    assert!(state.is_saved(5));
  }

  #[test]
  fn a_failed_mutation_restores_the_value_it_started_with() {
    let mut state = SavedState::default();
    let ticket = state.begin_load();
    state.apply_snapshot(vec![1], ticket);
    state.begin(1, false);
    state.abandon(1); // request failed → still saved
    assert!(state.is_saved(1));

    // A failure after an earlier success restores that success, not the
    // snapshot.
    state.begin(1, true);
    state.settle(1, true);
    state.begin(1, false);
    state.abandon(1);
    assert!(state.is_saved(1));
  }

  /// Reproduces the "await touches a disposed signal" defect: after disposal
  /// the signal panics on access (`reactive_graph` traits.rs:361), so a request
  /// that outlives its screen must check `is_disposed` before reading its
  /// signals.
  #[test]
  #[should_panic(expected = "has already been disposed")]
  fn a_disposed_signal_panics_on_access() {
    use leptos::prelude::{Dispose, Set};
    let signal = leptos::prelude::RwSignal::new(0_u32);
    signal.dispose();
    signal.set(7);
    let _ = signal.get_untracked();
  }

  /// The other half of the hypothesis: a WRITE to a disposed signal is inert
  /// rather than a panic, so an error callback that only writes after an await
  /// is harmless (the message is simply dropped).
  #[test]
  fn a_disposed_signal_accepts_a_write() {
    use leptos::prelude::{Dispose, Set};
    let signal = leptos::prelude::RwSignal::new(0_u32);
    signal.dispose();
    signal.set(7);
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
    let ticket = state.begin_load();
    state.apply_snapshot(vec![1], ticket);
    state.settle(2, true);
    let _ = state.begin_session();
    assert!(state.visible().is_empty());
    assert!(!state.is_pending(2));
  }

  fn saved_item(id: i64, issue_id: Option<i64>) -> ActivitySavedIssue {
    ActivitySavedIssue {
      issue: Issue {
        updates: Vec::new(),
        image_url: None,
        change_note: None,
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
          image_url: None,
          video_url: None,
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
    let items = vec![
      saved_item(90, Some(90)),
      saved_item(91, None),
      saved_item(92, Some(92)),
    ];
    assert_eq!(saved_issue_ids(&items), vec![90, 92]);
  }

  #[test]
  fn selected_article_resolves_to_its_owner_issue_not_its_own_id() {
    let mut issue = saved_item(90, Some(900)).issue;
    issue.articles[0].id = 901;
    assert_eq!(issue_id_for_article(&[issue.clone()], 901), Some(90));
    assert_eq!(issue_id_for_article(&[issue], 90), None);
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
