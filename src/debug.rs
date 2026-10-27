//! Debug-only screen fixtures reachable with `?prism-frame=<id>`.
use crate::{screens::home::HomeFixture, types::Screen};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchFixture {
  Recent,
  EmptyRecent,
  Typing,
  Results,
  NoResults,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BriefingFixture {
  Collapsed,
  Expanded,
  Loading,
  RelatedError,
  Unavailable,
  SourcesSheet,
}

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
  Home(HomeFixture),
  Search(SearchFixture),
  Briefing(BriefingFixture),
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
      "home-member" => Some(Self::Home(HomeFixture::Member)),
      "home-guest" => Some(Self::Home(HomeFixture::Guest)),
      "home-environment" => Some(Self::Home(HomeFixture::Environment)),
      "home-loading" => Some(Self::Home(HomeFixture::InitialLoading)),
      "home-more-loading" => Some(Self::Home(HomeFixture::LoadMoreNewIssues)),
      "home-network-error" => Some(Self::Home(HomeFixture::NetworkError)),
      "home-empty-education" => Some(Self::Home(HomeFixture::EmptyEducation)),
      "home-category-sheet" => Some(Self::Home(HomeFixture::CategorySheet)),
      "home-sort-sheet" => Some(Self::Home(HomeFixture::SortSheet)),
      "home-recommendation" => Some(Self::Home(HomeFixture::RecommendationReason)),
      "search-recent" => Some(Self::Search(SearchFixture::Recent)),
      "search-empty-recent" => Some(Self::Search(SearchFixture::EmptyRecent)),
      "search-typing" => Some(Self::Search(SearchFixture::Typing)),
      "search-results" => Some(Self::Search(SearchFixture::Results)),
      "search-no-results" => Some(Self::Search(SearchFixture::NoResults)),
      "briefing-collapsed" => Some(Self::Briefing(BriefingFixture::Collapsed)),
      "briefing-expanded" => Some(Self::Briefing(BriefingFixture::Expanded)),
      "briefing-loading" => Some(Self::Briefing(BriefingFixture::Loading)),
      "briefing-related-error" => Some(Self::Briefing(BriefingFixture::RelatedError)),
      "briefing-unavailable" => Some(Self::Briefing(BriefingFixture::Unavailable)),
      "briefing-sources-sheet" => Some(Self::Briefing(BriefingFixture::SourcesSheet)),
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
      Self::Home(_) => Screen::Home,
      Self::Search(_) => Screen::Search,
      Self::Briefing(_) => Screen::Briefing,
    }
  }

  pub fn home_fixture(self) -> Option<HomeFixture> {
    match self {
      Self::Home(fixture) => Some(fixture),
      _ => None,
    }
  }

  pub fn search_fixture(self) -> Option<SearchFixture> {
    match self {
      Self::Search(fixture) => Some(fixture),
      _ => None,
    }
  }

  pub fn briefing_fixture(self) -> Option<BriefingFixture> {
    match self {
      Self::Briefing(fixture) => Some(fixture),
      _ => None,
    }
  }

  pub fn home_category(self) -> Option<&'static str> {
    match self.home_fixture() {
      Some(HomeFixture::Environment) => Some("환경"),
      Some(HomeFixture::EmptyEducation) => Some("교육"),
      _ => None,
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
  use {super::DebugFrame, crate::types::Screen};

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
    assert_eq!(
      DebugFrame::parse("login-password").map(DebugFrame::screen),
      Some(Screen::Login)
    );
    assert_eq!(
      DebugFrame::parse("register-password").map(DebugFrame::screen),
      Some(Screen::Register)
    );
  }

  #[test]
  fn all_ten_home_frame_fixtures_are_debug_only() {
    let frames = [
      "home-member",
      "home-guest",
      "home-environment",
      "home-loading",
      "home-more-loading",
      "home-network-error",
      "home-empty-education",
      "home-category-sheet",
      "home-sort-sheet",
      "home-recommendation",
    ];
    assert!(
      frames
        .iter()
        .all(|frame| DebugFrame::parse(frame).is_some())
    );
    assert_eq!(
      DebugFrame::parse("home-empty-education").map(DebugFrame::screen),
      Some(Screen::Home)
    );
    assert_eq!(
      DebugFrame::parse("home-environment").and_then(DebugFrame::home_category),
      Some("환경")
    );
    assert_eq!(
      DebugFrame::parse("home-empty-education").and_then(DebugFrame::home_category),
      Some("교육")
    );
  }

  #[test]
  fn all_six_briefing_frame_fixtures_are_debug_only() {
    let frames = [
      "briefing-collapsed",
      "briefing-expanded",
      "briefing-loading",
      "briefing-related-error",
      "briefing-unavailable",
      "briefing-sources-sheet",
    ];
    assert!(frames.iter().all(|frame| DebugFrame::parse(frame).is_some()));
    assert_eq!(
      DebugFrame::parse("briefing-collapsed").map(DebugFrame::screen),
      Some(Screen::Briefing)
    );
  }
}
