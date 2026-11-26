//! Home feed state presentations from Figma frames 35:3640, 35:3879, 35:3933,
//! and 35:4139.
use {
  super::{home::HomeContext, home_issue::HomeIssueCard, states::SectionError},
  crate::types::Issue,
  leptos::prelude::*,
};

#[component]
pub fn HomeFeedBody(context: HomeContext) -> impl IntoView {
  let next_page = move |_| {
    context.state.pagination.update(|page| {
      page.next_page();
    });
  };
  let save_error = RwSignal::new(String::new());

  // Issue-unit save/unsave. The shared helper owns one per-issue override per
  // request and reconciles from the authoritative response, so overlapping
  // requests cannot clobber each other. The saved set itself is loaded once per
  // session at the shell level (`home_feed::connect`), shared by every screen.
  let toggle_save = move |issue: Issue, save: bool| {
    save_error.set(String::new());
    super::home::spawn_issue_save(
      context.state.saved,
      context.token,
      context.screen,
      issue.id,
      save,
      Callback::new(move |message| save_error.set(message)),
    );
  };

  view! {
      <div class="home-filters" role="group" aria-label="이슈 피드 필터">
          <button type="button" class="filter-trigger primary" aria-haspopup="dialog"
              aria-expanded=move || (context.state.overlay.get() == super::home::HomeOverlay::Category).to_string()
              on:click=move |_| context.state.overlay.set(super::home::HomeOverlay::Category)>
              <span>"분야별 이슈: "{move || super::explore::category_filter_label(&context.category.get())}</span>
              <img src="public/brand/icons/chevron-down.svg" alt=""/>
          </button>
      </div>
      <super::home_sheet::CategorySheet context=context all_categories=true/>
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
              let saved = context.state.saved.with(|state| state.is_saved(issue_id));
              let pending = Signal::derive(move || context.state.saved.with(|state| state.is_pending(issue_id)));
              let for_save = issue.clone();
              let for_unsave = issue.clone();
              view! { <HomeIssueCard context=context issue
                  is_saved=saved
                  pending=pending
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
              } else if crate::pagination::may_auto_load(can_load_more, !error.is_empty()) {
                  // MVP B: the next page loads automatically when the sentinel
                  // scrolls into view. After a failed page the sentinel is not
                  // mounted; the '다시 시도' control above retries that offset.
                  view! { <InfiniteScroll on_reach=Callback::new(move |()| next_page(()))/> }.into_any()
              } else if !can_load_more {
                  view! { <p class="home-end-of-feed" role="status">"마지막 이슈입니다."</p> }.into_any()
              } else {
                  ().into_any()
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

/// Auto-load trigger for the MVP infinite feed. An IntersectionObserver on a
/// zero-height sentinel requests the next page when it scrolls into view; the
/// observer and its callback are owned by the component and disconnected on
/// cleanup so remounts never accumulate observers.
#[component]
fn InfiniteScroll(on_reach: Callback<()>) -> impl IntoView {
  let sentinel = NodeRef::<leptos::html::Div>::new();
  let observer_slot = StoredValue::new_local(None::<web_sys::IntersectionObserver>);
  let handler_slot = StoredValue::new_local(None::<
    wasm_bindgen::closure::Closure<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>,
  >);
  Effect::new(move |_| {
    use wasm_bindgen::JsCast;
    let Some(node) = sentinel.get() else { return };
    let handler = wasm_bindgen::closure::Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new(
      move |entries: js_sys::Array, _observer: web_sys::IntersectionObserver| {
        let reached = entries.iter().any(|entry| {
          entry
            .dyn_into::<web_sys::IntersectionObserverEntry>()
            .map(|entry| entry.is_intersecting())
            .unwrap_or(false)
        });
        if reached {
          on_reach.run(());
        }
      },
    );
    let Ok(observer) = web_sys::IntersectionObserver::new(handler.as_ref().unchecked_ref()) else {
      return;
    };
    observer.observe(node.unchecked_ref());
    observer_slot.set_value(Some(observer));
    handler_slot.set_value(Some(handler));
  });
  on_cleanup(move || {
    if let Some(observer) = observer_slot.get_value() {
      observer.disconnect();
    }
    handler_slot.set_value(None);
  });
  view! {
      <div class="home-load-more-sentinel" node_ref=sentinel aria-hidden="true"></div>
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
      <p role="status">"이슈 목록을 불러오고 있어요."</p>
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
