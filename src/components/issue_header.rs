//! Shared live issue identity and source/update summary for detail tabs.
use {crate::types::IssueHeader, leptos::prelude::*, wasm_bindgen::JsValue};

pub fn issue_update_label(seconds: i64) -> String {
  if seconds <= 0 {
    return "시각 정보 없음".into();
  }
  let date = js_sys::Date::new(&JsValue::from_f64(seconds as f64 * 1000.0));
  let now = js_sys::Date::new_0();
  let time = format!("{:02}:{:02}", date.get_hours(), date.get_minutes());
  if date.get_full_year() == now.get_full_year()
    && date.get_month() == now.get_month()
    && date.get_date() == now.get_date()
  {
    format!("오늘 {time}")
  } else {
    format!("{}월 {}일 {time}", date.get_month() + 1, date.get_date())
  }
}

/// Source publication time for the 4-6 sources sheet (Figma 8010:5292):
/// `오늘 09:40`, `어제 21:30`, or `M월 D일 HH:MM`. Empty when unparseable.
pub fn source_time_label(published_at: &str) -> String {
  let value = published_at.trim();
  if value.len() == 10 && value.bytes().enumerate().all(|(i, byte)| match i {
    4 | 7 => byte == b'-', _ => byte.is_ascii_digit(),
  }) {
    return format!("{value} (시각 미제공)");
  }
  let millis = js_sys::Date::parse(published_at);
  if millis.is_nan() {
    return String::new();
  }
  let date = js_sys::Date::new(&JsValue::from_f64(millis));
  let now = js_sys::Date::new_0();
  let time = format!("{:02}:{:02}", date.get_hours(), date.get_minutes());
  let day = |d: &js_sys::Date| (d.get_full_year(), d.get_month(), d.get_date());
  let yesterday = js_sys::Date::new_with_year_month_day(now.get_full_year(), now.get_month() as i32, now.get_date() as i32 - 1);
  if day(&date) == day(&now) {
    format!("오늘 {time}")
  } else if day(&date) == day(&yesterday) {
    format!("어제 {time}")
  } else {
    format!("{}월 {}일 {time}", date.get_month() + 1, date.get_date())
  }
}

#[component]
pub fn IssueHeaderView(header: IssueHeader, #[prop(optional)] on_sources: Option<Callback<()>>) -> impl IntoView {
  let updated = issue_update_label(header.updated_at);
  let summary = format!("출처 {} · 이슈 갱신 {} (기기 시간)", header.source_count, updated);
  view! {
      <header class="opinion-issue-header">
          <p class="eyebrow">{header.category}</p>
          <h1>{header.title}</h1>
          {if let Some(callback) = on_sources {
              view! { <button type="button" class="opinion-issue-meta" on:click=move |_| callback.run(())>{summary}
                  <img src="public/brand/icons/chevron-right.svg" alt=""/></button> }.into_any()
          } else { view! { <p class="opinion-issue-meta">{summary}</p> }.into_any() }}
      </header>
  }
}
