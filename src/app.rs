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
  wasm_bindgen::{JsCast, closure::Closure, prelude::wasm_bindgen},
};

#[wasm_bindgen(inline_js = r#"
export function routeIndex() { return Number.isSafeInteger(history.state?.prismIndex) ? history.state.prismIndex : 0; }
export function writeRoute(path, index, replace) {
  history[replace ? 'replaceState' : 'pushState']({prismIndex:index}, '', path);
}
export function undoRoute(delta) { history.go(delta); }
function guardUnload(event) { event.preventDefault(); event.returnValue = ''; }
export function guardDraft(dirty) {
  if (dirty) window.addEventListener('beforeunload', guardUnload);
  else window.removeEventListener('beforeunload', guardUnload);
}
export async function sendIssue(path, share) {
  const origin = window.__TAURI_INTERNALS__ || window.__TAURI__ || !['https:', 'http:'].includes(location.protocol)
    || location.hostname === 'tauri.localhost' ? 'https://wprism.bdev.io' : location.origin;
  const url = origin + path;
  if (share && typeof navigator.share === 'function') {
    try { await navigator.share({url}); return '공유를 마쳤어요.'; }
    catch (error) { if (error.name === 'AbortError') return ''; }
  }
  if (navigator.clipboard) {
    try { await navigator.clipboard.writeText(url); return '이슈 주소를 복사했어요.'; }
    catch (_) { /* Let the reader copy manually when the webview denies clipboard access. */ }
  }
  return url;
}
"#)]
extern "C" {
  #[wasm_bindgen(js_name = routeIndex)]
  fn route_index() -> i32;
  #[wasm_bindgen(catch, js_name = writeRoute)]
  fn write_route(path: &str, index: i32, replace: bool) -> Result<(), wasm_bindgen::JsValue>;
  #[wasm_bindgen(js_name = undoRoute)]
  fn undo_route(delta: i32);
  #[wasm_bindgen(js_name = guardDraft)]
  fn guard_draft(dirty: bool);
  #[wasm_bindgen(catch, js_name = sendIssue)]
  async fn send_issue(path: String, share: bool) -> Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>;
}

