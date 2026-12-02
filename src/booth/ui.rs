//! Shared booth pieces: STEP bar, gated tabs, issue header, chips, coach tips,
//! textareas, the bottom-sheet frame and the relative time format.
use {
  super::{Ctx, Sheet, Step},
  leptos::prelude::*,
};

pub const STEP_LABELS: [&str; 6] = ["", "브리핑 읽기", "내 생각 정리", "댓글 남기기", "의견 지도 보기", "1분 설문"];

/// A monochrome app icon tinted with `currentColor`.
pub fn icon(name: &'static str) -> impl IntoView {
  view! { <span class="bt-ic" aria-hidden="true" style=format!("--ic:url(public/brand/icons/{name}.svg)")></span> }
}

#[component]
pub fn StepBar(n: u8) -> impl IntoView {
  view! {
      <div class="bt-stepbar">
          <div class="bt-row"><span class="bt-step-pill">{format!("STEP {n}/5")}</span><p class="bt-t14m">{STEP_LABELS[usize::from(n)]}</p></div>
          <div class="bt-progress" aria-hidden="true">
              {(1..=5).map(|i| view! { <i class:on=i <= n></i> }).collect_view()}
          </div>
      </div>
  }
}

/// 브리핑 · 댓글 · 의견 지도. A tab opens once its step has been reached.
#[component]
pub fn Tabs(active: Step) -> impl IntoView {
  let ctx = Ctx::get();
  let items = [(Step::Briefing, 1_u8), (Step::Comment, 3), (Step::Map, 4)];
  view! {
      <div class="bt-tabs" role="tablist" aria-label="이슈 메뉴">
          {items.into_iter().map(|(step, need)| {
              let on = step == active || (active == Step::Thought && step == Step::Briefing);
              let label = move || match step {
                  Step::Briefing => "브리핑".to_owned(),
                  Step::Comment => ctx.comments.with(|c| c.as_ref().map_or_else(|| "댓글".to_owned(), |list| format!("댓글 {}", list.len()))),
                  _ => "의견 지도".to_owned(),
              };
              view! {
                  <button type="button" role="tab" class="bt-tab" class:on=on aria-selected=on.to_string()
                      disabled=move || !on && ctx.st.with(|s| s.max_step) < need
                      on:click=move |_| if !on { ctx.go(step, false) }>{label}</button>
              }
          }).collect_view()}
      </div>
  }
}

#[component]
pub fn IssueHeader() -> impl IntoView {
  let ctx = Ctx::get();
  let issue = move || ctx.issue.with(|i| i.as_ref().and_then(|r| r.as_ref().ok()).map(|i| (i.category.clone(), i.title.clone(), i.articles.len())));
  view! {
      <div class="bt-issue-header">
          {move || issue().map(|(category, title, sources)| view! {
              <p class="bt-t14m bt-c-brand">{category}</p>
              <h1 class="bt-t18b">{title}</h1>
              <button type="button" class="bt-sources-btn" on:click=move |_| ctx.sheet.set(Some(Sheet::Sources))>
                  <span class="bt-t12 bt-c-sec">{format!("출처 {sources}")}</span>{icon("chevron-right")}
              </button>
          })}
      </div>
  }
}

pub fn chip(label: String, selected: Signal<bool>, dashed: bool, on_click: impl Fn() + 'static) -> impl IntoView {
  view! {
      <button type="button" class="bt-chip" class:sel=move || selected.get() class:dashed=dashed
          aria-pressed=move || selected.get().to_string() on:click=move |_| on_click()>
          {move || if selected.get() { Some(icon("check")) } else { None }}
          {move || (dashed && !selected.get()).then(|| icon("plus"))}
          {label}
      </button>
  }
}

