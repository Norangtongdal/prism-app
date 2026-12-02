//! Screen layer: Leptos views and boundary interaction, no domain ownership.
mod account;
mod account_data;
pub mod activity_comments;
pub mod activity_thoughts;
pub mod thought_record_v2;
mod auth;
pub mod comments;
mod comments_keyboard;
#[cfg(debug_assertions)]
pub(super) mod comments_fixture_data;
#[cfg(debug_assertions)]
pub(super) mod comments_fixture_states;
#[cfg(debug_assertions)]
pub(super) mod comments_fixtures;
mod comments_state;

pub(super) mod comments_controls;
pub(super) mod comments_render;
pub(super) mod comments_view;

pub(super) mod comments_view_sheets;
pub(super) mod sheets;

pub mod briefing;
mod briefing_data;
mod briefing_sections;
pub mod document;
pub mod explore;
pub mod explore_logic;
pub mod home;
mod home_feed;
#[cfg(debug_assertions)]
mod home_fixtures;
mod home_issue;
mod home_logic;
mod home_sheet;
pub mod interests;
mod interests_logic;
pub mod issue_tabs;
pub mod issues;
pub mod logout;
pub mod nickname;
pub mod onboarding;
pub mod opinion_map;
pub mod opinion_map_detail;
#[cfg(debug_assertions)]
pub(super) mod opinion_map_fixtures;
pub mod saved;
pub mod settings;
mod settings_actions;
mod settings_logic;
mod settings_nickname;
mod settings_notices;
pub mod issue_share;
mod settings_version;
mod settings_slots;
mod settings_state;
pub mod start;
pub mod states;
pub(crate) mod summaries;
pub mod terms;
pub mod thought_buffer;

use {crate::types::Screen, leptos::prelude::*};
pub use {
  auth::Account,
  briefing::Briefing,
  document::Document,
  explore::Explore,
  home::{Home, HomeContext, HomeState},
  home_issue::HomeIssueCard,
  interests::Interests,
  issues::Issues,
  logout::LogoutContext,
  nickname::Nickname,
  onboarding::{Onboarding, Splash},
  saved::Saved,
  settings::Settings,
  settings_state::SettingsState,
  start::Start,
  terms::Terms,
};

/// Clearly labeled research-only screens without a live service.
#[component]
pub fn Mock(screen: RwSignal<Screen>, title: &'static str) -> impl IntoView {
  view! { <section class="page">
      <button class="back" on:click=move |_| screen.set(Screen::Home)>"← 홈으로"</button>
      <h1>{title}</h1>
      <p class="state">"연구용 화면입니다. 실제 알림이나 보상은 제공되지 않습니다."</p>
  </section> }
}
