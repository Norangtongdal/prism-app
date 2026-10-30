//! Figma Home category sheet, sort dropdown and recommendation-reason sheet.
use {
  super::{
    home::{HomeContext, HomeOverlay},
    home_logic::fresh_issue_reason,
  },
  crate::types::CATEGORIES,
  leptos::{ev::KeyboardEvent, html, prelude::*},
  wasm_bindgen::JsCast,
};

pub fn toggle_sort(state: super::home::HomeState) {
  state.overlay.update(|overlay| {
    *overlay = if *overlay == HomeOverlay::Sort {
      HomeOverlay::None
    } else {
      HomeOverlay::Sort
    };
  });
}

#[component]
pub fn SortMenu(context: HomeContext) -> impl IntoView {
  view! {
      {move || if context.state.overlay.get() == HomeOverlay::Sort {
          view! { <>
              <button type="button" class="home-sort-dismiss" aria-label="정렬 메뉴 닫기"
                  on:click=move |_| context.state.overlay.set(HomeOverlay::None)></button>
              <div class="home-sort-menu" role="menu" aria-label="정렬 선택">
                  <SortOption context=context value="recommended" label="추천순"/>
                  <SortOption context=context value="newest" label="최신순"/>
              </div>
          </> }.into_any()
      } else { view! { <span></span> }.into_any() }}
  }
}

#[component]
fn SortOption(context: HomeContext, value: &'static str, label: &'static str) -> impl IntoView {
  let selected = Signal::derive(move || context.sort.get() == value);
  view! {
      <button type="button" class="home-sort-option" role="menuitemradio"
          aria-checked=move || selected.get().to_string()
          class:is-selected=move || selected.get()
          on:click=move |_| { context.sort.set(value.to_owned()); context.state.overlay.set(HomeOverlay::None); }>
          <span>{label}</span>
          {move || selected.get().then(|| view! { <img src="public/brand/icons/check.svg" alt=""/> })}
      </button>
  }
}

#[component]
pub fn HomeSheet(context: HomeContext) -> impl IntoView {
  view! {
      <CategorySheet context=context/>
      <RecommendationSheet context=context/>
  }
}

#[component]
fn CategorySheet(context: HomeContext) -> impl IntoView {
  let open = Signal::derive(move || context.state.overlay.get() == HomeOverlay::Category);
  let close = Callback::new(move |()| context.state.overlay.set(HomeOverlay::None));
  view! {
      <Show when=move || open.get()>
          <SheetFrame title="분야 선택" open=Signal::derive(move || open.get()) on_close=close>
              <div class="home-category-options" role="radiogroup" aria-label="분야 선택">
                  <CategoryOption context=context label="전체 분야" value=""/>
                  {context.state.interests.get().into_iter().filter(|value| CATEGORIES.contains(&value.as_str()))
                      .map(|value| view! { <CategoryOption context=context label=value.clone() value=value.clone()/> })
                      .collect_view()}
              </div>
              <div class="home-sheet-divider"></div>
              <button type="button" class="home-sheet-action" on:click=move |_| {
                  context.interest_return_to.set(crate::types::Screen::Home);
                  if context.token.get().is_some() {
                      context.screen.set(crate::types::Screen::Interests);
                  } else {
                      context.screen.set(crate::types::Screen::Login);
                  }
              }>
                  <img src="public/brand/icons/plus.svg" alt=""/><span>"내 관심 분야 추가"</span>
              </button>
          </SheetFrame>
      </Show>
  }
}

#[component]
fn CategoryOption(context: HomeContext, #[prop(into)] label: String, #[prop(into)] value: String) -> impl IntoView {
  let selected_value = value.clone();
  let is_selected = Signal::derive(move || context.category.get() == selected_value);
  view! {
      <button type="button" class="home-category-option" role="radio"
          aria-checked=move || is_selected.get().to_string()
          class:is-selected=move || is_selected.get()
          on:click=move |_| {
              context.category.set(value.clone());
              context.state.overlay.set(HomeOverlay::None);
          }>
          <span>{label}</span>
          {move || is_selected.get().then(|| view! { <img src="public/brand/icons/check.svg" alt=""/> })}
      </button>
  }
}

