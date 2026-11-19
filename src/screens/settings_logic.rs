//! Settings state machine and pure helpers without view markup: the view enum,
//! the load/save requests for the block list, the recommendation preference and
//! the public nickname, and the pure decisions the screen renders.
use {
  crate::{records::Load, types::BlockedUser},
  leptos::prelude::*,
};

/// Which Settings destination is on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsView {
  Main,
  Blocks,
  Recommendation,
  Nickname,
  Notices,
  Account,
  Policy,
}

/// The Figma title shown for a Settings destination.
pub fn settings_title(view: SettingsView) -> &'static str {
  match view {
    SettingsView::Main => "설정",
    SettingsView::Blocks => "차단 목록",
    SettingsView::Recommendation => "추천 설정",
    SettingsView::Nickname => "공개 닉네임",
    SettingsView::Notices => "공지사항",
    SettingsView::Account => "계정 관리",
    SettingsView::Policy => "약관·정책",
  }
}

/// The block-list body for the current load state. A failure is never treated
/// as an empty list, so an error can never masquerade as "차단한 사용자가
/// 없어요".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlocksBody {
  Loading,
  Failed(String),
  Empty,
  Ready(Vec<BlockedUser>),
}

pub fn blocks_body(load: Load<Vec<BlockedUser>>) -> BlocksBody {
  match load {
    Load::Loading => BlocksBody::Loading,
    Load::Failed(message) => BlocksBody::Failed(message),
    Load::Ready(items) if items.is_empty() => BlocksBody::Empty,
    Load::Ready(items) => BlocksBody::Ready(items),
  }
}

/// Figma IA26 row caption: the blocked date plus the "차단" suffix.
pub fn blocked_on_label(date: &str) -> String { format!("{date} 차단") }

/// Figma IA23 차단 목록 row caption: "3명".
#[allow(dead_code)] // Retained for the hidden 차단 목록 sub-view (D2).
pub fn blocked_count_label(count: usize) -> String { format!("{count}명") }

/// Drop a released block; the server response is the authority for the rest.
pub fn remove_blocked(items: &mut Vec<BlockedUser>, user_id: i64) { items.retain(|row| row.user_id != user_id); }

/// True only while `run` is still the current generation and the active session
/// token is the one the request was sent with.
pub fn current_request(run: u64, generation: u64, active: Option<&str>, sent: &str) -> bool {
  run == generation && active == Some(sent)
}

/// Whether a completion still belongs to the session that started it. The
/// session generation is monotonic, so a sequence A → B → A never re-uses an
/// earlier value — unlike the token string, which can repeat. A completion from
/// a previous session must therefore be refused on the generation, never on the
/// token alone.
pub fn completion_in_session(owner_generation: u32, current_generation: u32) -> bool {
  owner_generation == current_generation
}

/// Minimum public-nickname length in Unicode code points (MVP: 2–10, mirrors
/// the API).
pub const NICKNAME_MIN: usize = 2;
/// Maximum public-nickname length in Unicode code points (MVP: 2–10, mirrors
/// the API).
pub const NICKNAME_MAX: usize = 10;

/// Control and invisible-formatting code points the server also rejects. Bidi
/// overrides and zero-width/invisible marks let one name render as another, so
/// they must never reach a public response. The zero-width joiners are NOT
/// listed: international scripts and emoji sequences legitimately need them.
fn is_disallowed_nickname_char(ch: char) -> bool {
  if ch.is_control() {
    return true;
  }
  matches!(ch,
    '\u{00ad}'                // soft hyphen
    | '\u{061c}'              // Arabic letter mark
    | '\u{200b}'              // zero-width space
    | '\u{200e}' | '\u{200f}' // LRM / RLM
    | '\u{2028}'..='\u{202e}' // line/paragraph separators + bidi embedding/override
    | '\u{2060}'..='\u{2064}' // word joiner and invisible operators
    | '\u{2066}'..='\u{2069}' // bidi isolates
    | '\u{feff}'              // BOM / zero-width no-break space
  )
}

