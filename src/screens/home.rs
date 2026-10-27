//! Figma Home section `4091:13920`: layout and presentation only; request and
//! cursor side effects stay in `home_feed`.
use {
  crate::{
    pagination::Pagination,
    types::{Article, Issue, Screen},
  },
  leptos::{html, prelude::*},
};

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
          <HomeBottomNav context=context/>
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

#[component]
fn HomeBottomNav(context: HomeContext) -> impl IntoView {
  view! {
      <nav class="home-bottom-nav" aria-label="주요 메뉴">
          <button type="button" class="home-nav-item is-selected" aria-current="page" on:click=move |_| context.screen.set(Screen::Home)>
              <img src="public/brand/icons/house-filled.svg" alt=""/><span>"피드"</span>
          </button>
          <button type="button" class="home-nav-item" on:click=move |_| context.screen.set(Screen::Search)>
              <img src="public/brand/icons/search.svg" alt=""/><span>"검색"</span>
          </button>
          <button type="button" class="home-nav-item" on:click=move |_| context.screen.set(crate::core::require_account(context.token.get().is_some(), Screen::Saved))>
              <img src="public/brand/icons/bookmark.svg" alt=""/><span>"내 활동"</span>
          </button>
          // TODO: Route to Settings when section 08 is in scope.
          <button type="button" class="home-nav-item" aria-disabled="true">
              <img src="public/brand/icons/settings.svg" alt=""/><span>"설정"</span>
          </button>
      </nav>
  }
}
