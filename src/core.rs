//! Pure navigation and input validation; I/O belongs to the adapter layer.
use crate::types::Screen;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct RequestEpoch(u64);

impl RequestEpoch {
  pub fn next(&mut self) -> u64 {
    self.0 = self.0.wrapping_add(1);
    self.0
  }

  pub fn accepts(self, candidate: u64) -> bool { self.0 == candidate }

  pub fn current(self) -> u64 { self.0 }
}

/// Only the marker written by onboarding counts as a completed first run.
pub fn onboarding_complete(value: Option<&str>) -> bool { value == Some("yes") }

/// Splash destination for the MVP flow: first run → onboarding, onboarding seen
/// but no nickname → nickname entry, nickname stored but consent not recorded →
/// consent, then home. There is no login destination any more (MVP: 로그인 없음 ·
/// 닉네임만 입력).
pub fn splash_destination(onboarded: bool, has_nickname: bool, consented: bool) -> Screen {
  if !onboarded {
    Screen::Onboarding(1)
  } else if !has_nickname {
    Screen::Nickname
  } else if !consented {
    Screen::Terms
  } else {
    Screen::Home
  }
}

/// Restores the splash destination from the stored onboarding marker, nickname
/// and consent marker. A blank nickname is treated as absent.
pub fn session_restore_screen(
  onboarded: bool,
  nickname: Option<&str>,
  consented: bool,
) -> Screen {
  splash_destination(
    onboarded,
    nickname.is_some_and(|value| !value.trim().is_empty()),
    consented,
  )
}

/// Reads an event entry link's issue id from a URL query (`?issue=42`), so a
/// QR code can open one issue's briefing right after nickname and consent.
/// Only a positive decimal id is accepted; anything else is ignored and the app
/// opens Home as usual.
pub fn entry_issue_id(search: &str) -> Option<i64> {
  search
    .trim_start_matches('?')
    .split('&')
    .find_map(|pair| pair.strip_prefix("issue="))
    .filter(|value| !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()))
    .and_then(|value| value.parse::<i64>().ok())
    .filter(|id| *id > 0)
}

/// A public issue route. No other screen or arbitrary query data is serialized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IssueAddress {
  pub id: i64,
  pub tab: Screen,
}

impl IssueAddress {
  pub fn new(id: i64, tab: Screen) -> Option<Self> {
    (id > 0 && matches!(tab, Screen::Briefing | Screen::Comments | Screen::OpinionMap)).then_some(Self { id, tab })
  }

  pub fn parse(search: &str) -> Option<Self> {
    let tab = match search.trim_start_matches('?').split('&').find_map(|pair| pair.strip_prefix("tab=")) {
      Some("comments") => Screen::Comments,
      Some("map") => Screen::OpinionMap,
      _ => Screen::Briefing,
    };
    Self::new(entry_issue_id(search)?, tab)
  }

  pub fn path(self) -> String {
    let tab = match self.tab {
      Screen::Comments => "&tab=comments",
      Screen::OpinionMap => "&tab=map",
      _ => "",
    };
    format!("/?issue={}{tab}", self.id)
  }
}

/// Parses only a non-negative Unix-seconds guest cursor from device storage.
pub fn guest_home_cursor(value: Option<&str>) -> Result<Option<i64>, &'static str> {
  let Some(value) = value else { return Ok(None) };
  if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
    return Err("기기 저장 조회 시각이 올바르지 않습니다.");
  }
  value
    .parse::<i64>()
    .map(Some)
    .map_err(|_| "기기 저장 조회 시각이 범위를 벗어났습니다.")
}

/// Only a successful first-page feed load advances the Home cursor. Later pages
/// can reveal newly arriving issues without immediately marking them as seen.
pub fn committed_home_cursor(snapshot_at: i64, offset: usize, load_succeeded: bool) -> Option<i64> {
  (load_succeeded && offset == 0 && snapshot_at >= 0).then_some(snapshot_at)
}

