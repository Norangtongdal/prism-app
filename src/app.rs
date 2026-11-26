//! Entry composition for the Prism screen flows.
use {
  crate::{
    api, core,
    records::Records,
    screens::*,
    session,
    types::{Article, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
  wasm_bindgen::{JsCast, closure::Closure},
};

/// Screens whose in-progress draft is tracked by `comments_draft_dirty`. The
/// shell must route their exits through the leave prompt instead of discarding
/// the draft silently; the private thought editor shares this signal with
/// Comments, so a bottom-nav exit from either screen is guarded.
/// Debug activity frames skip session restore (see the startup task), so they
/// need a placeholder credential to render the signed-in activity views. The
/// fixture path never sends it: its records and step-1 options are preloaded.
#[cfg(debug_assertions)]
fn debug_activity_token() -> Option<String> {
  crate::debug::frame_from_query()
    .and_then(crate::debug::DebugFrame::activity_fixture)
    .map(|_| "debug-activity-token".to_owned())
}

#[cfg(not(debug_assertions))]
fn debug_activity_token() -> Option<String> {
  None
}

fn draft_guard_screen(screen: Screen) -> bool { matches!(screen, Screen::Comments | Screen::Thoughts) }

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
  let token = RwSignal::new(debug_activity_token());
  // Debug fixtures skip the startup identity restore, so the home frame seeds
  // the frame's sample nickname to render the Figma greeting.
  #[cfg(debug_assertions)]
  let seeded_nickname = debug_frame
    .and_then(crate::debug::DebugFrame::home_fixture)
    .map(|_| "나연".to_owned());
  #[cfg(not(debug_assertions))]
  let seeded_nickname = None;
  let nickname = RwSignal::new(seeded_nickname);
  let comments_draft_dirty = RwSignal::new(false);
  let comments_leave_destination = RwSignal::new(None::<Screen>);
  let thought_draft = RwSignal::new(None::<String>);
  let opinion_group_filter = RwSignal::new(None::<String>);
  #[cfg(debug_assertions)]
  let m01_open = RwSignal::new(
    debug_frame
      .and_then(crate::debug::DebugFrame::thought_buffer_fixture)
      .is_some(),
  );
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
  let selected_issue = RwSignal::new(None::<i64>);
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
  let last_search = RwSignal::new(None::<explore_logic::SearchKey>);
  // Event entry link (`?issue=<id>`, e.g. a conference QR code): once the
  // visitor reaches Home (after onboarding, nickname and consent when needed),
  // open that issue's briefing once. The briefing fetches by issue id without
  // a seed article, as thought records already do.
  let entry_issue = RwSignal::new(
    web_sys::window()
      .and_then(|window| window.location().search().ok())
      .and_then(|search| core::entry_issue_id(&search)),
  );
  Effect::new(move |_| {
    if screen.get() != Screen::Home {
      return;
    }
    let Some(issue_id) = entry_issue.get_untracked() else {
      return;
    };
    entry_issue.set(None);
    selected.set(None);
    selected_issue.set(Some(issue_id));
    screen.set(Screen::Briefing);
  });
  let request_navigation = move |target: Screen| {
    if draft_guard_screen(screen.get_untracked()) && comments_draft_dirty.get_untracked() {
      comments_leave_destination.set(Some(target));
    } else {
      screen.set(target);
    }
  };

  spawn_local(async move {
    #[cfg(debug_assertions)]
    if debug_frame.is_some() {
      return;
    }
    let stored_nickname = session::stored_nickname();
    let consented = session::consent_recorded();
    let device_id = match session::load_device_id().await {
      Ok(Some(id)) => Some(id),
      Ok(None) => {
        let generated = session::generate_device_id();
        if let Some(id) = generated.as_deref() {
          if let Err(message) = session::store_device_id(id).await {
            leptos::logging::warn!("device id store failed: {message}");
          }
        }
        generated
      },
      Err(message) => {
        restore_error.set(message);
        None
      },
    };
    let restored = match session::load().await {
      Ok(value) => value,
      Err(message) => {
        restore_error.set(message);
        None
      },
    };
    let restored = restored.filter(|value| !value.trim().is_empty() && value.len() <= 512);
    // No login exists: a stored nickname with no usable token re-issues the
    // anonymous session for the same device instead of asking the user to sign
    // in. A failure only costs write access, so the read-only feed still loads.
    let restored = match (restored, device_id.as_deref(), stored_nickname.as_deref()) {
      (Some(token), _, _) => Some(token),
      (None, Some(device), Some(nick)) => match api::anonymous_login(device, nick).await {
        Ok(token) => {
          if let Err(message) = session::store(&token).await {
            leptos::logging::warn!("session store failed: {message}");
          }
          Some(token)
        },
        Err(message) => {
          leptos::logging::warn!("anonymous session reissue failed: {message}");
          None
        },
      },
      _ => None,
    };
    if restored.is_some() {
      session::advance_generation();
    }
    token.set(restored.clone());
    nickname.set(stored_nickname);
    let destination = core::session_restore_screen(
      onboarded,
      nickname.get_untracked().as_deref(),
      consented,
    );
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
    articles.set(Vec::new());
    home_state.clear();
    selected.set(None);
    selected_issue.set(None);
    // The MVP has no login screen: re-issue the anonymous session for this
    // device in the background and keep the read-only feed usable meanwhile.
    spawn_local(async move {
      if let Err(message) = session::delete(Some(&expired_token)).await {
        leptos::logging::error!("session expired but keychain cleanup failed: {message}");
      }
      let (Ok(Some(device)), Some(stored)) = (session::load_device_id().await, session::stored_nickname()) else {
        return;
      };
      match api::anonymous_login(&device, &stored).await {
        Ok(fresh) => {
          if let Err(message) = session::store(&fresh).await {
            leptos::logging::warn!("session store failed: {message}");
          }
          session::advance_generation();
          token.set(Some(fresh));
        },
        Err(message) => leptos::logging::warn!("anonymous session reissue failed: {message}"),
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
    let retry = refresh.get();
    if screen_page != Screen::Search || !explore_logic::has_active_search_key(&search, &filter) {
      request_epoch.update(|epoch| {
        epoch.next();
      });
      loading.set(false);
      last_search.set(None);
      return;
    }
    let key = explore_logic::SearchKey {
      filter:  filter.clone(),
      search:  search.clone(),
      order:   order.clone(),
      refresh: retry,
    };
    // The effect is re-run by writes from its own completion and by
    // same-value signal sets; only a changed request key may issue a
    // request (home_feed::connect guards the same way).
    if !explore_logic::should_refetch(last_search.get_untracked().as_ref(), &key) {
      return;
    }
    last_search.set(Some(key));
    request_epoch.update(|epoch| {
      epoch.next();
    });
    let generation = request_epoch.get_untracked().current();
    articles.set(Vec::new());
    error.set(String::new());
    loading.set(true);
    spawn_local(async move {
      let result = api::search_articles(&filter, &search, &order, 0).await;
      if !request_epoch.get_untracked().accepts(generation) {
        return;
      }
      match result {
        Ok(data) => articles.set(data.items),
        Err(message) => {
          articles.set(Vec::new());
          error.set(message);
        },
      }
      loading.set(false);
    });
  });

  crate::home_feed::connect(screen, token, category, home_sort, home_state);

  // One logout context backs both the header control and the Settings entry, so
  // both trigger the same server revoke and share one pending/error/epoch — a
  // click on either disables both and only one revoke can be in flight.
  let logout_context = LogoutContext {
    selected,
    articles,
    recent,
    query,
    category,
    home: home_state,
    pending: RwSignal::new(false),
    error: RwSignal::new(String::new()),
    cleanup_error: RwSignal::new(String::new()),
    epoch: RwSignal::new(core::RequestEpoch::default()),
  };
  // Reset that shared request state once per session change. A per-instance
  // effect would run on every `Logout` mount (header and Settings) and clear an
  // in-flight revoke's pending/epoch, silently invalidating it.
  Effect::new(move |_| {
    let active = token.get();
    logout_context.pending.set(false);
    logout_context.error.set(String::new());
    logout_context.epoch.update(|epoch| {
      epoch.next();
    });
    // A new session started: a previous session's keychain-cleanup notice must
    // not appear here (the generation guard already stops late writes).
    if active.is_some() {
      logout_context.cleanup_error.set(String::new());
    }
  });

  // The Settings values and write slots are session-owned: a request in flight
  // while the screen unmounts still lands on these signals, and a re-visit
  // cannot start a duplicate write.
  // Spec 4-1: the three issue tabs share one issue feed. It resets whenever Home
  // is shown, so every visit from Home starts from a fresh feed.
  let shared_issues = crate::screens::issue_share::SharedIssueFeed::new();
  provide_context(shared_issues);
  Effect::new(move |_| {
    if screen.get() == Screen::Home {
      shared_issues.clear();
    }
  });
  let terms_checked = crate::screens::terms::consent_state();
  // Spec 2-1 · QA B-07: returning to Home refetches the feed so counts (comments, etc.) are current.
  Effect::new(move |_| {
    if screen.get() == Screen::Home {
      home_state.refresh.update(|value| *value = value.wrapping_add(1));
    }
  });
  // Spec 6-2: the last successful opinion map per issue survives a failed refetch.
  provide_context(crate::screens::opinion_map::SharedOpinionMap(RwSignal::new(None)));
  let settings_state = SettingsState::new(screen, token);
  Effect::new(move |_| {
    let _ = token.get();
    settings_state.begin_session();
  });

  view! {
      <main class=move || match screen.get() {
          Screen::Splash | Screen::Onboarding(_) => "container immersive",
          Screen::Nickname | Screen::Terms => "container auth-container",
          Screen::Home => "container home-shell",
          _ => "container",
      }>
          <Show when=move || !matches!(screen.get(), Screen::Splash | Screen::Onboarding(_) | Screen::Nickname | Screen::Terms | Screen::Home)>
              <header class="brand"><img src="public/brand/prism-lockup.png" class="brand-lockup" alt="Prism"/></header>
          </Show>
          {move || match screen.get() {
              Screen::Splash => view! { <Splash/> }.into_any(),
              Screen::Onboarding(step) => view! { <Onboarding screen=screen step=step/> }.into_any(),
              Screen::Nickname => view! { <Nickname screen=screen token=token nickname_signal=nickname/> }.into_any(),
              Screen::Terms => view! { <Terms screen=screen checked=terms_checked/> }.into_any(),
              Screen::Home => view! {
                  <Home context=HomeContext { screen, token, nickname, selected_article:selected, selected_issue, category, sort:home_sort,
                      interest_return_to, state:home_state }/>
              }.into_any(),
              Screen::Search => view! {
                  <Explore screen=screen articles=articles selected=selected selected_issue=selected_issue category=category recent=recent
                        query=query sort=sort loading=loading error=error refresh=refresh
                        search_epoch=request_epoch token=token home_state=home_state/>
              }.into_any(),
              Screen::Issues => view! { <Issues screen=screen/> }.into_any(),
              Screen::Briefing => view! { <Briefing screen=screen token=token selected=selected selected_issue=selected_issue thought_buffer_open=m01_open saved=home_state.saved sources_intent=home_state.sources_intent/> }.into_any(),
              Screen::Start => view! { <Start screen=screen/> }.into_any(),
              Screen::Login | Screen::Register => view! {
                  <Account screen=screen token=token restore_error=restore_error email=account_email password=account_password/>
              }.into_any(),
              Screen::Interests => view! { <Interests screen=screen token=token return_to=interest_return_to/> }.into_any(),
              Screen::Document(kind) => view! { <Document screen=screen kind=kind/> }.into_any(),
               Screen::Saved => view! { <Saved screen=screen token=token selected=selected positions=activity_scroll home_context=HomeContext { screen, token, nickname, selected_article:selected, selected_issue, category, sort:home_sort, interest_return_to, state:home_state }/> }.into_any(),
               Screen::ActivityComments => view! { <crate::screens::activity_comments::ActivityComments screen=screen token=token selected=selected selected_issue=selected_issue reply_target=activity_reply_target positions=activity_scroll/> }.into_any(),
               Screen::Comments => view! { <crate::screens::comments::Comments screen=screen token=token selected=selected draft_dirty=comments_draft_dirty leave_to=comments_leave_destination thought_draft=thought_draft cluster_filter=opinion_group_filter thought_buffer_open=m01_open initial_reply_id=activity_reply_target pending_comment_draft=pending_comment_draft saved=home_state.saved/> }.into_any(),
                Screen::OpinionMap => view! { <crate::screens::opinion_map::OpinionMap screen=screen token=token selected=selected group_filter=opinion_group_filter saved=home_state.saved/> }.into_any(),
               Screen::Thoughts => view! { <Records screen=screen token=token selected=selected selected_issue=selected_issue thoughts=true dirty=comments_draft_dirty leave_to=comments_leave_destination positions=activity_scroll/> }.into_any(),
               Screen::Settings => view! { <Settings state=settings_state nickname=nickname interest_return_to=interest_return_to logout=logout_context/> }.into_any(),
              Screen::Notifications => view! { <Mock screen=screen title="알림"/> }.into_any(),
              Screen::Rewards => view! { <Mock screen=screen title="보상"/> }.into_any(),
          }}
          <crate::screens::thought_buffer::ThoughtBuffer open=m01_open token=token selected=selected selected_issue=selected_issue screen=screen
              comment_draft=pending_comment_draft saved_notice=m01_saved_notice/>
          {move || if !matches!(screen.get(), Screen::Splash | Screen::Onboarding(_) | Screen::Nickname | Screen::Terms) {
              view! {
                  <crate::components::bottom_nav::BottomNav
                      screen=screen
                      on_navigate=Callback::new(move |target: Screen| {
                          if target == Screen::Home { query.set(String::new()); }
                          request_navigation(target);
                      })/>
              }.into_any()
          } else { view! { <span></span> }.into_any() }}
      </main>
  }
}

#[cfg(test)]
mod tests {
  use {super::draft_guard_screen, crate::types::Screen};

  #[test]
  fn draft_exits_are_guarded_on_comments_and_thoughts() {
    assert!(draft_guard_screen(Screen::Comments));
    assert!(draft_guard_screen(Screen::Thoughts));
    // Screens without a shared draft signal navigate directly.
    assert!(!draft_guard_screen(Screen::Home));
    assert!(!draft_guard_screen(Screen::Saved));
    assert!(!draft_guard_screen(Screen::ActivityComments));
  }
}
