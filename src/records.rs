//! Section 06 activity: article comments and private thought records.
//! HTTP stays in the adapter; thoughts are scoped server-side by the bearer token.
use crate::{
  api,
  types::{Article, Items, Screen},
};
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};
use serde::Deserialize;
use serde_json::json;

pub const MAX_BODY: usize = 1000;

/// Remote list state; failures stay distinct from an empty success.
#[derive(Clone, Debug, PartialEq)]
pub enum Load<T> {
  Loading,
  Ready(T),
  Failed(String),
}

/// Row returned by `GET/POST /v1/me/thoughts` and `/v1/articles/{id}/comments`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Entry {
  pub id: i64,
  pub article_id: Option<i64>,
  pub body: String,
  pub created_at: i64,
  pub title: String,
}

/// Trims and enforces the server's 1..=1000 character contract.
pub fn validate_body(raw: &str) -> Result<String, &'static str> {
  let body = raw.trim();
  match body.chars().count() {
    0 => Err("내용을 입력해 주세요."),
    n if n > MAX_BODY => Err("내용은 1000자 이하로 입력해 주세요."),
    _ => Ok(body.to_owned()),
  }
}

fn thought_draft_text(draft: Option<String>, thoughts: bool) -> String {
  if thoughts { draft.unwrap_or_default() } else { String::new() }
}

pub fn format_time(seconds: i64) -> String {
  let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(seconds as f64 * 1000.0));
  String::from(date.to_locale_string("ko-KR", &wasm_bindgen::JsValue::UNDEFINED))
}

#[component]
pub fn ActivityTabs(screen: RwSignal<Screen>, current: Screen) -> impl IntoView {
  let tab = move |target: Screen, label: &'static str| {
    view! { <button role="tab" class="activity-tab" class:active=current == target
    aria-selected=if current == target { "true" } else { "false" }
    on:click=move |_| screen.set(target)>{label}</button> }
  };
  view! { <div class="activity-tabs" role="tablist" aria-label="내 활동">
      {tab(Screen::Saved, "저장한 이슈")}{tab(Screen::Comments, "댓글")}{tab(Screen::Thoughts, "생각 기록")}
  </div> }
}

pub fn empty_state(
  title: &'static str,
  body: &'static str,
  action: &'static str,
  screen: RwSignal<Screen>,
  target: Screen,
) -> AnyView {
  view! { <div class="empty-state" role="status">
      <img src="public/brand/character-thinking.png" alt="" class="empty-character"/>
      <strong>{title}</strong><p>{body}</p>
      <button on:click=move |_| screen.set(target)>{action}</button>
  </div> }
  .into_any()
}