pub fn issue_was_updated_within(updated_at: i64, snapshot_at: i64, seconds: i64) -> bool {
  let age = snapshot_at.saturating_sub(updated_at);
  age >= 0 && age <= seconds
}

/// Nickname contract shared with the API (demo 2026-12-10): 2–12 code points
/// after trimming, with no control or invisible format characters. ZWJ/ZWNJ stay
/// allowed because joined emoji and several scripts require them.
pub fn valid_nickname(value: &str) -> Option<&str> {
  let trimmed = value.trim();
  if !(2..=12).contains(&trimmed.chars().count()) {
    return None;
  }
  let disallowed = trimmed
    .chars()
    .any(|c| c.is_control() || (is_invisible_format(c) && c != '\u{200c}' && c != '\u{200d}'));
  (!disallowed).then_some(trimmed)
}

/// Unicode format/invisible characters that can make one name render as another.
/// Without a unicode-category dependency this covers the bidi controls,
/// zero-width characters, BOM and soft hyphen the nickname contract rejects.
fn is_invisible_format(c: char) -> bool {
  matches!(c,
    '\u{00ad}' | '\u{061c}' | '\u{180e}'
    | '\u{200b}'..='\u{200f}'
    | '\u{202a}'..='\u{202e}'
    | '\u{2060}'..='\u{2064}'
    | '\u{2066}'..='\u{206f}'
    | '\u{feff}'
  )
}

/// Whether the current nickname is the one the server just rejected as taken.
/// Editing the value changes it, so the block lifts without any extra state.
pub fn nickname_rejected(current: &str, rejected: Option<&str>) -> bool {
  rejected.is_some_and(|value| value == current.trim())
}

#[cfg(test)]
mod rejected_nickname_tests {
  use super::nickname_rejected;

  #[test]
  fn the_rejected_name_stays_blocked_until_it_is_edited() {
    assert!(nickname_rejected("별빛", Some("별빛")));
    assert!(nickname_rejected("  별빛 ", Some("별빛")));
    assert!(!nickname_rejected("별빛2", Some("별빛")));
    assert!(!nickname_rejected("별빛", None));
  }
}

pub fn valid_email(email: &str) -> bool {
  let email = email.trim();
  let mut parts = email.split('@');
  matches!((parts.next(), parts.next(), parts.next()), (Some(user), Some(host), None)
        if !user.is_empty() && host.contains('.') && email.len() <= 254)
}

