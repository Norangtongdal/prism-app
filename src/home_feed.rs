//! Home network and guest-storage boundary; view components receive typed
//! state.
use {
  crate::{
    api, core, pagination,
    screens::home::{HomeState, saved_issue_ids},
    session,
    types::{HomeFeed, HomeViewUpdated, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
  serde_json::json,
};

const GUEST_HOME_VIEW_KEY: &str = "prism-home-viewed-at";

#[derive(Clone, Debug, PartialEq, Eq)]
struct FilterKey {
  category:           String,
  sort:               String,
  session_generation: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RequestKey {
  filter:  FilterKey,
  offset:  usize,
  refresh: u32,
}

pub fn connect(
  screen: RwSignal<Screen>,
  token: RwSignal<Option<String>>,
  category: RwSignal<String>,
  sort: RwSignal<String>,
  state: HomeState,
) {
  let last_filter = RwSignal::new(None::<FilterKey>);
  let last_request = RwSignal::new(None::<RequestKey>);
  let previous_screen = RwSignal::new(None::<Screen>);

  // The saved-issue set is session-scoped and shared by Home, Explore, Saved
  // and Briefing. It lives here, at the shell level, so every screen sees one
  // authoritative set. Invalidation happens first, so a previous account's
  // private saves are never on screen while this session loads — or if it
  // fails.
  Effect::new(move |_| {
    let credential = token.get();
    let ticket = std::cell::Cell::new(None);
    state
      .saved
      .update(|saved| ticket.set(Some(saved.begin_session())));
    let ticket = ticket.get();
    let Some(credential) = credential else {
      return;
    };
    let generation = session::generation();
    spawn_local(async move {
      if let Ok(items) = api::fetch_saved_issues(&credential).await {
        if session::generation() == generation && token.get_untracked().as_deref() == Some(credential.as_str()) {
          if let Some(ticket) = ticket {
            state
              .saved
              .update(|saved| saved.apply_snapshot(saved_issue_ids(&items.items), ticket));
          }
        }
      }
    });
  });

  Effect::new(move |_| {
    let current_screen = screen.get();
    if current_screen != Screen::Home {
      state.request_epoch.update(|epoch| {
        epoch.next();
      });
      previous_screen.set(Some(current_screen));
      return;
    }
    if state.fixture.is_some() {
      return;
    }
    let current_token = token.get();
    let current_filter = FilterKey {
      category:           category.get(),
      sort:               sort.get(),
      session_generation: current_token.as_ref().map(|_| session::generation()),
    };
    let page = state.pagination.get();
    let refresh = state.refresh.get();
    let returned_from_preferences = returns_from_preference_screen(previous_screen.get_untracked());
    previous_screen.set(Some(Screen::Home));

    let filter_changed = last_filter.get_untracked().as_ref() != Some(&current_filter);
    if filter_changed {
      last_filter.set(Some(current_filter.clone()));
      last_request.set(None);
      state.issues.set(Vec::new());
      state.new_issue_count.set(0);
      state.interests.set(Vec::new());
      state.pagination.set(pagination::Pagination::default());
      state.cursor_error.set(String::new());
      if page.offset() != 0 {
        state.loading.set(false);
        state.loading_more.set(false);
        return;
      }
    }
    if returned_from_preferences {
      state.refresh.update(|value| *value = value.wrapping_add(1));
      return;
    }

    let offset = state.pagination.with(pagination::Pagination::offset);
    let request_key = RequestKey {
      filter: current_filter.clone(),
      offset,
      refresh,
    };
    if last_request.get_untracked().as_ref() == Some(&request_key) {
      return;
    }
    last_request.set(Some(request_key));
    state.request_epoch.update(|epoch| {
      epoch.next();
    });
    let generation = state.request_epoch.get_untracked().current();
    state.error.set(String::new());
    if offset == 0 {
      state.loading.set(true);
      state.loading_more.set(false);
    } else {
      state.loading_more.set(true);
    }

    let guest_cursor = if current_token.is_none() {
      read_guest_cursor()
    } else {
      Ok(None)
    };
    if let Err(message) = &guest_cursor {
      state.cursor_error.set(message.clone());
    }
    let path = home_path(
      &current_filter.category,
      &current_filter.sort,
      offset,
      guest_cursor.as_ref().ok().copied().flatten(),
    );
    let sent_token = current_token.clone();
    spawn_local(async move {
      let response = api::request::<HomeFeed>("GET", &path, sent_token.as_deref(), None::<&()>).await;
      if !state.request_epoch.get_untracked().accepts(generation) || token.get_untracked() != sent_token {
        return;
      }
      match response {
        Ok(feed) => {
          accept_feed(feed, offset, state, sent_token).await;
        },
        Err(message) => {
          state.error.set(message);
          state.loading.set(false);
          state.loading_more.set(false);
        },
      }
    });
  });
}

/// Whether returning to Home from a screen that edits feed preferences must
/// refetch the feed. The interest basis and the personalization toggle are not
/// part of the request key, so without this the Home order would stay stale
/// after the user changes either one.
pub fn returns_from_preference_screen(previous: Option<Screen>) -> bool {
  matches!(previous, Some(Screen::Interests | Screen::Settings))
}

fn home_path(category: &str, sort: &str, offset: usize, since: Option<i64>) -> String {
  let mut path = format!(
    "/v1/home?category={}&sort={sort}&offset={offset}",
    crate::api::encode_query_component(category)
  );
  if let Some(since) = since {
    path.push_str(&format!("&since={since}"));
  }
  path
}

async fn accept_feed(feed: HomeFeed, offset: usize, state: HomeState, token: Option<String>) {
  let loaded_count = feed.items.len();
  pagination::merge_page(&mut state.issues.write(), feed.items, offset);
  state
    .pagination
    .update(|page| page.accept_page_with_more(loaded_count, feed.has_more));
  state.new_issue_count.set(feed.new_issue_count);
  state.interests.set(feed.interests);
  state.snapshot_at.set(feed.snapshot_at);
  state.error.set(String::new());
  state.loading.set(false);
  state.loading_more.set(false);

  let Some(snapshot_at) = core::committed_home_cursor(feed.snapshot_at, offset, true) else { return };
  state.cursor_error.set(String::new());
  match token {
    Some(token) => update_account_cursor(&token, snapshot_at, state).await,
    None => write_guest_cursor(snapshot_at, state),
  }
}

async fn update_account_cursor(token: &str, snapshot_at: i64, state: HomeState) {
  let payload = json!({ "snapshot_at": snapshot_at });
  match api::request::<HomeViewUpdated>("POST", "/v1/me/home-view", Some(token), Some(&payload)).await {
    Ok(_) => state.cursor_error.set(String::new()),
    Err(message) => state.cursor_error.set(message),
  }
}

fn read_guest_cursor() -> Result<Option<i64>, String> {
  let window = web_sys::window().ok_or_else(|| "기기 저장소에 연결할 수 없습니다.".to_string())?;
  let storage = window
    .local_storage()
    .map_err(|_| "기기 저장소에 연결할 수 없습니다.")?
    .ok_or_else(|| "기기 저장소를 사용할 수 없습니다.".to_string())?;
  let value = storage
    .get_item(GUEST_HOME_VIEW_KEY)
    .map_err(|_| "기기 저장 조회 시각을 읽지 못했습니다.")?;
  core::guest_home_cursor(value.as_deref()).map_err(str::to_owned)
}

fn write_guest_cursor(snapshot_at: i64, state: HomeState) {
  let result = web_sys::window()
    .ok_or_else(|| "기기 저장소에 연결할 수 없습니다.".to_string())
    .and_then(|window| {
      window
        .local_storage()
        .map_err(|_| "기기 저장소에 연결할 수 없습니다.".to_string())
    })
    .and_then(|storage| storage.ok_or_else(|| "기기 저장소를 사용할 수 없습니다.".to_string()))
    .and_then(|storage| {
      storage
        .set_item(GUEST_HOME_VIEW_KEY, &snapshot_at.to_string())
        .map_err(|_| "기기 저장 조회 시각을 저장하지 못했습니다.".to_string())
    });
  match result {
    Ok(()) => state.cursor_error.set(String::new()),
    Err(message) => state.cursor_error.set(message),
  }
}

#[cfg(test)]
mod tests {
  use {
    super::{home_path, returns_from_preference_screen},
    crate::types::Screen,
  };

  #[test]
  fn guest_cursor_is_only_added_for_guest_requests() {
    assert_eq!(
      home_path("환경", "recommended", 0, Some(123)),
      "/v1/home?category=%ED%99%98%EA%B2%BD&sort=recommended&offset=0&since=123"
    );
    assert_eq!(
      home_path("", "newest", 20, None),
      "/v1/home?category=&sort=newest&offset=20"
    );
  }

  #[test]
  fn returning_from_a_preference_screen_refreshes_the_feed() {
    // Interests changes the interest basis and Settings can toggle
    // personalization; neither is part of the feed request key, so both must
    // refetch on return.
    assert!(returns_from_preference_screen(Some(Screen::Interests)));
    assert!(returns_from_preference_screen(Some(Screen::Settings)));
    assert!(!returns_from_preference_screen(Some(Screen::Saved)));
    assert!(!returns_from_preference_screen(Some(Screen::Home)));
    assert!(!returns_from_preference_screen(None));
  }
}