#[component]
pub fn Records(
  screen: RwSignal<Screen>,
  token: RwSignal<Option<String>>,
  selected: RwSignal<Option<Article>>,
  thoughts: bool,
  #[prop(optional)] draft: Option<RwSignal<Option<String>>>,
) -> impl IntoView {
  let state = RwSignal::new(Load::<Vec<Entry>>::Loading);
  let initial_draft = thought_draft_text(draft.and_then(|value| value.get_untracked()), thoughts);
  if thoughts { if let Some(draft) = draft { draft.set(None); } }
  let text = RwSignal::new(initial_draft);
  let form_error = RwSignal::new(String::new());
  let pending = RwSignal::new(false);
  let detail = RwSignal::new(None::<Entry>);
  let generation = RwSignal::new(0_u64);
  let retry = RwSignal::new(0_u32);
  let current = if thoughts {
    Screen::Thoughts
  } else {
    Screen::Comments
  };
  let path = move |article: Option<i64>| match (thoughts, article) {
    (true, _) => Some("/v1/me/thoughts".to_owned()),
    (false, Some(id)) => Some(format!("/v1/articles/{id}/comments")),
    (false, None) => None,
  };
  Effect::new(move |_| {
    let _ = retry.get();
    let key = token.get();
    let article = selected.get().map(|a| a.id);
    generation.update(|g| *g += 1);
    let run = generation.get_untracked();
    // Drop any previous account's records before loading the next.
    detail.set(None);
    state.set(Load::Loading);
    let (Some(key), Some(uri)) = (key, path(article)) else {
      return;
    };
    spawn_local(async move {
      let result = api::request::<Items<Entry>>("GET", &uri, Some(&key), None::<&()>).await;
      if generation.get_untracked() != run {
        return;
      }
      state.set(
        result
          .map(|d| d.items)
          .map_or_else(Load::Failed, Load::Ready),
      );
    });
  });
  let submit = move |ev: SubmitEvent| {
    ev.prevent_default();
    let Some(key) = token.get_untracked() else {
      screen.set(Screen::Login);
      return;
    };
    let article = selected.get_untracked().map(|a| a.id);
    let Some(uri) = path(article) else {
      form_error.set("댓글을 남길 이슈를 먼저 선택해 주세요.".into());
      return;
    };
    let body = match validate_body(&text.get_untracked()) {
      Ok(body) => body,
      Err(message) => return form_error.set(message.into()),
    };
    let run = generation.get_untracked();
    pending.set(true);
    form_error.set(String::new());
    spawn_local(async move {
      let payload = if thoughts {
        json!({"body": body, "article_id": article})
      } else {
        json!({"body": body})
      };
      let result = api::request::<Items<Entry>>("POST", &uri, Some(&key), Some(&payload)).await;
      pending.set(false);
      if generation.get_untracked() != run {
        return;
      }
      match result {
        Ok(data) => {
          state.set(Load::Ready(data.items));
          text.set(String::new());
        },
        Err(message) => form_error.set(message),
      }
    });
  };
  let open_issue = move |id: i64| {
    spawn_local(async move {
      match api::request::<Article>("GET", &format!("/v1/articles/{id}"), None, None::<&()>).await {
        Ok(article) => {
          selected.set(Some(article));
          screen.set(Screen::Briefing);
        },
        Err(message) => form_error.set(message),
      }
    });
  };
  let detail_view = move || {
    detail.get().map(|item| {
      let link = item.article_id;
      view! { <div class="record-detail panel" role="region" aria-label="기록 상세">
          <button class="back" on:click=move |_| detail.set(None)>"← 목록으로"</button>
          {thoughts.then(|| view! { <span class="badge-private">"비공개"</span> })}
          <h2>{if item.title.is_empty() { "연결된 이슈 없음".to_owned() } else { item.title.clone() }}</h2>
          <time>{format_time(item.created_at)}</time>
          <p class="record-body">{item.body.clone()}</p>
          {link.map(|id| view! { <button class="text-button" on:click=move |_| open_issue(id)>"이슈 보기"</button> })}
      </div> }
    })
  };
  let list_view = move || match state.get() {
    Load::Loading => view! { <p class="state" role="status" aria-busy="true">"불러오는 중…"</p> }.into_any(),
    Load::Failed(message) => view! { <div class="state error-state" role="alert"><p>{message}</p>
    <button on:click=move |_| retry.update(|n| *n += 1)>"다시 시도"</button></div> }
    .into_any(),
    Load::Ready(items) if items.is_empty() => {
      if thoughts {
        empty_state(
          "아직 남긴 생각 기록이 없어요",
          "이슈를 읽고 나만 보는 생각 기록을 남겨 보세요.",
          "이슈 둘러보기",
          screen,
          Screen::Home,
        )
      } else {
        empty_state(
          "아직 댓글이 없어요",
          "이 이슈에 대한 첫 의견을 남겨 보세요.",
          "이슈 둘러보기",
          screen,
          Screen::Home,
        )
      }
    },
    Load::Ready(items) => view! { <ul class="record-list">{items.into_iter().map(|item| {
        let (title, body, time) = (item.title.clone(), item.body.clone(), format_time(item.created_at));
        view! { <li><button class="article-card record-item" on:click=move |_| detail.set(Some(item.clone()))>
            {thoughts.then(|| view! { <span class="badge-private">"비공개"</span> })}
            <small>{title}</small><span class="record-preview">{body}</span><time>{time}</time>
        </button></li> }
    }).collect_view()}</ul> }
    .into_any(),
  };
  let composer = move || {
    let label = if thoughts {
      "나만 보는 생각 기록"
    } else {
      "이 이슈에 댓글 남기기"
    };
    view! { <form class="record-form" on:submit=submit>
        <label for="record">{label}</label>
        {move || selected.get().map(|a| view! { <small class="record-context">{a.title}</small> })}
        <textarea id="record" maxlength=MAX_BODY prop:value=move || text.get()
            aria-describedby="record-count record-error"
            on:input=move |ev| text.set(event_target_value(&ev))></textarea>
        <small id="record-count" class="counter">{move || format!("{} / {MAX_BODY}", text.get().trim().chars().count())}</small>
        <p id="record-error" role="alert" class="form-error">{move || form_error.get()}</p>
        <button type="submit" disabled=move || pending.get()>{move || if pending.get() { "등록 중…" } else { "등록" }}</button>
    </form> }
  };
  view! { <section class="page activity">
      <h1>"내 활동"</h1>
      <ActivityTabs screen=screen current=current/>
      {move || match (token.get().is_some(), thoughts || selected.get().is_some()) {
          (false, _) => empty_state("로그인하고 내 활동을 모아보세요", "저장한 이슈와 댓글, 생각 기록을 한곳에서 볼 수 있어요.", "로그인하기", screen, Screen::Login),
          (true, false) => empty_state("댓글을 볼 이슈를 선택해 주세요", "이슈 상세에서 댓글을 확인하고 남길 수 있어요.", "이슈 둘러보기", screen, Screen::Home),
          (true, true) => view! { {composer} {detail_view} {list_view} }.into_any(),
      }}
  </section> }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rejects_blank_and_trims() {
    assert!(validate_body("   \n").is_err());
    assert_eq!(validate_body("  생각  "), Ok("생각".to_owned()));
  }

  #[test]
  fn enforces_character_limit() {
    assert!(validate_body(&"가".repeat(MAX_BODY)).is_ok());
    assert!(validate_body(&"가".repeat(MAX_BODY + 1)).is_err());
  }

  #[test]
  fn thought_records_can_receive_an_in_memory_composer_draft() {
    assert_eq!(thought_draft_text(Some("draft".into()), true), "draft");
    assert_eq!(thought_draft_text(Some("draft".into()), false), "");
    assert_eq!(thought_draft_text(None, true), "");
  }
}