pub fn valid_credentials(email: &str, password: &str) -> bool {
  valid_email(email) && (12..=128).contains(&password.chars().count())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn splash_destination_covers_first_run_nickname_consent_and_home() {
    assert!(!onboarding_complete(None));
    assert!(!onboarding_complete(Some("false")));
    assert!(onboarding_complete(Some("yes")));
    assert_eq!(splash_destination(false, false, false), Screen::Onboarding(1));
    assert_eq!(splash_destination(false, true, true), Screen::Onboarding(1));
    assert_eq!(splash_destination(true, false, false), Screen::Nickname);
    assert_eq!(splash_destination(true, true, false), Screen::Terms);
    assert_eq!(splash_destination(true, true, true), Screen::Home);
  }

  #[test]
  fn restore_treats_a_blank_nickname_as_absent() {
    assert_eq!(session_restore_screen(true, None, false), Screen::Nickname);
    assert_eq!(session_restore_screen(true, Some("  "), false), Screen::Nickname);
    assert_eq!(session_restore_screen(true, Some("별빛"), false), Screen::Terms);
    assert_eq!(session_restore_screen(true, Some("별빛"), true), Screen::Home);
    assert_eq!(
      session_restore_screen(false, Some("별빛"), true),
      Screen::Onboarding(1)
    );
  }

  #[test]
  fn nickname_is_trimmed_and_bounded_to_two_through_twelve_code_points() {
    assert_eq!(valid_nickname("  별빛  "), Some("별빛"));
    let twelve = "가".repeat(12);
    assert_eq!(valid_nickname(&twelve), Some(twelve.as_str()));
    let thirteen = "가".repeat(13);
    assert_eq!(valid_nickname(&thirteen), None);
    assert_eq!(valid_nickname("가"), None);
    assert_eq!(valid_nickname("   "), None);
    assert_eq!(valid_nickname(""), None);
    // Joined emoji and international names stay valid.
    assert!(valid_nickname("가족👨‍👩‍👧").is_some());
    assert!(valid_nickname("café").is_some());
  }

  #[test]
  fn nickname_rejects_control_and_invisible_format_characters() {
    assert_eq!(valid_nickname("줄\n바꿈"), None);
    assert_eq!(valid_nickname("탭\t문자"), None);
    assert_eq!(valid_nickname("zero\u{200B}width"), None);
    assert_eq!(valid_nickname("bidi\u{202E}name"), None);
    assert_eq!(valid_nickname("bom\u{FEFF}x"), None);
    assert_eq!(valid_nickname("soft\u{00AD}hyphen"), None);
  }

  #[test]
  fn guest_gate_and_input_failure() {
    assert!(!valid_credentials("invalid", "short"));
    assert!(valid_email("reader@example.com"));
    assert!(!valid_email("invalid"));
    assert!(valid_credentials("reader@example.com", "long-password"));
    assert!(!valid_credentials("reader@example.com", "비번비번비번"));
    assert!(valid_credentials(
      "reader@example.com",
      "비밀번호비밀번호비밀번호"
    ));
  }

  #[test]
  fn newer_search_result_rejects_stale_success_and_failure() {
    let mut epoch = RequestEpoch::default();
    let stale = epoch.next();
    let current = epoch.next();
    assert!(!epoch.accepts(stale));
    assert!(epoch.accepts(current));
    let _left_screen = epoch.next();
    assert!(!epoch.accepts(current));
  }

  #[test]
  fn guest_cursor_is_optional_nonnegative_integer_seconds() {
    assert_eq!(guest_home_cursor(None), Ok(None));
    assert_eq!(
      guest_home_cursor(Some("1730000000")),
      Ok(Some(1_730_000_000))
    );
    assert!(guest_home_cursor(Some("-1")).is_err());
    assert!(guest_home_cursor(Some("NaN")).is_err());
    assert!(guest_home_cursor(Some("9223372036854775808")).is_err());
  }

  #[test]
  fn entry_issue_id_accepts_only_a_positive_decimal_issue_param() {
    assert_eq!(entry_issue_id("?issue=42"), Some(42));
    assert_eq!(entry_issue_id("?utm_source=qr&issue=7"), Some(7));
    assert_eq!(entry_issue_id("issue=7"), Some(7));
    assert_eq!(entry_issue_id(""), None);
    assert_eq!(entry_issue_id("?issue="), None);
    assert_eq!(entry_issue_id("?issue=0"), None);
    assert_eq!(entry_issue_id("?issue=-3"), None);
    assert_eq!(entry_issue_id("?issue=12abc"), None);
    assert_eq!(entry_issue_id("?issue=9223372036854775808"), None);
    assert_eq!(entry_issue_id("?prism-frame=home"), None);
    assert_eq!(entry_issue_id("?myissue=5"), None);
  }

  #[test]
  fn home_cursor_moves_only_after_successful_first_page() {
    assert_eq!(committed_home_cursor(100, 0, true), Some(100));
    assert_eq!(committed_home_cursor(100, 0, false), None);
    assert_eq!(committed_home_cursor(100, 20, true), None);
    assert_eq!(committed_home_cursor(-1, 0, true), None);
  }

  #[test]
  fn recent_issue_reason_has_a_bounded_nonnegative_window() {
    assert!(issue_was_updated_within(950, 1_000, 3_600));
    assert!(!issue_was_updated_within(100, 5_000, 3_600));
    assert!(!issue_was_updated_within(1_001, 1_000, 3_600));
  }
}
