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

/// Splash destination from the persisted onboarding marker and active session.
pub fn initial_screen(onboarded: bool, authenticated: bool) -> Screen {
    if authenticated {
        Screen::Home
    } else if onboarded {
        Screen::Start
    } else {
        Screen::Onboarding(1)
    }
}

/// Restores a nonblank secure-store token; absent or blank values route through
/// onboarding/login.
pub fn session_restore_screen(onboarded: bool, token: Option<&str>) -> Screen {
    initial_screen(
        onboarded,
        token.is_some_and(|value| !value.trim().is_empty()),
    )
}

pub fn require_account(authenticated: bool, requested: Screen) -> Screen {
    if authenticated {
        requested
    } else {
        Screen::Login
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
    fn splash_destination_covers_first_run_return_and_active_session() {
        assert!(!onboarding_complete(None));
        assert!(!onboarding_complete(Some("false")));
        assert!(onboarding_complete(Some("yes")));
        assert_eq!(initial_screen(false, false), Screen::Onboarding(1));
        assert_eq!(initial_screen(true, false), Screen::Start);
        assert_eq!(initial_screen(false, true), Screen::Home);
        assert_eq!(initial_screen(true, true), Screen::Home);
    }

    #[test]
    fn secure_session_restore_ignores_absent_and_blank_tokens() {
        assert_eq!(session_restore_screen(true, None), Screen::Start);
        assert_eq!(
            session_restore_screen(false, Some("  ")),
            Screen::Onboarding(1)
        );
        assert_eq!(session_restore_screen(true, Some("token")), Screen::Home);
    }

    #[test]
    fn guest_gate_and_input_failure() {
        assert_eq!(require_account(false, Screen::Saved), Screen::Login);
        assert_eq!(require_account(true, Screen::Saved), Screen::Saved);
        assert!(!valid_credentials("invalid", "short"));
        assert!(valid_email("reader@example.com"));
        assert!(!valid_email("invalid"));
        assert!(valid_credentials("reader@example.com", "long-password"));
        assert!(!valid_credentials("reader@example.com", "비번비번비번"));
        assert!(valid_credentials("reader@example.com", "비밀번호비밀번호비밀번호"));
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
}
