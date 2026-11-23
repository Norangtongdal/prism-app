//! Settings 공지사항 list (DEC-261123-api-notices-5e1b). Pure rendering over the
//! shell-owned notice load: the server order is kept, a pinned notice is marked
//! in its title, and the body is shown as plain text, never as HTML.
use {
  crate::{screens::states::EmptyState, types::Notice},
  leptos::prelude::*,
};

/// Title text for one row. A pinned notice is marked as a prefix; the server
/// treats pinned as display metadata only.
pub fn notice_title(notice: &Notice) -> String {
  if notice.is_pinned() {
    format!("고정 · {}", notice.title)
  } else {
    notice.title.clone()
  }
}

/// The non-loading part of the notices view: the empty state or the expandable
/// list. Each row toggles its body; only one body is open at a time.
pub fn notice_items(items: Vec<Notice>, expanded: RwSignal<Option<i64>>) -> AnyView {
  if items.is_empty() {
    return view! { <EmptyState title="공지사항이 없어요" message="새로운 소식이 도착하면\n여기에 표시돼요"/> }.into_any();
  }
  view! { <ul class="settings-list">
    {items.into_iter().map(|notice| {
      let id = notice.id;
      let title = notice_title(&notice);
      let body = notice.body;
      view! { <li>
        <button type="button" class="settings-item" aria-expanded=move || (expanded.get() == Some(id)).to_string()
          on:click=move |_| expanded.update(|current| *current = if *current == Some(id) { None } else { Some(id) })>
          <span class="settings-copy"><span class="settings-label">{title}</span></span>
        </button>
        <Show when=move || expanded.get() == Some(id)>
          <p class="settings-description notice-body">{body.clone()}</p>
        </Show>
      </li> }
    }).collect_view()}
  </ul> }
  .into_any()
}

#[cfg(test)]
mod tests {
  use {super::notice_title, crate::types::Notice};

  fn notice(pinned: i64) -> Notice {
    Notice { id: 1, title: "점검 안내".into(), body: "본문".into(), pinned, created_at: 2, updated_at: 3 }
  }

  #[test]
  fn pinned_notices_are_marked_in_the_title_only() {
    assert_eq!(notice_title(&notice(1)), "고정 · 점검 안내");
    assert_eq!(notice_title(&notice(0)), "점검 안내");
  }
}
