//! Normal-app behaviour events (demo web `logEvent`): batched at eight, flushed
//! every eight seconds and when the app is hidden or leaves a screen. The API
//! resolves the numeric article key to its issue for the operator funnel.
use {
  crate::{types::{AppEvent, Screen}},
  leptos::{prelude::*, task::spawn_local},
  std::{cell::RefCell, rc::Rc},
  wasm_bindgen::{JsCast, closure::Closure, prelude::wasm_bindgen},
};

thread_local! {
  static QUEUE: RefCell<Vec<AppEvent>> = const { RefCell::new(Vec::new()) };
  static ARTICLE: RefCell<Option<i64>> = const { RefCell::new(None) };
  static FLUSHING: RefCell<bool> = const { RefCell::new(false) };
}

/// The issue/article the current screen shows; stamped on each event. The API
/// accepts the numeric article id and maps it to the owning issue.
pub fn set_article(article: Option<i64>) {
  ARTICLE.with(|slot| *slot.borrow_mut() = article);
}

fn step_of(screen: Screen) -> &'static str {
  match screen {
    Screen::Home => "home",
    Screen::Briefing => "briefing",
    Screen::Comments => "comment",
    Screen::OpinionMap => "map",
    Screen::Saved => "activity",
    Screen::ActivityComments | Screen::Thoughts => "activity",
    Screen::Settings => "settings",
    Screen::Search => "search",
    _ => "app",
  }
}

fn article_key() -> String {
  ARTICLE.with(|slot| slot.borrow().map(|id| id.to_string()).unwrap_or_default())
}

/// Queue one event. The demo caps the value at 200 characters; the API caps the
/// same way server-side.
pub fn log(screen: Screen, action: &str, value: impl AsRef<str>) {
  let event = AppEvent {
    article: article_key(),
    step: step_of(screen).to_owned(),
    action: action.to_owned(),
    value: value.as_ref().chars().take(200).collect(),
  };
  let flush_now = QUEUE.with(|queue| {
    let mut queue = queue.borrow_mut();
    queue.push(event);
    queue.len() >= 8
  });
  if flush_now {
    flush_current();
  }
}

/// Sends the queued events if a token is available. Failures drop the batch,
/// like the demo's `keepalive` fetch.
pub fn flush_current() {
  if FLUSHING.with(|flag| *flag.borrow()) {
    return;
  }
  let token = current_token();
  let events = QUEUE.with(|queue| std::mem::take(&mut *queue.borrow_mut()));
  if events.is_empty() {
    return;
  }
  let Some(token) = token else {
    // Signed out: keep the queue bounded instead of growing for the session.
    return;
  };
  FLUSHING.with(|flag| *flag.borrow_mut() = true);
  spawn_local(async move {
    if crate::api::post_events(&events, &token).await.is_err() {
      leptos::logging::warn!("event flush failed");
    }
    FLUSHING.with(|flag| *flag.borrow_mut() = false);
  });
}

thread_local! {
  static TOKEN: RefCell<Option<String>> = const { RefCell::new(None) };
}
fn current_token() -> Option<String> { TOKEN.with(|slot| slot.borrow().clone()) }

#[wasm_bindgen(inline_js = r#"
export function onHidden(callback) {
  document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden') callback(); });
}
"#)]
extern "C" {
  fn onHidden(callback: &js_sys::Function);
}

/// Starts the eight-second flush, the hidden-tab flush and the token mirror.
/// Called once from the app shell.
pub fn start(token: RwSignal<Option<String>>) {
  if let Some(window) = web_sys::window() {
    let token_signal = token;
    let flush_loop = Closure::<dyn FnMut()>::new(move || {
      TOKEN.with(|slot| *slot.borrow_mut() = token_signal.get_untracked());
      flush_current();
    });
    let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(flush_loop.as_ref().unchecked_ref(), 8000);
    flush_loop.forget();
  }
  let hidden = Closure::<dyn FnMut()>::new(flush_current);
  onHidden(hidden.as_ref().unchecked_ref());
  hidden.forget();
  let _ = Rc::new(());
}
