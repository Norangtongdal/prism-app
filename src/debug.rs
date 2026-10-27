//! Debug-only screen fixtures reachable with `?prism-frame=<id>`.
use crate::types::Screen;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugFrame {
    Splash,
    Onboarding(u8),
    Start,
    Login,
    LoginPassword,
    RegisterPassword,
    LoginProcessing,
    LoginFailure,
    TermsBefore,
    TermsAll,
    InterestsNone,
    InterestsSome,
    InterestsAll,
}

impl DebugFrame {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "sp01" => Some(Self::Splash),
            "ob01" => Some(Self::Onboarding(1)),
            "ob02" => Some(Self::Onboarding(2)),
            "ob03" => Some(Self::Onboarding(3)),
            "ia01" => Some(Self::Start),
            "ia02" => Some(Self::Login),
            "login-password" => Some(Self::LoginPassword),
            "register-password" => Some(Self::RegisterPassword),
            "ia02-processing" => Some(Self::LoginProcessing),
            "ia02-failed" => Some(Self::LoginFailure),
            "terms-before" => Some(Self::TermsBefore),
            "terms-all" => Some(Self::TermsAll),
            "interests-none" => Some(Self::InterestsNone),
            "interests-some" => Some(Self::InterestsSome),
            "interests-all" => Some(Self::InterestsAll),
            _ => None,
        }
    }

    pub fn screen(self) -> Screen {
        match self {
            Self::Splash => Screen::Splash,
            Self::Onboarding(step) => Screen::Onboarding(step),
            Self::Start => Screen::Start,
            Self::Login | Self::LoginPassword | Self::LoginProcessing | Self::LoginFailure => Screen::Login,
            Self::RegisterPassword => Screen::Register,
            Self::TermsBefore | Self::TermsAll => Screen::Terms,
            Self::InterestsNone | Self::InterestsSome | Self::InterestsAll => Screen::Interests,
        }
    }
}

/// The query parser and all callers are excluded from release builds.
pub fn frame_from_query() -> Option<DebugFrame> {
    let query = web_sys::window()?.location().search().ok()?;
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(key, value)| {
            (key == "prism-frame")
                .then(|| DebugFrame::parse(value))
                .flatten()
        })
}

#[cfg(test)]
mod tests {
    use super::DebugFrame;
    use crate::types::Screen;

    #[test]
    fn all_thirteen_figma_frame_ids_have_debug_names() {
        let frames = [
            "sp01",
            "ob01",
            "ob02",
            "ob03",
            "ia01",
            "ia02",
            "ia02-processing",
            "ia02-failed",
            "terms-before",
            "terms-all",
            "interests-none",
            "interests-some",
            "interests-all",
        ];
        assert!(
            frames
                .iter()
                .all(|frame| DebugFrame::parse(frame).is_some())
        );
        assert_eq!(DebugFrame::parse("unknown"), None);
    }

    #[test]
    fn frame_debug_names_route_to_the_expected_screen() {
        assert_eq!(
            DebugFrame::parse("ia01").map(DebugFrame::screen),
            Some(Screen::Start)
        );
        assert_eq!(
            DebugFrame::parse("ia02-failed").map(DebugFrame::screen),
            Some(Screen::Login)
        );
        assert_eq!(
            DebugFrame::parse("terms-before").map(DebugFrame::screen),
            Some(Screen::Terms)
        );
        assert_eq!(
            DebugFrame::parse("interests-all").map(DebugFrame::screen),
            Some(Screen::Interests)
        );
    }

    #[test]
    fn password_entry_fixtures_are_additional_debug_only_states() {
        assert_eq!(DebugFrame::parse("login-password").map(DebugFrame::screen), Some(Screen::Login));
        assert_eq!(DebugFrame::parse("register-password").map(DebugFrame::screen), Some(Screen::Register));
    }
}