#[component]
fn RecommendationSheet(context: HomeContext) -> impl IntoView {
  let open = Signal::derive(move || context.state.overlay.get() == HomeOverlay::Recommendation);
  let close = Callback::new(move |()| {
    context.state.overlay.set(HomeOverlay::None);
    context.state.reason_issue.set(None);
  });
  view! {
      <Show when=move || open.get()>
          <SheetFrame title="추천 이유" open=Signal::derive(move || open.get()) on_close=close>
              {move || context.state.reason_issue.get().map(|issue| {
                  let reason_interest = issue.recommendation_interest.clone();
                  let fresh = fresh_issue_reason(issue.updated_at, context.state.snapshot_at.get());
                  view! { <>
                      <div class="home-reason-issue"><p>{issue.title.clone()}</p></div>
                      <div class="home-reason-list">
                          {reason_interest.map(|interest| view! {
                              <p class="home-reason-row">
                                  <img src="public/brand/icons/leaf.svg" alt=""/>
                                  <span>{format!("관심 분야 '{interest}'과 관련된 이슈예요")}</span>
                              </p>
                          })}
                          {fresh.then(|| view! {
                              <p class="home-reason-row">
                                  <img src="public/brand/icons/clock-3.svg" alt=""/>
                                  <span>"최근 1시간 안에 새 소식이 더해졌어요"</span>
                              </p>
                          })}
                      </div>
                      <button type="button" class="home-recommendation-settings" on:click=move |_| {
                          context.interest_return_to.set(crate::types::Screen::Home);
                          context.state.overlay.set(HomeOverlay::None);
                          context.state.reason_issue.set(None);
                          context.screen.set(crate::types::Screen::Interests);
                      }>
                          <span>"추천 설정 바꾸기"</span><img src="public/brand/icons/chevron-right.svg" alt=""/>
                      </button>
                  </> }
              })}
          </SheetFrame>
      </Show>
  }
}

#[component]
fn SheetFrame(title: &'static str, open: Signal<bool>, on_close: Callback<()>, children: Children) -> impl IntoView {
  let close_ref = NodeRef::<html::Button>::new();
  let opener = RwSignal::new(None::<web_sys::Element>);
  let was_open = RwSignal::new(false);
  on_cleanup(move || restore_sheet(opener, was_open, true));
  Effect::new(move |_| match (open.get(), was_open.get_untracked()) {
    (true, false) => {
      was_open.set(true);
      opener.set(document().active_element());
      lock_body();
      if let Some(button) = close_ref.get() {
        let _ = button.focus();
      }
    },
    (false, true) => restore_sheet(opener, was_open, true),
    _ => {},
  });
  let section_ref = NodeRef::<html::Section>::new();
  let keydown = move |event: KeyboardEvent| {
    if event.key() == "Escape" {
      event.prevent_default();
      on_close.run(());
      return;
    }
    super::sheets::run_focus_trap(section_ref.get(), &event);
  };
  view! {
      <div class="home-sheet-overlay" role="presentation" on:click=move |_| on_close.run(())>
          <section class="home-bottom-sheet" role="dialog" aria-modal="true" aria-label=title
              node_ref=section_ref tabindex="-1" on:click=move |event| event.stop_propagation() on:keydown=keydown>
              <div class="home-sheet-handle" aria-hidden="true"></div>
              <header class="home-sheet-header">
                  <h2>{title}</h2>
                  <button type="button" node_ref=close_ref aria-label="닫기" on:click=move |_| on_close.run(())>
                      <img src="public/brand/icons/x.svg" alt=""/>
                  </button>
              </header>
              {children()}
              <div class="home-sheet-safe-area" aria-hidden="true"></div>
          </section>
      </div>
  }
}

