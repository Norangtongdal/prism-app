//! Shared navigation contract for the issue detail tabs.
use {crate::types::Screen, leptos::prelude::*};

pub(super) const MAP_MIN: u32 = 15;
pub(super) fn map_threshold_hint() -> String { format!("공개 댓글 {MAP_MIN}개부터 분석해요") }

/// Explicit lifecycle of the owning-issue lookup. `Loading` is the *only*
/// initial value, so an unresolved id is never inferred from an absent id
/// signal, and a lookup that ends without an id becomes `Failed` instead of an
/// implicit infinite loading state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IssueLookupStatus {
  #[default]
  Loading,
  Ready,
  Failed,
}

/// Ownership token for an in-flight issue lookup; stale article or session
/// responses must not publish into the current detail screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct IssueLookupTicket {
  generation:         u64,
  article_id:         i64,
  session_generation: u32,
  /// The credential the request was made with. A pure token change (logout or
  /// account switch) does not always advance the session generation, so the
  /// token is compared too: a late response from a prior session must never
  /// publish a stale issue id.
  token:              Option<String>,
}

impl IssueLookupTicket {
  pub(super) fn new(generation: u64, article_id: i64, session_generation: u32, token: Option<String>) -> Self {
    Self {
      generation,
      article_id,
      session_generation,
      token,
    }
  }

  /// Takes `&self` so a match guard can evaluate ownership without moving the
  /// ticket out of the response handler.
  pub(super) fn still_owns(
    &self,
    generation: u64,
    article_id: Option<i64>,
    session_generation: u32,
    token: Option<&str>,
  ) -> bool {
    self.generation == generation
      && article_id == Some(self.article_id)
      && self.session_generation == session_generation
      && self.token.as_deref() == token
  }
}

#[derive(Clone, Copy)]
pub struct IssueSaveControl {
  pub saved:           RwSignal<crate::screens::home::SavedState>,
  pub issue_id:        RwSignal<Option<i64>>,
  pub token:           RwSignal<Option<String>>,
  pub screen:          RwSignal<Screen>,
  pub on_login:        Callback<()>,
  pub error:           RwSignal<String>,
  pub debug_saved:     Option<RwSignal<bool>>,
  /// Explicit lookup state; `Ready` must accompany a resolved `issue_id`.
  pub lookup:          RwSignal<IssueLookupStatus>,
  /// Re-runs only the owning issue lookup, giving a failed lookup a
  /// reachable retry path that cannot cancel unrelated in-flight work.
  pub on_retry_lookup: Callback<()>,
}

#[derive(Debug, PartialEq, Eq)]
enum SaveIntent {
  LoginRequired,
  Loading,
  RetryLookup,
  Toggle { issue_id: i64, save: bool },
}

fn save_intent(signed_in: bool, lookup: IssueLookupStatus, issue_id: Option<i64>, is_saved: bool) -> SaveIntent {
  if !signed_in {
    return SaveIntent::LoginRequired;
  }
  match lookup {
    IssueLookupStatus::Loading => SaveIntent::Loading,
    IssueLookupStatus::Failed => SaveIntent::RetryLookup,
    IssueLookupStatus::Ready => match issue_id {
      Some(issue_id) => SaveIntent::Toggle {
        issue_id,
        save: !is_saved,
      },
      // `Ready` without an id is an inconsistent producer state; surface
      // the retry path rather than a silent no-op.
      None => SaveIntent::RetryLookup,
    },
  }
}

