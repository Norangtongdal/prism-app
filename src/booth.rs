//! Booth mode (DEC-261202-booth-mode): `?issue=<id>&booth=1` turns the app into
//! the event booth's linear experience for one issue — 스플래시 → 닉네임 → 동의 →
//! 미션 → 브리핑 → 내 생각 정리 → 댓글 → 의견 지도 → 1분 설문, then the app's
//! Home. It reuses the anonymous identity, issue, comment, map and v2 thought
//! contracts; only the survey and behaviour-event logging use booth API routes.
//! There is no gift step.
pub mod content;
pub mod flow;
mod issue;
mod screens;
mod thought;
mod ui;

use {
  crate::{
    api,
    api::BoothEvent,
    session,
    types::{Comment, CommentSort, Issue, OpinionMapResponse},
  },
  leptos::{prelude::*, task::spawn_local},
  serde::{Deserialize, Serialize},
  std::collections::BTreeMap,
  wasm_bindgen::{JsCast, closure::Closure},
};

/// `?issue=<id>&booth=1` (also `booth=true`); any other value keeps the normal app.
pub fn booth_issue_id(search: &str) -> Option<i64> {
  let on = search
    .trim_start_matches('?')
    .split('&')
    .any(|pair| matches!(pair, "booth=1" | "booth=true"));
  if on { crate::core::entry_issue_id(search) } else { None }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Step {
  #[default]
  Splash,
  Nickname,
  Consent,
  Mission,
  Briefing,
  Thought,
  Comment,
  Map,
  Survey,
}

impl Step {
  /// 1–5 in the STEP bar.
  pub fn number(self) -> u8 {
    match self {
      Self::Briefing => 1,
      Self::Thought => 2,
      Self::Comment => 3,
      Self::Map => 4,
      Self::Survey => 5,
      _ => 0,
    }
  }

  fn token(self) -> &'static str {
    match self {
      Self::Splash => "splash",
      Self::Nickname => "nickname",
      Self::Consent => "consent",
      Self::Mission => "mission",
      Self::Briefing => "briefing",
      Self::Thought => "thought",
      Self::Comment => "comment",
      Self::Map => "map",
      Self::Survey => "survey",
    }
  }

  fn needs_identity(self) -> bool { !matches!(self, Self::Splash | Self::Nickname | Self::Consent) }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct ThoughtState {
  /// 1, 2, 3, then 4 = 완료 초안.
  pub stage:         u8,
  pub answers:       flow::Answers,
  pub other_open:    bool,
  pub draft:         String,
  pub draft_initial: String,
  pub draft_source:  String,
  /// `comment_draft`, `private` or `skipped` once the sheet is finished.
  pub saved:         Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Composer {
  pub text:       String,
  pub from_draft: bool,
  pub draft_text: String,
  pub banner:     bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct SurveyState {
  pub page:      u8,
  pub likert:    BTreeMap<String, u8>,
  pub choice:    BTreeMap<String, String>,
  pub q10_other: String,
  pub q11:       String,
}

/// Per-device booth progress, kept across reloads (`prism-booth-v1-<issue>`).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Saved {
  pub step:      Option<Step>,
  pub max_step:  u8,
  pub consented: bool,
  pub br_chip:   usize,
  pub tips:      Vec<String>,
  pub th:        ThoughtState,
  pub composer:  Composer,
  pub sv:        SurveyState,
}

fn storage_key(issue_id: i64) -> String { format!("prism-booth-v1-{issue_id}") }

fn storage() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok().flatten() }

fn load_saved(issue_id: i64) -> Saved {
  storage()
    .and_then(|s| s.get_item(&storage_key(issue_id)).ok().flatten())
    .and_then(|raw| serde_json::from_str::<Saved>(&raw).ok())
    .unwrap_or_default()
}

fn store_saved(issue_id: i64, saved: &Saved) {
  if let (Some(s), Ok(raw)) = (storage(), serde_json::to_string(saved)) {
    let _ = s.set_item(&storage_key(issue_id), &raw);
  }
}

/// One-shot timer; the callback runs once after `ms`.
pub fn later(ms: i32, f: impl FnOnce() + 'static) {
  let Some(window) = web_sys::window() else { return };
  let callback = Closure::once(f);
  if window
    .set_timeout_with_callback_and_timeout_and_arguments_0(callback.as_ref().unchecked_ref(), ms)
    .is_ok()
  {
    callback.forget();
  }
}

pub fn scroll_top() {
  if let Some(window) = web_sys::window() {
    window.scroll_to_with_x_and_y(0.0, 0.0);
  }
}

/// Retries the issue load (briefing error state).
#[derive(Clone, Copy)]
pub struct ReloadIssue(pub Callback<()>);

/// Leaves booth mode for the app's Home: the booth already stored the nickname,
/// session and consent, so only the onboarding marker is added before the
/// plain app loads.
pub fn leave_to_home() {
  if let Some(s) = storage() {
    let _ = s.set_item(crate::screens::onboarding::ONBOARDED_KEY, "yes");
  }
  if let Some(window) = web_sys::window() {
    let _ = window.location().replace("/");
  }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sheet {
  Sources,
  ConsentText(usize),
  CommentMenu(Comment),
  CommentEdit(Comment),
  CommentDelete(Comment),
  Group(String),
}

/// Shared booth state, provided as context to every booth view.
#[derive(Clone, Copy)]
pub struct Ctx {
  pub issue_id:  i64,
  pub st:        RwSignal<Saved>,
  pub step:      Memo<Step>,
  pub token:     RwSignal<Option<String>>,
  pub nickname:  RwSignal<Option<String>>,
  pub issue:     RwSignal<Option<Result<Issue, String>>>,
  pub comments:  RwSignal<Option<Vec<Comment>>>,
  pub map:       RwSignal<Option<OpinionMapResponse>>,
  pub map_sel:   RwSignal<Option<String>>,
  pub status:    RwSignal<api::BoothStatus>,
  pub sheet:     RwSignal<Option<Sheet>>,
  pub toast:     RwSignal<Option<String>>,
  pub next_card: RwSignal<bool>,
  /// Bumped on every step change; polling loops stop when it moves on.
  pub epoch:     RwSignal<u64>,
  events:        StoredValue<Vec<BoothEvent>>,
}

impl Ctx {
  pub fn get() -> Self { expect_context::<Self>() }

  pub fn token(self) -> Option<String> { self.token.get_untracked() }

  /// The article the comment and map routes hang off (the issue's first source).
  pub fn anchor(self) -> Option<i64> {
    self.issue.with_untracked(|issue| issue.as_ref().and_then(|r| r.as_ref().ok()).and_then(|i| i.articles.first().map(|a| a.id)))
  }

  pub fn go(self, step: Step, keep_scroll: bool) {
    let prev = self.step.get_untracked();
    self.st.update(|s| {
      s.step = Some(step);
      s.max_step = s.max_step.max(step.number());
    });
    self.sheet.set(None);
    self.toast.set(None);
    self.next_card.set(false);
    self.epoch.update(|e| *e = e.wrapping_add(1));
    if prev != step {
      self.log(step.token(), "enter", "");
      self.flush();
    }
    if !keep_scroll {
      scroll_top();
    }
  }

  pub fn show_toast(self, message: &str, ms: i32) {
    self.toast.set(Some(message.to_owned()));
    let shown = message.to_owned();
    later(ms, move || {
      if self.toast.get_untracked().as_deref() == Some(shown.as_str()) {
        self.toast.set(None);
      }
    });
  }

  /// Whether a coach tip is still unseen; marks it seen for next time.
  pub fn take_tip(self, key: &'static str) -> bool {
    let seen = self.st.with_untracked(|s| s.tips.iter().any(|t| t == key));
    if !seen {
      later(0, move || self.st.update(|s| s.tips.push(key.to_owned())));
    }
    !seen
  }

  pub fn log(self, step: &'static str, action: &'static str, value: &str) {
    let value: String = value.chars().take(200).collect();
    self.events.update_value(|q| q.push(BoothEvent { step, action, value }));
    if self.events.with_value(Vec::len) >= 8 {
      self.flush();
    }
  }

  pub fn flush(self) {
    let Some(token) = self.token() else { return };
    let batch: Vec<BoothEvent> = self.events.try_update_value(std::mem::take).unwrap_or_default();
    if batch.is_empty() {
      return;
    }
    let issue_id = self.issue_id;
    spawn_local(async move {
      for chunk in batch.chunks(20) {
        if let Err(message) = api::booth_events(issue_id, chunk, &token).await {
          leptos::logging::warn!("booth events dropped: {message}");
        }
      }
    });
  }

  pub fn refresh_comments(self) {
    let (Some(anchor), token) = (self.anchor(), self.token()) else { return };
    spawn_local(async move {
      if let Ok(list) = api::fetch_comments(anchor, token.as_deref(), &CommentSort::Newest, false).await {
        let visible = list.items.into_iter().filter(|c| !c.deleted && c.parent_id.is_none()).collect();
        self.comments.set(Some(visible));
      }
    });
  }

  pub fn refresh_status(self) {
    let Some(token) = self.token() else { return };
    let issue_id = self.issue_id;
    spawn_local(async move {
      if let Ok(status) = api::booth_status(issue_id, &token).await {
        self.status.set(status);
      }
    });
  }
}

/// Polling loop bound to the current step epoch.
pub fn poll(ctx: Ctx, ms: i32, tick: impl Fn() -> Option<i32> + 'static) {
  let epoch = ctx.epoch.get_untracked();
  fn schedule(ctx: Ctx, epoch: u64, ms: i32, tick: std::rc::Rc<dyn Fn() -> Option<i32>>) {
    later(ms, move || {
      if ctx.epoch.try_get_untracked() != Some(epoch) {
        return;
      }
      if let Some(next) = tick() {
        schedule(ctx, epoch, next, tick);
      }
    });
  }
  schedule(ctx, epoch, ms, std::rc::Rc::new(tick));
}

#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function onHidden(f) { document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden') f(); }); }
"#)]
extern "C" {
  #[wasm_bindgen(js_name = onHidden)]
  fn on_hidden(f: &Closure<dyn FnMut()>);
}

#[component]
pub fn Booth(issue_id: i64) -> impl IntoView {
  let st = RwSignal::new(load_saved(issue_id));
  let booted = RwSignal::new(false);
  let step = Memo::new(move |_| st.with(|s| s.step.unwrap_or_default()));
  let ctx = Ctx {
    issue_id,
    st,
    step,
    token: RwSignal::new(None),
    nickname: RwSignal::new(None),
    issue: RwSignal::new(None),
    comments: RwSignal::new(None),
    map: RwSignal::new(None),
    map_sel: RwSignal::new(None),
    status: RwSignal::new(api::BoothStatus::default()),
    sheet: RwSignal::new(None),
    toast: RwSignal::new(None),
    next_card: RwSignal::new(false),
    epoch: RwSignal::new(0),
    events: StoredValue::new(Vec::new()),
  };
  provide_context(ctx);
  Effect::new(move |_| st.with(|s| store_saved(issue_id, s)));

  // Events go out every 8s and when the page is hidden.
  let flush_loop = Closure::<dyn FnMut()>::new(move || ctx.flush());
  if let Some(window) = web_sys::window() {
    let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(flush_loop.as_ref().unchecked_ref(), 8000);
  }
  on_hidden(&flush_loop);
  flush_loop.forget();

  // The issue (briefing, sources and the comment anchor) loads once per visit.
  let load_issue = move || {
    ctx.issue.set(None);
    spawn_local(async move {
      let result = api::fetch_issue(issue_id, ctx.token().as_deref()).await;
      ctx.issue.set(Some(result.and_then(|i| {
        if i.articles.is_empty() { Err("이 이슈에 연결된 기사가 없어요.".to_owned()) } else { Ok(i) }
      })));
    });
  };
  provide_context(ReloadIssue(Callback::new(move |()| load_issue())));
  // Comments hang off the issue's first article, so they load once it arrives
  // (the tab count needs them on every step).
  Effect::new(move |_| {
    if ctx.issue.with(|i| matches!(i, Some(Ok(_)))) {
      ctx.refresh_comments();
    }
  });

  // Session restore mirrors the app shell: same device id → same anonymous account.
  spawn_local(async move {
    let nickname = session::stored_nickname();
    let device = match session::load_device_id().await {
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
      Err(_) => None,
    };
    let token = match (session::load().await.ok().flatten().filter(|t| !t.trim().is_empty()), device.as_deref(), nickname.as_deref()) {
      (Some(token), _, _) => Some(token),
      (None, Some(device), Some(nick)) => match api::anonymous_login(device, nick).await {
        Ok(token) => {
          let _ = session::store(&token).await;
          Some(token)
        },
        Err(_) => None,
      },
      _ => None,
    };
    if token.is_some() {
      session::advance_generation();
    }
    ctx.nickname.set(nickname.clone());
    ctx.token.set(token.clone());
    load_issue();
    let registered = token.is_some() && nickname.is_some() && st.with_untracked(|s| s.consented);
    let resume = st.with_untracked(|s| s.step).filter(|s| s.needs_identity());
    booted.set(true);
    if registered {
      ctx.refresh_status();
      st.update(|s| s.step = Some(resume.unwrap_or(Step::Mission)));
    } else if token.is_some() && nickname.is_some() {
      st.update(|s| s.step = Some(Step::Consent));
    } else {
      st.update(|s| s.step = Some(Step::Splash));
    }
  });

  session::register_expiry_handler(move |generation, request_token| {
    if generation != session::generation() || ctx.token.get_untracked().as_deref() != Some(request_token.as_str()) {
      return;
    }
    session::advance_generation();
    ctx.token.set(None);
    spawn_local(async move {
      let _ = session::delete(Some(&request_token)).await;
      if let Err(message) = session::reestablish_anonymous(ctx.token).await {
        leptos::logging::warn!("booth session re-establish failed: {message}");
      }
    });
  });

  view! {
      <div class="booth">
          {move || if !booted.get() {
              view! { <div class="bt-boot"><span class="bt-spinner"></span></div> }.into_any()
          } else {
              match step.get() {
                  Step::Splash => view! { <screens::Splash/> }.into_any(),
                  Step::Nickname => view! { <screens::NicknameStep/> }.into_any(),
                  Step::Consent => view! { <screens::ConsentStep/> }.into_any(),
                  Step::Mission => view! { <screens::Mission/> }.into_any(),
                  Step::Briefing | Step::Thought => view! { <issue::Briefing/> }.into_any(),
                  Step::Comment => view! { <issue::Comments/> }.into_any(),
                  Step::Map => view! { <issue::Map/> }.into_any(),
                  Step::Survey => view! { <screens::Survey/> }.into_any(),
              }
          }}
          <Show when=move || step.get() == Step::Thought>
              <thought::ThoughtSheet/>
          </Show>
          {move || ctx.sheet.get().map(|sheet| ui::render_sheet(sheet))}
          <Show when=move || ctx.next_card.get()>
              <issue::NextCard/>
          </Show>
          {move || ctx.toast.get().map(|message| view! { <div class="bt-toast" role="status">{message}</div> })}
      </div>
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn booth_needs_both_flag_and_issue() {
    assert_eq!(booth_issue_id("?issue=42&booth=1"), Some(42));
    assert_eq!(booth_issue_id("?booth=true&issue=7"), Some(7));
    assert_eq!(booth_issue_id("?issue=42"), None);
    assert_eq!(booth_issue_id("?booth=1"), None);
    assert_eq!(booth_issue_id("?issue=42&booth=0"), None);
  }

  #[test]
  fn saved_state_round_trips_and_tolerates_missing_fields() {
    let mut saved = Saved::default();
    saved.step = Some(Step::Map);
    saved.max_step = 4;
    saved.th.answers.s1_key = Some('B');
    saved.sv.likert.insert("q1".into(), 5);
    let raw = serde_json::to_string(&saved).unwrap();
    assert_eq!(serde_json::from_str::<Saved>(&raw).unwrap(), saved);
    let partial: Saved = serde_json::from_str(r#"{"step":"comment"}"#).unwrap();
    assert_eq!(partial.step, Some(Step::Comment));
    assert_eq!(partial.max_step, 0);
  }
}