/// A one-time dark tip; it disappears on tap or after 5 seconds.
#[component]
pub fn Coach(tip: &'static str, text: &'static str, style: String, #[prop(optional)] up: bool) -> impl IntoView {
  let ctx = Ctx::get();
  let visible = RwSignal::new(ctx.take_tip(tip));
  if visible.get_untracked() {
    super::later(5000, move || { let _ = visible.try_set(false); });
  }
  view! {
      <Show when=move || visible.get()>
          <div class="bt-coach" class:up=up style=style.clone() on:click=move |_| visible.set(false)>
              <div class="bt-bubble">{text}</div>
          </div>
      </Show>
  }
}

#[component]
pub fn TextArea(
  value: String,
  placeholder: &'static str,
  #[prop(default = 500)] max: usize,
  #[prop(optional)] brand: bool,
  #[prop(default = 3)] rows: u32,
  #[prop(optional)] label: &'static str,
  on_input: Callback<String>,
) -> impl IntoView {
  let count = RwSignal::new(value.chars().count());
  view! {
      <div class="bt-textarea" class:brand=brand>
          <textarea maxlength=max.to_string() placeholder=placeholder rows=rows.to_string()
              aria-label=if label.is_empty() { placeholder } else { label }
              prop:value=value
              on:input=move |ev| {
                  let v = event_target_value(&ev);
                  count.set(v.chars().count());
                  on_input.run(v);
              }></textarea>
          <p class="bt-t12 bt-c-ter bt-count">{move || format!("{} / {max}", count.get())}</p>
      </div>
  }
}

pub fn privacy(text: &'static str) -> impl IntoView {
  view! { <div class="bt-privacy">{icon("lock-keyhole")}<p class="bt-t12 bt-c-ter">{text}</p></div> }
}

/// Dimmed backdrop plus bottom sheet with handle, title row and close button.
pub fn sheet_frame(title: String, lead_icon: Option<&'static str>, tight: bool, on_close: Callback<()>, body: AnyView) -> AnyView {
  let label = title.clone();
  view! {
      <div class="bt-dim" on:click=move |_| on_close.run(())></div>
      <div class="bt-sheet" role="dialog" aria-modal="true" aria-label=label>
          <div class="bt-sheet-head">
              <div class="bt-handle"></div>
              <div class="bt-title-row">
                  {lead_icon.map(|name| view! { <span class="bt-brand">{icon(name)}</span> })}
                  <p class="bt-t16b">{title}</p>
                  <button type="button" class="bt-icon-btn" aria-label="닫기" on:click=move |_| on_close.run(())>{icon("x")}</button>
              </div>
          </div>
          <div class="bt-sheet-body" class:tight=tight>{body}</div>
      </div>
  }
  .into_any()
}

pub fn render_sheet(sheet: Sheet) -> AnyView {
  match sheet {
    Sheet::Sources => super::issue::sources_sheet(),
    Sheet::ConsentText(index) => super::screens::consent_sheet(index),
    Sheet::CommentMenu(c) => super::issue::comment_menu(c),
    Sheet::CommentEdit(c) => super::issue::comment_edit(c),
    Sheet::CommentDelete(c) => super::issue::comment_delete(c),
    Sheet::Group(id) => super::issue::group_sheet(id),
  }
}

pub fn now_secs() -> i64 { (js_sys::Date::now() / 1000.0) as i64 }

/// 방금 · N분 전 · N시간 전 · N일 전.
pub fn ago(created_at: i64, now: i64) -> String {
  let sec = now.saturating_sub(created_at).max(0);
  match sec {
    0..=59 => "방금".to_owned(),
    60..=3599 => format!("{}분 전", sec / 60),
    3600..=86399 => format!("{}시간 전", sec / 3600),
    _ => format!("{}일 전", sec / 86400),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn relative_times() {
    assert_eq!(ago(100, 130), "방금");
    assert_eq!(ago(0, 125), "2분 전");
    assert_eq!(ago(0, 7200), "2시간 전");
    assert_eq!(ago(0, 3 * 86400), "3일 전");
  }
}
