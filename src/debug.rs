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
  Loading,
  RelatedError,
  Unavailable,
  SourcesSheet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommentsFixture {
  Default,
  HiddenExpanded,
  Guest,
  Empty,
  Loading,
  Error,
  DeletedPlaceholder,
  UrlPosted,
  SortMenu,
  SortDiverse,
  FilterSheet,
  Profile,
  RepliesDefault,
  RepliesOriginalDeleted,
  RepliesUnavailable,
  ReplyModeList,
  ComposeEmpty,
  ComposeTyping,
  ComposeToneSuggestion,
  ComposeSuggestionApplied,
  ComposePosting,
  ComposeFailed,
  ComposePosted,
  ComposeM01Draft,
  ComposeLeave,
  ReplyEmpty,
  MenuOthers,
  MenuMine,
  EditActive,
  EditDone,
  DeleteConfirm,
  DeleteDone,
  ReportReasons,
  ReportDone,
  BlockConfirm,
  BlockDone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpinionMapFixture {
  Default,
  Insufficient,
  Loading,
  GroupDetail,
  CommonYes,
  CommonNo,
  HowToRead,
  Correction,
  CorrectionDone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityFixture {
  Saved,
  SavedOld,
  SavedEmpty,
  Guest,
  Comments,
  CommentsEmpty,
  Thoughts,
  ThoughtsEmpty,
  ThoughtRead,
  ThoughtEdit,
  ThoughtCustom,
  ThoughtSaving,
  ThoughtFailed,
  /// v2 record (`thought_v2`) in read-only view.
  ThoughtV2Read,
  /// v2 record opened in the v2 editor.
  ThoughtV2Edit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThoughtBufferFixture {
  Step1,
  /// Figma 02: step 2 before any input.
  Step2Empty,
  /// Figma 03: step 2 with a keyword and free text.
  Step2,
  /// Figma 04: step 2 with the "아직 모르겠어요" branch and clues.
  Step2Unsure,
  /// Figma 05: step 3.
  Step3,
  /// Figma 06: completion draft.
  Complete,
  Saved,
  FromComment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugFrame {
  Splash,
  Onboarding(u8),
  Nickname,
  Document,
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
  Settings,
  /// Settings with the 8-6 nickname sheet open (Figma 8010:5717).
  SettingsNicknameSheet,
  Search(SearchFixture),
  Briefing(BriefingFixture),
  Comments(CommentsFixture),
  OpinionMap(OpinionMapFixture),
  Activity(ActivityFixture),
  ThoughtBuffer(ThoughtBufferFixture),
}

impl DebugFrame {
  pub fn parse(value: &str) -> Option<Self> {
    match value {
      "sp01" => Some(Self::Splash),
      "ob01" => Some(Self::Onboarding(1)),
      "ob02" => Some(Self::Onboarding(2)),
      "ob03" => Some(Self::Onboarding(3)),
      "nickname" => Some(Self::Nickname),
      "document" => Some(Self::Document),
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
      "settings" => Some(Self::Settings),
      "settings-nickname" => Some(Self::SettingsNicknameSheet),
      "search-recent" => Some(Self::Search(SearchFixture::Recent)),
      "search-empty-recent" => Some(Self::Search(SearchFixture::EmptyRecent)),
      "search-typing" => Some(Self::Search(SearchFixture::Typing)),
      "search-results" => Some(Self::Search(SearchFixture::Results)),
      "search-no-results" => Some(Self::Search(SearchFixture::NoResults)),
      "briefing-collapsed" => Some(Self::Briefing(BriefingFixture::Collapsed)),
      "briefing-loading" => Some(Self::Briefing(BriefingFixture::Loading)),
      "briefing-related-error" => Some(Self::Briefing(BriefingFixture::RelatedError)),
      "briefing-unavailable" => Some(Self::Briefing(BriefingFixture::Unavailable)),
      "briefing-sources-sheet" => Some(Self::Briefing(BriefingFixture::SourcesSheet)),
      "comments-default" => Some(Self::Comments(CommentsFixture::Default)),
      "comments-hidden-expanded" => Some(Self::Comments(CommentsFixture::HiddenExpanded)),
      "comments-guest" => Some(Self::Comments(CommentsFixture::Guest)),
      "comments-empty" => Some(Self::Comments(CommentsFixture::Empty)),
      "comments-loading" => Some(Self::Comments(CommentsFixture::Loading)),
      "comments-error" => Some(Self::Comments(CommentsFixture::Error)),
      "comments-deleted-placeholder" => Some(Self::Comments(CommentsFixture::DeletedPlaceholder)),
      "comments-url-posted" => Some(Self::Comments(CommentsFixture::UrlPosted)),
      "comments-sort-menu" => Some(Self::Comments(CommentsFixture::SortMenu)),
      "comments-sort-diverse" => Some(Self::Comments(CommentsFixture::SortDiverse)),
      "comments-filter-sheet" => Some(Self::Comments(CommentsFixture::FilterSheet)),
      "comments-profile" => Some(Self::Comments(CommentsFixture::Profile)),
      "replies-default" => Some(Self::Comments(CommentsFixture::RepliesDefault)),
      "replies-original-deleted" => Some(Self::Comments(CommentsFixture::RepliesOriginalDeleted)),
      "replies-unavailable" => Some(Self::Comments(CommentsFixture::RepliesUnavailable)),
      "reply-mode-list" => Some(Self::Comments(CommentsFixture::ReplyModeList)),
      "compose-empty" => Some(Self::Comments(CommentsFixture::ComposeEmpty)),
      "compose-typing" => Some(Self::Comments(CommentsFixture::ComposeTyping)),
      "compose-tone-suggestion" => Some(Self::Comments(CommentsFixture::ComposeToneSuggestion)),
      "compose-suggestion-applied" => Some(Self::Comments(CommentsFixture::ComposeSuggestionApplied)),
      "compose-posting" => Some(Self::Comments(CommentsFixture::ComposePosting)),
      "compose-failed" => Some(Self::Comments(CommentsFixture::ComposeFailed)),
      "compose-posted" => Some(Self::Comments(CommentsFixture::ComposePosted)),
      "compose-m01-draft" => Some(Self::Comments(CommentsFixture::ComposeM01Draft)),
      "compose-leave" => Some(Self::Comments(CommentsFixture::ComposeLeave)),
      "reply-empty" => Some(Self::Comments(CommentsFixture::ReplyEmpty)),
      "menu-others" => Some(Self::Comments(CommentsFixture::MenuOthers)),
      "menu-mine" => Some(Self::Comments(CommentsFixture::MenuMine)),
      "edit-active" => Some(Self::Comments(CommentsFixture::EditActive)),
      "edit-done" => Some(Self::Comments(CommentsFixture::EditDone)),
      "delete-confirm" => Some(Self::Comments(CommentsFixture::DeleteConfirm)),
      "delete-done" => Some(Self::Comments(CommentsFixture::DeleteDone)),
      "report-reasons" => Some(Self::Comments(CommentsFixture::ReportReasons)),
      "report-done" => Some(Self::Comments(CommentsFixture::ReportDone)),
      "block-confirm" => Some(Self::Comments(CommentsFixture::BlockConfirm)),
      "block-done" => Some(Self::Comments(CommentsFixture::BlockDone)),
      "map-default" => Some(Self::OpinionMap(OpinionMapFixture::Default)),
      "map-insufficient" => Some(Self::OpinionMap(OpinionMapFixture::Insufficient)),
      "map-loading" => Some(Self::OpinionMap(OpinionMapFixture::Loading)),
      "map-group-detail" => Some(Self::OpinionMap(OpinionMapFixture::GroupDetail)),
      "map-common-yes" => Some(Self::OpinionMap(OpinionMapFixture::CommonYes)),
      "map-common-no" => Some(Self::OpinionMap(OpinionMapFixture::CommonNo)),
      "map-how-to-read" => Some(Self::OpinionMap(OpinionMapFixture::HowToRead)),
      "map-correction" => Some(Self::OpinionMap(OpinionMapFixture::Correction)),
      "map-correction-done" => Some(Self::OpinionMap(OpinionMapFixture::CorrectionDone)),
      "activity-saved" => Some(Self::Activity(ActivityFixture::Saved)),
      "activity-saved-old" | "activity-unsaved" => Some(Self::Activity(ActivityFixture::SavedOld)),
      "activity-saved-empty" => Some(Self::Activity(ActivityFixture::SavedEmpty)),
      "activity-guest" => Some(Self::Activity(ActivityFixture::Guest)),
      "activity-comments" => Some(Self::Activity(ActivityFixture::Comments)),
      "activity-comments-empty" => Some(Self::Activity(ActivityFixture::CommentsEmpty)),
      "activity-thoughts" => Some(Self::Activity(ActivityFixture::Thoughts)),
      "activity-thoughts-empty" => Some(Self::Activity(ActivityFixture::ThoughtsEmpty)),
      "thought-read" => Some(Self::Activity(ActivityFixture::ThoughtRead)),
      "thought-edit" => Some(Self::Activity(ActivityFixture::ThoughtEdit)),
      "thought-custom" => Some(Self::Activity(ActivityFixture::ThoughtCustom)),
      "thought-saving" => Some(Self::Activity(ActivityFixture::ThoughtSaving)),
      "thought-failed" => Some(Self::Activity(ActivityFixture::ThoughtFailed)),
      "thought-v2-read" => Some(Self::Activity(ActivityFixture::ThoughtV2Read)),
      "thought-v2-edit" => Some(Self::Activity(ActivityFixture::ThoughtV2Edit)),
      "m01-step1" => Some(Self::ThoughtBuffer(ThoughtBufferFixture::Step1)),
      "m01-step2-empty" => Some(Self::ThoughtBuffer(ThoughtBufferFixture::Step2Empty)),
      "m01-step2" => Some(Self::ThoughtBuffer(ThoughtBufferFixture::Step2)),
      "m01-step2-unsure" => Some(Self::ThoughtBuffer(ThoughtBufferFixture::Step2Unsure)),
      "m01-complete" => Some(Self::ThoughtBuffer(ThoughtBufferFixture::Complete)),
      "m01-step3" => Some(Self::ThoughtBuffer(ThoughtBufferFixture::Step3)),
      "m01-saved" => Some(Self::ThoughtBuffer(ThoughtBufferFixture::Saved)),
      "m01-from-comment" => Some(Self::ThoughtBuffer(ThoughtBufferFixture::FromComment)),
      _ => None,
    }
  }

  pub fn screen(self) -> Screen {
    match self {
      Self::Splash => Screen::Splash,
      Self::Onboarding(step) => Screen::Onboarding(step),
      Self::Nickname => Screen::Nickname,
      Self::Document => Screen::Document(crate::types::DocKind::Terms),
      Self::Start => Screen::Start,
      Self::Login | Self::LoginPassword | Self::LoginProcessing | Self::LoginFailure => Screen::Login,
      Self::RegisterPassword => Screen::Register,
      Self::TermsBefore | Self::TermsAll => Screen::Terms,
      Self::InterestsNone | Self::InterestsSome | Self::InterestsAll => Screen::Interests,
      Self::Home(_) => Screen::Home,
      Self::Settings | Self::SettingsNicknameSheet => Screen::Settings,
      Self::Search(_) => Screen::Search,
      Self::Briefing(_) => Screen::Briefing,
      Self::Comments(_) => Screen::Briefing,
      Self::OpinionMap(_) => Screen::OpinionMap,
      Self::Activity(
        ActivityFixture::Saved | ActivityFixture::SavedOld | ActivityFixture::SavedEmpty | ActivityFixture::Guest,
      ) => Screen::Saved,
      Self::Activity(ActivityFixture::Comments | ActivityFixture::CommentsEmpty) => Screen::ActivityComments,
      Self::Activity(_) => Screen::Thoughts,
      Self::ThoughtBuffer(ThoughtBufferFixture::FromComment) => Screen::Comments,
      Self::ThoughtBuffer(_) => Screen::Briefing,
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

  pub fn comments_fixture(self) -> Option<CommentsFixture> {
    match self {
      Self::Comments(fixture) => Some(fixture),
      _ => None,
    }
  }

  pub fn opinion_map_fixture(self) -> Option<OpinionMapFixture> {
    match self {
      Self::OpinionMap(fixture) => Some(fixture),
      _ => None,
    }
  }

  pub fn activity_fixture(self) -> Option<ActivityFixture> {
    match self {
      Self::Activity(fixture) => Some(fixture),
      _ => None,
    }
  }

  pub fn thought_buffer_fixture(self) -> Option<ThoughtBufferFixture> {
    match self {
      Self::ThoughtBuffer(fixture) => Some(fixture),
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
    assert_eq!(
      DebugFrame::parse("settings").map(DebugFrame::screen),
      Some(Screen::Settings)
    );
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
  fn all_comments_frame_fixtures_are_debug_only() {
    let frames = [
      "comments-default",
      "comments-hidden-expanded",
      "comments-guest",
      "comments-empty",
      "comments-loading",
      "comments-error",
      "comments-deleted-placeholder",
      "comments-url-posted",
      "comments-sort-menu",
      "comments-sort-diverse",
      "comments-filter-sheet",
      "comments-profile",
      "replies-default",
      "replies-original-deleted",
      "replies-unavailable",
      "reply-mode-list",
      "compose-empty",
      "compose-typing",
      "compose-tone-suggestion",
      "compose-suggestion-applied",
      "compose-posting",
      "compose-failed",
      "compose-posted",
      "compose-m01-draft",
      "compose-leave",
      "reply-empty",
      "menu-others",
      "menu-mine",
      "edit-active",
      "edit-done",
      "delete-confirm",
      "delete-done",
      "report-reasons",
      "report-done",
      "block-confirm",
      "block-done",
    ];
    assert!(frames.iter().all(|f| DebugFrame::parse(f).is_some()));
    assert_eq!(
      DebugFrame::parse("comments-default").map(DebugFrame::screen),
      Some(Screen::Briefing)
    );
  }

  #[test]
  fn all_six_briefing_frame_fixtures_are_debug_only() {
    let frames = [
      "briefing-collapsed",
      "briefing-loading",
      "briefing-related-error",
      "briefing-unavailable",
      "briefing-sources-sheet",
    ];
    assert!(
      frames
        .iter()
        .all(|frame| DebugFrame::parse(frame).is_some())
    );
    assert_eq!(
      DebugFrame::parse("briefing-collapsed").map(DebugFrame::screen),
      Some(Screen::Briefing)
    );
  }

  #[test]
  fn all_nine_opinion_map_fixtures_are_debug_only() {
    let frames = [
      "map-default",
      "map-insufficient",
      "map-loading",
      "map-group-detail",
      "map-common-yes",
      "map-common-no",
      "map-how-to-read",
      "map-correction",
      "map-correction-done",
    ];
    assert!(
      frames
        .iter()
        .all(|frame| DebugFrame::parse(frame).is_some())
    );
    assert_eq!(
      DebugFrame::parse("map-default").map(DebugFrame::screen),
      Some(Screen::OpinionMap)
    );
  }

  #[test]
  fn all_thirteen_activity_and_five_m01_fixtures_are_debug_only() {
    let frames = [
      "activity-saved",
      "activity-saved-old",
      "activity-unsaved",
      "activity-saved-empty",
      "activity-guest",
      "activity-comments",
      "activity-comments-empty",
      "activity-thoughts",
      "activity-thoughts-empty",
      "thought-read",
      "thought-edit",
      "thought-custom",
      "thought-saving",
      "thought-failed",
      "thought-v2-read",
      "thought-v2-edit",
      "m01-step1",
      "m01-step2-empty",
      "m01-step2",
      "m01-step2-unsure",
      "m01-step3",
      "m01-complete",
      "m01-saved",
      "m01-from-comment",
    ];
    assert!(
      frames
        .iter()
        .all(|frame| DebugFrame::parse(frame).is_some())
    );
    assert_eq!(
      DebugFrame::parse("m01-from-comment").map(DebugFrame::screen),
      Some(Screen::Comments)
    );
    assert_eq!(
      DebugFrame::parse("activity-comments").map(DebugFrame::screen),
      Some(Screen::ActivityComments)
    );
  }
}
