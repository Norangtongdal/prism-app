//! Shared live issue identity and source/update summary for detail tabs.
use {crate::types::IssueHeader, leptos::prelude::*, wasm_bindgen::JsValue};

pub fn issue_update_label(seconds: i64) -> String {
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

#[component]
pub fn IssueHeaderView(header: IssueHeader, #[prop(optional)] on_sources: Option<Callback<()>>) -> impl IntoView {
  let updated = issue_update_label(header.updated_at);
  let summary = format!("출처 {} · 최종 업데이트 {}", header.source_count, updated);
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