/// Comments and the map consume an article anchor. Resolve it from the issue
/// itself, not the first page of today's feed and never from the numeric issue id.
#[component]
fn IssueTabEntry(id: i64, selected: RwSignal<Option<Article>>, screen: RwSignal<Screen>) -> impl IntoView {
  let shared = issue_share::SharedIssueFeed::from_context();
  let retry = RwSignal::new(0u32);
  let failure = RwSignal::new(None::<(&'static str, bool)>);
  Effect::new(move |_| {
    let run = retry.get();
    failure.set(None);
    spawn_local(async move {
      let result = api::fetch_issue_detailed(id, None).await;
      if retry.try_get_untracked() != Some(run) {
        return;
      }
      match result {
        Ok(issue) if issue.id == id && !issue.articles.is_empty() => {
          let anchor = issue.articles[0].clone();
          shared.0.set(Some(vec![issue]));
          selected.set(Some(anchor));
        },
        Ok(issue) if issue.id == id => failure.set(Some(("이 탭에 연결된 기사가 없어요.", false))),
        Ok(_) => failure.set(Some(("요청한 이슈와 다른 응답을 받았어요.", true))),
        Err(error) if matches!(error.status, 401 | 403 | 404) => failure.set(Some(("이 이슈를 찾거나 열 수 없어요.", false))),
        Err(_) => failure.set(Some(("이슈를 불러오지 못했어요.", true))),
      }
    });
  });
  view! {
    <p role="status">{move || failure.get().map_or("이슈를 불러오는 중이에요.", |(message, _)| message)}</p>
    <Show when=move || failure.get().is_some_and(|(_, can_retry)| can_retry)>
      <button type="button" on:click=move |_| retry.update(|n| *n = n.wrapping_add(1))>"다시 시도"</button>
    </Show>
    <button type="button" on:click=move |_| screen.set(Screen::Home)>"목록으로"</button>
  }
}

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
  let shared_issues = issue_share::SharedIssueFeed::new();
  provide_context(shared_issues);
  let current_address = || web_sys::window()
      .and_then(|window| window.location().search().ok())
      .and_then(|search| core::IssueAddress::parse(&search));
  let open_address = move |address: core::IssueAddress| {
    selected.set(None);
    selected_issue.set(Some(address.id));
    pending_comment_draft.set(None);
    thought_draft.set(None);
    opinion_group_filter.set(None);
    activity_reply_target.set(None);
    m01_open.set(false);
    screen.set(address.tab);
  };
  let address = Memo::new(move |_| {
    let page = screen.get();
    let id = selected_issue.get().or_else(|| {
      let article = selected.with(|value| value.as_ref().map(|item| item.id))?;
      shared_issues.0.with(|feed| home::issue_id_for_article(feed.as_deref()?, article))
    })?;
    core::IssueAddress::new(id, page)
  });
  let started = RwSignal::new(false);
  let index = RwSignal::new(route_index());
  let last_address = RwSignal::new(None::<core::IssueAddress>);
  let root_pages = StoredValue::new(std::collections::HashMap::<i32, Screen>::new());
  let share_notice = RwSignal::new(String::new());
  let manual_copy = RwSignal::new(None::<String>);
  Effect::new(move |_| {
    let page = screen.get();
    let route = address.get();
    #[cfg(debug_assertions)]
    if debug_frame.is_some() {
      return;
    }
    if !started.get_untracked() {
      if page != Screen::Home { return; }
      started.set(true);
      if let Some(initial) = current_address() {
        last_address.set(Some(initial));
        if write_route(&initial.path(), index.get_untracked(), true).is_err() {
          leptos::logging::warn!("Could not normalize issue address");
        }
        open_address(initial);
        return;
      }
    }
    if page == Screen::ActivityComments && selected_issue.get_untracked().is_some() {
      // The activity reply opener carries an article, not necessarily the last viewed issue.
      selected_issue.set(None);
    }
    let changed = last_address.get_untracked() != route;
    let next = index.get_untracked() + i32::from(changed);
    if changed {
      let path = route.map_or_else(|| "/".to_owned(), core::IssueAddress::path);
      if write_route(&path, next, false).is_err() {
        leptos::logging::warn!("Could not update issue address");
        return;
      }
      index.set(next);
      last_address.set(route);
      share_notice.set(String::new());
      manual_copy.set(None);
    }
    if route.is_none() && !matches!(page, Screen::Briefing | Screen::Comments | Screen::OpinionMap) {
      root_pages.update_value(|pages| { pages.insert(next, page); });
    }
  });
  Effect::new(move |_| guard_draft((draft_guard_screen(screen.get()) && comments_draft_dirty.get()) || m01_open.get()));
  let pop = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
    if !started.get_untracked() || matches!(screen.get_untracked(), Screen::Splash | Screen::Onboarding(_) | Screen::Terms | Screen::Nickname) {
      return;
    }
    let next = route_index();
    let previous = index.get_untracked();
    if previous == next && last_address.get_untracked() == current_address() { return; }
    let leaving_draft = (draft_guard_screen(screen.get_untracked()) && comments_draft_dirty.get_untracked())
      || m01_open.get_untracked();
    if leaving_draft && !web_sys::window().is_some_and(|window| {
      window.confirm_with_message("작성 중인 내용을 저장하지 않고 이동할까요?").unwrap_or(false)
    }) {
      undo_route(previous - next);
      return;
    }
    comments_leave_destination.set(None);
    comments_draft_dirty.set(false);
    m01_open.set(false);
    share_notice.set(String::new());
    manual_copy.set(None);
    let route = current_address();
    index.set(next);
    last_address.set(route);
    if let Some(target) = route {
      open_address(target);
    } else {
      screen.set(root_pages.with_value(|pages| pages.get(&next).copied()).unwrap_or(Screen::Home));
    }
  });
  if let Some(window) = web_sys::window() {
    if window.add_event_listener_with_callback("popstate", pop.as_ref().unchecked_ref()).is_ok() {
      pop.forget();
    }
  }
  let share_link = move |share: bool| {
    if let Some(target) = address.get_untracked() {
      spawn_local(async move {
        let result = send_issue(target.path(), share).await;
        if address.get_untracked() == Some(target) {
          share_notice.set(match result {
            Ok(message) => match message.as_string() {
              Some(url) if url.starts_with("https://") || url.starts_with("http://") => {
                manual_copy.set(Some(url));
                "아래 주소를 선택해 복사하세요.".to_owned()
              },
              Some(notice) => notice,
              None => "이슈 주소를 공유하지 못했어요.".to_owned(),
            },
            Err(_) => "이슈 주소를 공유하지 못했어요.".to_owned(),
          });
        }
      });
    }
  };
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
          <Show when=move || address.get().is_some()>
              <div class="issue-address-actions" aria-label="이슈 주소" role="group">
                  <button type="button" on:click=move |_| share_link(true)>"이슈 공유"</button>
                  <button type="button" on:click=move |_| share_link(false)>"주소 복사"</button>
                  <span role="status">{move || share_notice.get()}</span>
                  {move || manual_copy.get().map(|url| view! { <input aria-label="복사할 이슈 주소" readonly value=url/> })}
              </div>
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
              Screen::Comments | Screen::OpinionMap if selected.with(|article| article.is_none()) && selected_issue.get().is_some() => {
                  let id = selected_issue.get_untracked().expect("issue route matched a selected id");
                  view! { <IssueTabEntry id=id selected=selected screen=screen/> }.into_any()
              },
              Screen::Start => view! { <Start screen=screen/> }.into_any(),
              Screen::Login | Screen::Register => view! {
                  <Account screen=screen token=token restore_error=restore_error email=account_email password=account_password/>
              }.into_any(),
              Screen::Interests => view! { <Interests screen=screen token=token return_to=interest_return_to/> }.into_any(),
              Screen::Document(kind) => view! { <Document screen=screen kind=kind/> }.into_any(),
               Screen::Saved => view! { <Saved screen=screen token=token selected=selected positions=activity_scroll home_context=HomeContext { screen, token, nickname, selected_article:selected, selected_issue, category, sort:home_sort, interest_return_to, state:home_state }/> }.into_any(),
               Screen::ActivityComments => view! { <crate::screens::activity_comments::ActivityComments screen=screen token=token selected=selected selected_issue=selected_issue reply_target=activity_reply_target positions=activity_scroll/> }.into_any(),
               Screen::Comments => view! { <crate::screens::comments::Comments screen=screen token=token selected=selected selected_issue=selected_issue draft_dirty=comments_draft_dirty leave_to=comments_leave_destination thought_draft=thought_draft cluster_filter=opinion_group_filter thought_buffer_open=m01_open initial_reply_id=activity_reply_target pending_comment_draft=pending_comment_draft saved=home_state.saved/> }.into_any(),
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
