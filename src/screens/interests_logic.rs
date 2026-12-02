//! Interest API state and selection helpers without view markup.
use {
  crate::{
    api,
    types::{CATEGORIES, Items, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
  serde_json::json,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Load {
  Loading,
  Ready,
  Failed,
}

#[derive(Clone, Copy)]
pub(super) struct InterestContext {
  pub screen:     RwSignal<Screen>,
  pub token:      RwSignal<Option<String>>,
  pub choices:    RwSignal<Vec<String>>,
  pub load:       RwSignal<Load>,
  pub load_error: RwSignal<String>,
  pub save_error: RwSignal<String>,
  pub saving:     RwSignal<bool>,
  pub debug_mode: bool,
  pub load_epoch: RwSignal<crate::core::RequestEpoch>,
  pub save_epoch: RwSignal<crate::core::RequestEpoch>,
}

/// Stored interests outside the shown categories (e.g. 정치 saved before
/// DEC-261202-active-categories) are dropped, so the count, the hint and the
/// next save all match the chips the user can see.
pub(crate) fn active_interests(items: Vec<String>) -> Vec<String> {
  items.into_iter().filter(|item| CATEGORIES.contains(&item.as_str())).collect()
}

pub(super) fn debug_choices() -> Option<Vec<String>> {
  #[cfg(debug_assertions)]
  {
    use crate::debug::DebugFrame;
    match crate::debug::frame_from_query() {
      Some(DebugFrame::InterestsNone) => Some(Vec::new()),
      Some(DebugFrame::InterestsSome) => Some(vec!["사회".into(), "교육".into()]),
      Some(DebugFrame::InterestsAll) => Some(
        CATEGORIES
          .iter()
          .map(|category| (*category).into())
          .collect(),
      ),
      Some(DebugFrame::Home(crate::screens::home::HomeFixture::Environment)) => Some(vec!["환경".into()]),
      Some(DebugFrame::Home(crate::screens::home::HomeFixture::EmptyEducation)) => Some(vec!["교육".into()]),
      Some(DebugFrame::Home(_)) => Some(vec!["정치".into(), "사회".into(), "환경".into()]),
      _ => None,
    }
  }
  #[cfg(not(debug_assertions))]
  {
    None
  }
}

pub(super) fn icon_name(category: &str) -> &'static str {
  match category {
    "정치" => "landmark",
    "사회" => "users-round",
    "경제" => "chart-no-axes-combined",
    "국제" => "globe",
    "환경" => "leaf",
    "과학·기술" => "cpu",
    "교육" => "graduation-cap",
    _ => "palette",
  }
}

pub(super) fn load_interests(context: InterestContext, reload: RwSignal<u32>) {
  Effect::new(move |_| {
    reload.track();
    if context.debug_mode {
      return;
    }
    let key = context.token.get();
    let generation = begin_load(context);
    let Some(key) = key else {
      context.choices.set(Vec::new());
      return;
    };
    spawn_local(async move {
      let result = api::request::<Items<String>>("GET", "/v1/me/interests", Some(&key), None::<&()>).await;
      if !context.load_epoch.get_untracked().accepts(generation)
        || context.token.get_untracked().as_deref() != Some(key.as_str())
      {
        return;
      }
      apply_loaded(result, context);
    });
  });
}

pub(super) fn save_interests(context: InterestContext) -> impl Fn(leptos::ev::MouseEvent) + 'static {
  move |_| {
    if context.debug_mode {
      return;
    }
    let Some(key) = context.token.get_untracked() else {
      context.screen.set(Screen::Login);
      return;
    };
    let items = context.choices.get_untracked();
    let generation = next_save(context);
    spawn_local(async move {
      let result = api::request::<Items<String>>(
        "PUT",
        "/v1/me/interests",
        Some(&key),
        Some(&json!({"items": items})),
      )
      .await;
      if !context.save_epoch.get_untracked().accepts(generation)
        || context.token.get_untracked().as_deref() != Some(key.as_str())
      {
        return;
      }
      if result.is_ok() {
        context.screen.set(Screen::Home);
      } else if let Err(message) = result {
        context.save_error.set(message);
      }
      context.saving.set(false);
    });
  }
}

fn begin_load(context: InterestContext) -> u64 {
  context.load_epoch.update(|epoch| {
    epoch.next();
  });
  let generation = context.load_epoch.get_untracked().current();
  context.save_epoch.update(|epoch| {
    epoch.next();
  });
  context.saving.set(false);
  context.load.set(Load::Loading);
  generation
}

fn next_save(context: InterestContext) -> u64 {
  context.save_epoch.update(|epoch| {
    epoch.next();
  });
  let generation = context.save_epoch.get_untracked().current();
  context.saving.set(true);
  context.save_error.set(String::new());
  generation
}

fn apply_loaded(result: Result<Items<String>, String>, context: InterestContext) {
  match result {
    Ok(data) => {
      context.choices.set(active_interests(data.items));
      context.load.set(Load::Ready);
    },
    Err(message) => {
      context.load_error.set(message);
      context.load.set(Load::Failed);
    },
  }
}

pub(super) fn toggle_choice(items: &mut Vec<String>, category: &str) {
  if items.iter().any(|item| item == category) {
    items.retain(|item| item != category);
  } else {
    items.push(category.to_owned());
  }
}

pub(super) fn set_all(choices: RwSignal<Vec<String>>, all_selected: bool) {
  choices.set(if all_selected {
    Vec::new()
  } else {
    CATEGORIES
      .iter()
      .map(|category| (*category).to_owned())
      .collect()
  });
}

#[cfg(test)]
mod active_interest_tests {
  #[test]
  fn stored_interests_in_removed_categories_are_dropped() {
    let loaded = vec!["정치".to_owned(), "사회".to_owned(), "환경".to_owned(), "교육".to_owned()];
    assert_eq!(super::active_interests(loaded), vec!["사회".to_owned(), "교육".to_owned()]);
    assert!(super::active_interests(vec!["정치".to_owned()]).is_empty());
  }
}
