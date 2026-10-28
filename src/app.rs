//! Entry composition for the Prism screen flows.
use {
  crate::{
    api, core,
    pagination::{self, Pagination},
    records::Records,
    screens::*,
    session,
    types::{Article, Items, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
  wasm_bindgen::{JsCast, closure::Closure},
};

#[component]
pub fn App() -> impl IntoView {
  let onboarded_marker = web_sys::window()
    .and_then(|w| w.local_storage().ok().flatten())
    .and_then(|storage| storage.get_item(onboarding::ONBOARDED_KEY).ok().flatten());
  let onboarded = core::onboarding_complete(onboarded_marker.as_deref());
  #[cfg(debug_assertions)]
  let debug_frame = crate::debug::frame_from_query();
  #[cfg(debug_assertions)]
  let home_fixture = debug_frame.and_then(crate::debug::DebugFrame::home_fixture);
  #[cfg(not(debug_assertions))]
  let home_fixture = None;
  #[cfg(debug_assertions)]
  let search_fixture = debug_frame.and_then(crate::debug::DebugFrame::search_fixture);
  #[cfg(debug_assertions)]
  let initial_home_category = debug_frame
    .and_then(crate::debug::DebugFrame::home_category)
    .unwrap_or("")
    .to_owned();
  #[cfg(not(debug_assertions))]
  let initial_home_category = String::new();
  #[cfg(debug_assertions)]
  let screen = RwSignal::new(debug_frame.map_or(Screen::Splash, crate::debug::DebugFrame::screen));
  #[cfg(not(debug_assertions))]
  let screen = RwSignal::new(Screen::Splash);
  let token = RwSignal::new(None::<String>);
  let comments_login_return = RwSignal::new(None::<Screen>);
  let comments_draft_dirty = RwSignal::new(false);
  let comments_leave_destination = RwSignal::new(None::<Screen>);
  let thought_draft = RwSignal::new(None::<String>);
  let opinion_group_filter = RwSignal::new(None::<String>);
  #[cfg(debug_assertions)]
  let m01_open = RwSignal::new(debug_frame.and_then(crate::debug::DebugFrame::thought_buffer_fixture).is_some());
  #[cfg(not(debug_assertions))]
  let m01_open = RwSignal::new(false);
  let m01_saved_notice = RwSignal::new(false);
  let pending_comment_draft = RwSignal::new(None::<String>);
  let activity_reply_target = RwSignal::new(None::<i64>);
  let activity_scroll = RwSignal::new([0_i32; 3]);
  let account_email = RwSignal::new(String::new());
  let account_password = RwSignal::new(String::new());
  let articles = RwSignal::new(Vec::<Article>::new());
  let selected = RwSignal::new(None::<Article>);
  let category = RwSignal::new(String::new());
  category.set(initial_home_category);
  let query = RwSignal::new(String::new());
  let recent = RwSignal::new(Vec::<String>::new());
  let sort = RwSignal::new(String::from("newest"));
  let home_sort = RwSignal::new(String::from("recommended"));
  let home_state = HomeState::new(home_fixture);
  let interest_return_to = RwSignal::new(Screen::Terms);
  let loading = RwSignal::new(false);
  let error = RwSignal::new(String::new());
  let restore_error = RwSignal::new(String::new());
  let refresh = RwSignal::new(0_u32);
  let request_epoch = RwSignal::new(core::RequestEpoch::default());
  let offset = RwSignal::new(Pagination::default());
  let previous_feed = RwSignal::new(None::<(Screen, String, String, String)>);
  let request_navigation = move |target: Screen| {
    if screen.get_untracked() == Screen::Comments && comments_draft_dirty.get_untracked() {
      comments_leave_destination.set(Some(target));
    } else { screen.set(target); }
  };

  Effect::new(move |_| {
    if token.get().is_some() && !matches!(screen.get(), Screen::Login | Screen::Register) {
      if let Some(destination) = comments_login_return.get() {
        comments_login_return.set(None);
        screen.set(destination);
      }
    }
  });

  spawn_local(async move {
    #[cfg(debug_assertions)]
    if debug_frame.is_some() {
      return;
    }
    let restored = match session::load().await {
      Ok(value) => value,
      Err(message) => {
        restore_error.set(message);
        None
      },
    };
    let restored = restored.filter(|value| !value.trim().is_empty() && value.len() <= 512);
    if restored.is_some() {
      session::advance_generation();
    }
    token.set(restored.clone());
    let destination = core::session_restore_screen(onboarded, restored.as_deref());
    if let Some(window) = web_sys::window() {
      let callback = Closure::once(move || screen.set(destination));
      if window
        .set_timeout_with_callback_and_timeout_and_arguments_0(callback.as_ref().unchecked_ref(), 1200)
        .is_ok()
      {
        callback.forget();
      } else {
        screen.set(destination);
      }
    } else {
      screen.set(destination);
    }
  });

  session::register_expiry_handler(move |generation, request_token| {
    let active_token = token.get_untracked();
    if generation != session::generation() || active_token.as_deref() != Some(request_token.as_str()) {
      return;
    }
    let Some(expired_token) = active_token else {
      return;
    };
    session::advance_generation();
    token.set(None);
    screen.set(Screen::Login);
    articles.set(Vec::new());
    home_state.clear();
    selected.set(None);
    offset.set(Pagination::default());
    spawn_local(async move {
      if let Err(message) = session::delete(Some(&expired_token)).await {
        leptos::logging::error!("session expired but keychain cleanup failed: {message}");
      }
    });
  });

  Effect::new(move |_| {
    #[cfg(debug_assertions)]
    if search_fixture.is_some() && screen.get() == Screen::Search {
      loading.set(false);
      return;
    }
    let screen_page = screen.get();
    let filter = category.get();
    let search = query.get();
    let order = sort.get();
    let page_state = offset.get();
    let _generation = refresh.get();
    request_epoch.update(|epoch| {
      epoch.next();
    });
    let generation = request_epoch.get_untracked().current();
    if screen_page != Screen::Search || (search.is_empty() && filter.is_empty()) {
      loading.set(false);
      return;
    }
    let key = (screen_page, filter.clone(), search.clone(), order.clone());
    if previous_feed.get_untracked().as_ref() != Some(&key) {
      previous_feed.set(Some(key));
      articles.set(Vec::new());
      if page_state.offset() != 0 {
        offset.set(Pagination::default());
        loading.set(false);
        return;
      }
      offset.set(Pagination::default());
    }
    loading.set(true);
    error.set(String::new());
    let path = format!(
      "/v1/articles?category={}&q={}&sort={}&offset={}",
      js_sys::encode_uri_component(&filter),
      js_sys::encode_uri_component(&search),
      order,
      page_state.offset()
    );
    spawn_local(async move {
      let result = api::request::<Items<Article>>("GET", &path, None, None::<&()>).await;
      if !request_epoch.get_untracked().accepts(generation) {
        return;
      }
      match result {
        Ok(data) => {
          let count = data.items.len();
          pagination::merge_page(&mut *articles.write(), data.items, page_state.offset());
          offset.update(|state| state.accept_page(count));
        },
        Err(message) => {
          if page_state.offset() == 0 {
            articles.set(Vec::new());
          }
          error.set(message);
        },
      }
      loading.set(false);
    });
  });

  crate::home_feed::connect(screen, token, category, home_sort, home_state);

  view! {
      <main class=move || match screen.get() {
          Screen::Splash | Screen::Onboarding(_) => "container immersive",
          Screen::Start | Screen::Login | Screen::Register | Screen::Terms | Screen::Interests => "container auth-container",
          Screen::Home => "container home-shell",
          _ => "container",
      }>
          <Show when=move || !matches!(screen.get(), Screen::Splash | Screen::Onboarding(_) | Screen::Start | Screen::Login | Screen::Register | Screen::Terms | Screen::Interests | Screen::Home)>
              <header class="brand"><img src="public/brand/prism-lockup.png" class="brand-lockup" alt="Prism"/>
                  <Logout screen=screen token=token context=LogoutContext {
                      selected, articles, recent, query, category, home:home_state
                  }/>
              </header>
          </Show>
          {move || match screen.get() {
              Screen::Splash => view! { <Splash/> }.into_any(),
              Screen::Onboarding(step) => view! { <Onboarding screen=screen step=step/> }.into_any(),
              Screen::Start => view! { <Start screen=screen/> }.into_any(),
              Screen::Home => view! {
                  <Home context=HomeContext { screen, token, selected_article:selected, category, sort:home_sort,
                      interest_return_to, state:home_state }/>
              }.into_any(),
              Screen::Search => view! {
                  <Explore screen=screen articles=articles selected=selected category=category recent=recent
                        query=query sort=sort loading=loading error=error refresh=refresh/>
              }.into_any(),
              Screen::Issues => view! { <Issues screen=screen/> }.into_any(),
              Screen::Briefing => view! { <Briefing screen=screen token=token selected=selected thought_buffer_open=m01_open/> }.into_any(),
              Screen::Login | Screen::Register => view! {
                  <Account screen=screen token=token restore_error=restore_error email=account_email password=account_password/>
              }.into_any(),
              Screen::Terms => view! { <Terms screen=screen/> }.into_any(),
              Screen::Interests => view! { <Interests screen=screen token=token return_to=interest_return_to/> }.into_any(),
               Screen::Saved => view! { <Saved screen=screen token=token selected=selected positions=activity_scroll home_context=HomeContext { screen, token, selected_article:selected, category, sort:home_sort, interest_return_to, state:home_state }/> }.into_any(),
               Screen::ActivityComments => view! { <crate::screens::activity_comments::ActivityComments screen=screen token=token selected=selected reply_target=activity_reply_target positions=activity_scroll/> }.into_any(),
              Screen::Comments => view! { <crate::screens::comments::Comments screen=screen token=token selected=selected login_return_to=comments_login_return draft_dirty=comments_draft_dirty leave_to=comments_leave_destination thought_draft=thought_draft cluster_filter=opinion_group_filter thought_buffer_open=m01_open initial_reply_id=activity_reply_target pending_comment_draft=pending_comment_draft/> }.into_any(),
               Screen::OpinionMap => view! { <crate::screens::opinion_map::OpinionMap screen=screen token=token selected=selected group_filter=opinion_group_filter/> }.into_any(),
               Screen::Thoughts => view! { <Records screen=screen token=token selected=selected thoughts=true dirty=comments_draft_dirty leave_to=comments_leave_destination positions=activity_scroll/> }.into_any(),
              Screen::Notifications => view! { <Mock screen=screen title="알림"/> }.into_any(),
              Screen::Rewards => view! { <Mock screen=screen title="보상"/> }.into_any(),
           }}
           <crate::screens::thought_buffer::ThoughtBuffer open=m01_open token=token selected=selected screen=screen
               comment_draft=pending_comment_draft saved_notice=m01_saved_notice/>
           {move || if !matches!(screen.get(), Screen::Splash | Screen::Onboarding(_) | Screen::Start | Screen::Login | Screen::Register | Screen::Terms | Screen::Interests | Screen::Home) {
              view! { <nav class="tab-bar" aria-label="주요 메뉴">
                  <button on:click=move |_| { query.set(String::new()); request_navigation(Screen::Home); }>"홈"</button>
                  <button on:click=move |_| request_navigation(Screen::Search)>"탐색"</button>
                  <button on:click=move |_| request_navigation(core::require_account(token.get().is_some(), Screen::Saved))>"저장"</button>
                  <button on:click=move |_| request_navigation(core::require_account(token.get().is_some(), Screen::Thoughts))>"기록"</button>
              </nav> }.into_any()
          } else { view! { <span></span> }.into_any() }}
      </main>
  }
}