/// The trimmed value a save may send, or `None` when it would be rejected by
/// the server anyway: outside 2–10 code points after trimming, or carrying a
/// control or invisible-format character. The server re-validates regardless, so
/// this is a convenience pre-check, not the trust boundary.
pub fn nickname_candidate(input: &str) -> Option<String> {
  let trimmed = input.trim();
  if !(NICKNAME_MIN..=NICKNAME_MAX).contains(&trimmed.chars().count()) {
    return None;
  }
  if trimmed.chars().any(is_disallowed_nickname_char) {
    return None;
  }
  Some(trimmed.to_owned())
}

/// The 8-14 status label for the version row: `최신 버전이에요` when the
/// compiled version is not older than the API's latest, `업데이트가 있어요` when
/// it is. Without a usable latest value (fetch failed, unset, or unparseable)
/// there is no label; the row shows the current version only.
pub fn version_label(current: &str, latest: Option<&str>) -> &'static str {
  let (Some(current), Some(latest)) = (parse_version(current), latest.and_then(parse_version)) else {
    return "";
  };
  let width = current.len().max(latest.len());
  let pad = |mut parts: Vec<u64>| {
    parts.resize(width, 0);
    parts
  };
  if pad(current) < pad(latest) {
    "업데이트가 있어요"
  } else {
    "최신 버전이에요"
  }
}

fn parse_version(value: &str) -> Option<Vec<u64>> {
  let parts: Option<Vec<u64>> = value.trim().split('.').map(|part| part.parse::<u64>().ok()).collect();
  parts.filter(|parts| !parts.is_empty())
}

#[cfg(test)]
mod version_label_tests {
  use super::version_label;

  #[test]
  fn a_newer_latest_version_shows_the_update_label() {
    assert_eq!(version_label("0.2.6", Some("0.2.7")), "업데이트가 있어요");
    assert_eq!(version_label("0.2.9", Some("0.10.0")), "업데이트가 있어요");
  }

  #[test]
  fn an_equal_or_older_latest_version_shows_the_latest_label() {
    assert_eq!(version_label("0.2.6", Some("0.2.6")), "최신 버전이에요");
    assert_eq!(version_label("0.2.6", Some("0.2")), "최신 버전이에요");
  }

  #[test]
  fn a_missing_or_unparseable_latest_version_shows_no_label() {
    assert_eq!(version_label("0.2.6", None), "");
    assert_eq!(version_label("0.2.6", Some("latest")), "");
    assert_eq!(version_label("0.2.6", Some("")), "");
  }
}

/// Take the next request ticket for a load/save epoch: bump it and return the
/// run a response must still present to be accepted.
pub fn next_request(epoch: RwSignal<u64>) -> u64 {
  epoch.update(|value| *value = value.wrapping_add(1));
  epoch.get_untracked()
}

#[cfg(test)]
mod tests {
  use {
    super::{
      BlocksBody, NICKNAME_MAX, NICKNAME_MIN, SettingsView, blocked_count_label, blocked_on_label, blocks_body,
      completion_in_session, current_request, next_request, nickname_candidate, remove_blocked, settings_title,
    },
    crate::{records::Load, types::BlockedUser},
    leptos::prelude::{GetUntracked, RwSignal},
  };

  fn blocked(user_id: i64) -> BlockedUser {
    BlockedUser {
      user_id,
      nickname: "표시명".into(),
      created_at: 0,
    }
  }

  #[test]
  fn every_destination_has_a_figma_title() {
    for (view, title) in [
      (SettingsView::Main, "설정"),
      (SettingsView::Blocks, "차단 목록"),
      (SettingsView::Recommendation, "추천 설정"),
      (SettingsView::Nickname, "공개 닉네임"),
      (SettingsView::Notices, "공지사항"),
      (SettingsView::Account, "계정 관리"),
      (SettingsView::Policy, "약관·정책"),
    ] {
      assert_eq!(settings_title(view), title);
    }
  }

  #[test]
  fn a_failed_fetch_never_becomes_an_empty_block_list() {
    assert_eq!(blocks_body(Load::Loading), BlocksBody::Loading);
    assert_eq!(
      blocks_body(Load::Failed("boom".into())),
      BlocksBody::Failed("boom".into())
    );
    assert_eq!(blocks_body(Load::Ready(Vec::new())), BlocksBody::Empty);
    assert_eq!(
      blocks_body(Load::Ready(vec![blocked(1)])),
      BlocksBody::Ready(vec![blocked(1)])
    );
  }

