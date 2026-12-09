mod api;
mod app;
mod booth;
pub mod components;
mod core;
mod events;
#[cfg(debug_assertions)]
mod debug;
mod home_feed;
mod pagination;
mod records;
mod screens;
mod session;
mod thought_forms;
mod types;

use {app::*, leptos::prelude::*};

fn main() {
  console_error_panic_hook::set_once();
  // `?issue=<id>&booth=1` runs the event booth flow instead of the app shell.
  let booth = web_sys::window()
    .and_then(|w| w.location().search().ok())
    .and_then(|search| booth::booth_issue_id(&search));
  mount_to_body(move || match booth {
    Some(issue_id) => view! { <booth::Booth issue_id=issue_id/> }.into_any(),
    None => view! { <App/> }.into_any(),
  })
}