/// Reference-counted body-scroll lock shared by every sheet. Nesting is counted,
/// so two sheets that close out of order cannot leave the page locked or
/// unlocked: the overflow the page had before the first holder locked it is
/// restored only when the last holder releases.
#[derive(Default)]
pub(crate) struct BodyLockState {
  depth: usize,
  prior: Option<String>,
}

/// What a lock/release must do to the body, or `None` when nothing changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BodyLockAction {
  Lock,
  Restore(Option<String>),
  None,
}

impl BodyLockState {
  pub(crate) fn acquire(&mut self, current: Option<String>) -> BodyLockAction {
    self.depth += 1;
    if self.depth == 1 {
      self.prior = current;
      BodyLockAction::Lock
    } else {
      BodyLockAction::None
    }
  }

  pub(crate) fn release(&mut self) -> BodyLockAction {
    if self.depth == 0 {
      return BodyLockAction::None;
    }
    self.depth -= 1;
    if self.depth == 0 {
      BodyLockAction::Restore(self.prior.take())
    } else {
      BodyLockAction::None
    }
  }
}

thread_local! {
  static BODY_LOCK: std::cell::RefCell<BodyLockState> = std::cell::RefCell::new(BodyLockState::default());
}

fn current_overflow() -> Option<String> {
  document().body().and_then(|body| body.style().get_property_value("overflow").ok())
}

fn apply_overflow(value: Option<String>) {
  if let Some(body) = document().body() {
    let _ = body.style().set_property("overflow", value.as_deref().unwrap_or(""));
  }
}

pub(crate) fn lock_body() {
  let action = BODY_LOCK.with(|lock| lock.borrow_mut().acquire(current_overflow()));
  if action == BodyLockAction::Lock {
    apply_overflow(Some("hidden".to_owned()));
  }
}

/// Release this sheet: restore the body scroll, and return focus to the opener
/// only when `refocus` is set. A sheet that closes while another one is still on
/// top must not steal the keyboard from it.
pub(crate) fn restore_sheet(opener: RwSignal<Option<web_sys::Element>>, was_open: RwSignal<bool>, refocus: bool) {
  if !was_open.get_untracked() {
    return;
  }
  was_open.set(false);
  if let BodyLockAction::Restore(prior) = BODY_LOCK.with(|lock| lock.borrow_mut().release()) {
    apply_overflow(prior);
  }
  if !refocus {
    return;
  }
  if let Some(element) = opener.get_untracked() {
    if let Ok(button) = element.dyn_into::<web_sys::HtmlElement>() {
      let _ = button.focus();
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::{toggle_sort, BodyLockAction, BodyLockState},
    crate::screens::home::{HomeOverlay, HomeState},
    leptos::prelude::GetUntracked,
  };

  #[test]
  fn nested_sheets_keep_the_body_locked_until_the_last_release() {
    let mut lock = BodyLockState::default();
    assert_eq!(lock.acquire(Some(String::new())), BodyLockAction::Lock);
    assert_eq!(lock.acquire(Some("hidden".into())), BodyLockAction::None);
    // Out-of-order close: the first release must not unlock the page.
    assert_eq!(lock.release(), BodyLockAction::None);
    assert_eq!(lock.release(), BodyLockAction::Restore(Some(String::new())));
    // A release with no holder is a no-op.
    assert_eq!(lock.release(), BodyLockAction::None);
  }

  #[test]
  fn sort_dropdown_toggle_opens_and_closes_without_a_dimmer_state() {
    let state = HomeState::new(None);
    toggle_sort(state);
    assert_eq!(state.overlay.get_untracked(), HomeOverlay::Sort);
    toggle_sort(state);
    assert_eq!(state.overlay.get_untracked(), HomeOverlay::None);
  }
}