#[component]
fn SaveButton(control: IssueSaveControl) -> impl IntoView {
  let on_toggle = move |_| {
    if let Some(debug_saved) = control.debug_saved {
      debug_saved.update(|saved| *saved = !*saved);
      return;
    }
    let issue_id = control.issue_id.get_untracked();
    let is_saved = issue_id.is_some_and(|id| control.saved.with(|state| state.is_saved(id)));
    match save_intent(
      control.debug_saved.is_some() || control.token.get_untracked().is_some(),
      control.lookup.get_untracked(),
      issue_id,
      is_saved,
    ) {
      SaveIntent::LoginRequired => control.on_login.run(()),
      SaveIntent::Loading => {},
      SaveIntent::RetryLookup => control.on_retry_lookup.run(()),
      SaveIntent::Toggle { issue_id, save } => {
        control.error.set(String::new());
        crate::screens::home::spawn_issue_save(
          control.saved,
          control.token,
          control.screen,
          issue_id,
          save,
          Callback::new({
            let error = control.error;
            move |message| error.set(message)
          }),
        );
      },
    }
  };
  let is_saved = move || {
    control.debug_saved.map_or_else(
      || {
        control
          .issue_id
          .get()
          .is_some_and(|id| control.saved.with(|state| state.is_saved(id)))
      },
      |saved| saved.get(),
    )
  };
  let is_pending = move || {
    control.debug_saved.is_none()
      && control
        .issue_id
        .get()
        .is_some_and(|id| control.saved.with(|state| state.is_pending(id)))
  };
  let signed_in = move || control.debug_saved.is_some() || control.token.get().is_some();
  let lookup = move || control.lookup.get();
  // A guest may always tap the affordance, even before (or without) a
  // resolved issue id, so the tap can reach login. Only an authenticated
  // control that is genuinely loading or mutating is disabled; a failed
  // lookup stays enabled so its retry is reachable.
  let disabled = move || {
    if control.debug_saved.is_some() {
      return false;
    }
    signed_in() && (lookup() == IssueLookupStatus::Loading || is_pending())
  };
  let label = move || {
    if !signed_in() {
      "로그인하고 저장하기"
    } else {
      match lookup() {
        IssueLookupStatus::Loading => "저장 정보 불러오는 중",
        IssueLookupStatus::Failed => "저장 정보 다시 시도",
        IssueLookupStatus::Ready if is_pending() => "처리 중",
        IssueLookupStatus::Ready if is_saved() => "저장 취소",
        IssueLookupStatus::Ready => "저장하기",
      }
    }
  };
  view! {
      // HIDDEN (MVP D2): 이슈 저장(책갈피). Figma 8010:21 빼기 목록과
      // 8010:305 "저장 토글은 뺌"에 따라 모든 이슈 상세 탭에서 숨긴다.
      // 저장 상태·요청 배선은 사후 삭제 패스까지 보존한다.
      <button type="button" class="detail-topbar-button save-toggle" hidden=true
          aria-pressed=move || is_saved().to_string()
          aria-label=label
          disabled=disabled
          on:click=on_toggle>
          <img src=move || if is_saved() { "public/brand/icons/bookmark-filled.svg" } else { "public/brand/icons/bookmark.svg" } alt=""/>
      </button>
  }
}

/// Issue detail head: an optional Figma `TopBar/Detail` (`10:228`, 52px, ←
/// back) above the three `IssueTabs` (`10:259`). Briefing renders its own bar
/// because it owns the save toggle, so it passes no `on_back`.
#[component]
pub fn IssueTabs(
  active: Screen,
  on_navigate: Callback<Screen>,
  #[prop(optional)] on_back: Option<Callback<()>>,
  save: Option<IssueSaveControl>,
  /// Briefing shows the issue's comment count on the 댓글 tab (`댓글 12`); `None` keeps the plain label.
  #[prop(optional)] comment_count: Option<Signal<Option<u32>>>,
) -> impl IntoView {
  let items = [
    (Screen::Briefing, "브리핑"),
    (Screen::Comments, "댓글"),
    (Screen::OpinionMap, "의견 지도"),
  ];
  let save_error = save.map(|control| control.error);
  let lookup_status = save.map(|control| control.lookup);
  let retry_lookup = save.map(|control| control.on_retry_lookup);
  view! {
      <div class="issue-detail-head">
      {on_back.map(|back| view! {
          <header class="detail-topbar">
              <button type="button" class="detail-topbar-button" aria-label="목록으로" on:click=move |_| back.run(())>
                  <img src="public/brand/icons/arrow-left.svg" alt=""/>
              </button>
              {save.map(|control| view! { <SaveButton control=control/> })}
          </header>
      })}
      <nav class="briefing-tabs" aria-label="이슈 메뉴">
          {items.into_iter().map(|(target, label)| {
              let active_now = active == target;
              let text = move || match (target, comment_count.and_then(|count| count.get())) {
                (Screen::Comments, Some(count)) => format!("{label} {count}"),
                _ => label.to_owned(),
              };
              view! { <button type="button" class=if active_now { "tab active" } else { "tab" }
                  aria-current=if active_now { "page" } else { "false" }
                  on:click=move |_| on_navigate.run(target)>{text}</button> }
          }).collect_view()}
      </nav>
      <p class="map-threshold-note">{map_threshold_hint()}</p>
      {move || save_error.and_then(|error| {
          let message = error.get();
          if message.is_empty() { return None; }
          let failed = lookup_status.is_some_and(|status| status.get() == IssueLookupStatus::Failed);
          let retry = failed
              .then(|| retry_lookup.map(|callback| view! {
                  <button type="button" class="issue-save-retry" on:click=move |_| callback.run(())>"다시 시도"</button>
              }))
              .flatten();
          Some(view! { <div class="issue-save-error" role="alert"><span>{message}</span>{retry}</div> }.into_any())
      })}
      </div>
  }
}