  #[test]
  fn releasing_a_block_drops_only_that_row() {
    let mut items = vec![blocked(1), blocked(2), blocked(3)];
    remove_blocked(&mut items, 2);
    assert_eq!(
      items.iter().map(|row| row.user_id).collect::<Vec<_>>(),
      vec![1, 3]
    );
    remove_blocked(&mut items, 99);
    assert_eq!(items.len(), 2);
  }

  #[test]
  fn block_requests_are_scoped_to_current_generation_and_session() {
    assert!(current_request(2, 2, Some("account-a"), "account-a"));
    assert!(!current_request(1, 2, Some("account-a"), "account-a"));
    assert!(!current_request(2, 2, Some("account-b"), "account-a"));
  }

  #[test]
  fn a_previous_sessions_completion_is_refused_even_when_the_token_repeats() {
    // Same session: the completion belongs here.
    assert!(completion_in_session(1, 1));
    // A later session: refused.
    assert!(!completion_in_session(1, 2));
    // A → B → A: the token string repeats, but the generation does not, so
    // session A's old completion is still refused.
    assert!(!completion_in_session(1, 3));
  }

  #[test]
  fn block_rows_use_the_figma_captions() {
    assert_eq!(blocked_on_label("10월 20일"), "10월 20일 차단");
    assert_eq!(blocked_count_label(0), "0명");
    assert_eq!(blocked_count_label(3), "3명");
  }

  #[test]
  fn nickname_candidates_are_trimmed_bounded_and_control_free() {
    assert_eq!(nickname_candidate("  별빛  ").as_deref(), Some("별빛"));
    assert_eq!(
      nickname_candidate("프리즘 사용자").as_deref(),
      Some("프리즘 사용자")
    );
    // Exactly the maximum is accepted; one more code point is not.
    let max = "가".repeat(NICKNAME_MAX);
    assert_eq!(nickname_candidate(&max).as_deref(), Some(max.as_str()));
    assert!(nickname_candidate(&"가".repeat(NICKNAME_MAX + 1)).is_none());
    assert!(nickname_candidate("").is_none());
    assert!(nickname_candidate("   ").is_none());
    // MVP bounds: one code point is below the minimum.
    assert!(nickname_candidate(&"가".repeat(NICKNAME_MIN - 1)).is_none());
    assert!(nickname_candidate(&"가".repeat(NICKNAME_MIN)).is_some());
  }

  #[test]
  fn nickname_candidates_keep_international_text_but_drop_invisible_formatting() {
    // Legitimate display names, including a ZWJ emoji sequence, are accepted.
    for name in ["café", "김철수", "محمد", "עברית", "👨‍👩‍👧 가족", "가족👨‍👩‍👧"]
    {
      assert_eq!(nickname_candidate(name).as_deref(), Some(name), "{name}");
    }
    // Control and invisible-format characters are rejected.
    for name in [
      "줄\n바꿈",
      "탭\t문자",
      "nul\u{0000}",
      "bidi\u{202E}name",
      "zero\u{200B}width",
      "bom\u{FEFF}x",
      "c1\u{0085}x",
      "del\u{007F}x",
      "soft\u{00AD}hyphen",
      "isolate\u{2066}x",
    ] {
      assert!(nickname_candidate(name).is_none(), "{name:?}");
    }
  }

  #[test]
  fn the_newest_request_owns_the_value() {
    let epoch = RwSignal::new(0_u64);
    let first = next_request(epoch);
    // A second request (e.g. a rapid second toggle) starts and takes over.
    let second = next_request(epoch);
    assert!(second > first);
    // The earlier request's response no longer applies, whatever order it
    // lands.
    assert!(!current_request(
      first,
      epoch.get_untracked(),
      Some("account-a"),
      "account-a"
    ));
    assert!(current_request(
      second,
      epoch.get_untracked(),
      Some("account-a"),
      "account-a"
    ));
  }
}