#[cfg(test)]
mod tests {
  use super::{IssueLookupStatus, IssueLookupTicket, SaveIntent, save_intent};

  #[test]
  fn guest_tap_reaches_login_whatever_the_lookup_state() {
    // A signed-out control must never be blocked by an unresolved or failed
    // lookup: the tap has to reach login.
    for lookup in [
      IssueLookupStatus::Loading,
      IssueLookupStatus::Ready,
      IssueLookupStatus::Failed,
    ] {
      assert_eq!(
        save_intent(false, lookup, None, false),
        SaveIntent::LoginRequired
      );
      assert_eq!(
        save_intent(false, lookup, Some(90), false),
        SaveIntent::LoginRequired
      );
    }
  }

  #[test]
  fn signed_in_loading_is_not_tappable_but_failure_retries() {
    assert_eq!(
      save_intent(true, IssueLookupStatus::Loading, None, false),
      SaveIntent::Loading
    );
    // A failed lookup exposes retry rather than an infinite loading state.
    assert_eq!(
      save_intent(true, IssueLookupStatus::Failed, None, false),
      SaveIntent::RetryLookup
    );
    // `Ready` without an id is inconsistent, so it also routes to retry.
    assert_eq!(
      save_intent(true, IssueLookupStatus::Ready, None, false),
      SaveIntent::RetryLookup
    );
  }

  #[test]
  fn resolved_issue_toggles_current_state() {
    assert_eq!(
      save_intent(true, IssueLookupStatus::Ready, Some(90), false),
      SaveIntent::Toggle {
        issue_id: 90,
        save:     true,
      }
    );
    assert_eq!(
      save_intent(true, IssueLookupStatus::Ready, Some(90), true),
      SaveIntent::Toggle {
        issue_id: 90,
        save:     false,
      }
    );
  }

  #[test]
  fn issue_lookup_ticket_rejects_stale_generation_article_and_session() {
    let ticket = IssueLookupTicket::new(4, 901, 7, Some("acct-a".into()));
    assert!(ticket.still_owns(4, Some(901), 7, Some("acct-a")));
    assert!(!ticket.still_owns(5, Some(901), 7, Some("acct-a")));
    assert!(!ticket.still_owns(4, Some(902), 7, Some("acct-a")));
    assert!(!ticket.still_owns(4, Some(901), 8, Some("acct-a")));
    assert!(!ticket.still_owns(4, None, 7, Some("acct-a")));
  }

  #[test]
  fn issue_lookup_ticket_rejects_token_change() {
    // A pure token change (logout / account switch) does not necessarily
    // advance the session generation, so ownership must also pin the token.
    let authed = IssueLookupTicket::new(4, 901, 7, Some("acct-a".into()));
    assert!(authed.still_owns(4, Some(901), 7, Some("acct-a")));
    assert!(!authed.still_owns(4, Some(901), 7, Some("acct-b")));
    assert!(!authed.still_owns(4, Some(901), 7, None));

    let guest = IssueLookupTicket::new(4, 901, 7, None);
    assert!(guest.still_owns(4, Some(901), 7, None));
    assert!(!guest.still_owns(4, Some(901), 7, Some("acct-a")));
  }
}
