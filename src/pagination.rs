//! Pure feed pagination state bounded by the API's 10,000-item offset cap.

pub const PAGE_SIZE: usize = 20;
pub const MAX_ITEMS: usize = 10_000;
/// `/v1/issues` pages by issue with its own cap (`ISSUES_PAGE_LIMIT`, API
/// DEC-013); the home feed's 20-item pages stay untouched.
pub const ISSUES_PAGE_SIZE: usize = 150;
pub const ISSUES_MAX_ITEMS: usize = 10_000;

pub fn merge_page<T>(existing: &mut Vec<T>, page: Vec<T>, offset: usize) {
  existing.truncate(offset.min(existing.len()));
  existing.extend(page.into_iter().take(MAX_ITEMS.saturating_sub(offset)));
}

/// Load-more boundary for the issue comparison screen: a full 150-issue page
/// that still leaves room under the 10,000 offset cap may be followed by
/// another page; anything else is the end of the pool.
pub fn issues_can_load_more(offset: usize, received: usize) -> bool {
  received == ISSUES_PAGE_SIZE && offset + received < ISSUES_MAX_ITEMS
}

/// Whether the scroll sentinel may request the next page by itself. After a
/// failed load-more the list keeps its '다시 시도' control and never advances on
/// its own, so the failed offset is retried instead of the following page being
/// fetched and the failed page skipped (spec 2-11).
pub fn may_auto_load(can_load_more: bool, has_error: bool) -> bool {
  can_load_more && !has_error
}

pub fn issues_next_offset(offset: usize, received: usize) -> Option<usize> {
  issues_can_load_more(offset, received).then_some(offset + received)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pagination {
  offset:        usize,
  can_load_more: bool,
}

impl Default for Pagination {
  fn default() -> Self {
    Self {
      offset:        0,
      can_load_more: true,
    }
  }
}

impl Pagination {
  pub fn offset(&self) -> usize { self.offset }

  pub fn can_load_more(&self) -> bool { self.can_load_more }

  pub fn accept_page(&mut self, count: usize) {
    self.can_load_more = count == PAGE_SIZE && self.offset + count < MAX_ITEMS;
  }

  pub fn accept_page_with_more(&mut self, count: usize, has_more: bool) {
    self.can_load_more = has_more && self.offset + count < MAX_ITEMS;
  }

  pub fn next_page(&mut self) -> bool {
    if !self.can_load_more || self.offset + PAGE_SIZE >= MAX_ITEMS {
      return false;
    }
    self.offset += PAGE_SIZE;
    true
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn page_offsets_advance_by_twenty_and_stop_at_cap_or_short_page() {
    let mut state = Pagination::default();
    assert_eq!(state.offset(), 0);
    state.accept_page(PAGE_SIZE);
    for expected in (20..MAX_ITEMS).step_by(PAGE_SIZE) {
      assert!(state.next_page());
      assert_eq!(state.offset(), expected);
      state.accept_page(PAGE_SIZE);
    }
    assert!(!state.can_load_more());
    assert!(!state.next_page());

    let mut short = Pagination::default();
    short.accept_page(PAGE_SIZE - 1);
    assert!(!short.can_load_more());
    assert!(!short.next_page());
  }

  #[test]
  fn retry_replaces_the_page_and_never_exceeds_the_item_cap() {
    let mut items = (0..40).collect::<Vec<_>>();
    merge_page(&mut items, vec![20, 21], 20);
    assert_eq!(items, (0..22).collect::<Vec<_>>());
    items = vec![0; MAX_ITEMS];
    merge_page(&mut items, vec![0; 25], MAX_ITEMS - 10);
    assert_eq!(items.len(), MAX_ITEMS);
  }

  #[test]
  fn a_failed_load_more_never_auto_advances_past_the_failed_page() {
    assert!(may_auto_load(true, false));
    assert!(!may_auto_load(true, true));
    assert!(!may_auto_load(false, false));
    assert!(!may_auto_load(false, true));
  }

  #[test]
  fn the_item_cap_matches_the_api_offset_ceiling() {
    assert_eq!(MAX_ITEMS, 10_000);
    let mut state = Pagination::default();
    state.accept_page(PAGE_SIZE);
    assert!(state.next_page());
    assert_eq!(state.offset(), PAGE_SIZE);
    state.accept_page_with_more(PAGE_SIZE, true);
    assert!(state.next_page());
    assert_eq!(state.offset(), 2 * PAGE_SIZE);
  }

  #[test]
  fn issue_pages_advance_by_150_and_stop_at_short_pages_or_the_cap() {
    assert_eq!(ISSUES_PAGE_SIZE, 150);
    assert_eq!(ISSUES_MAX_ITEMS, 10_000);
    assert_eq!(
      issues_next_offset(0, ISSUES_PAGE_SIZE),
      Some(ISSUES_PAGE_SIZE)
    );
    assert_eq!(issues_next_offset(150, ISSUES_PAGE_SIZE), Some(300));
    assert_eq!(issues_next_offset(0, ISSUES_PAGE_SIZE - 1), None);
    assert_eq!(issues_next_offset(0, 0), None);
    // The offset cap ends paging even when the page comes back full.
    assert_eq!(issues_next_offset(9850, ISSUES_PAGE_SIZE), None);
    assert_eq!(issues_next_offset(9849, ISSUES_PAGE_SIZE), Some(9999));
    assert!(!issues_can_load_more(9999, 1));
  }

  #[test]
  fn api_home_page_can_end_on_exact_page_boundary() {
    let mut state = Pagination::default();
    state.accept_page_with_more(PAGE_SIZE, false);
    assert!(!state.can_load_more());
    assert!(!state.next_page());

    state = Pagination::default();
    state.accept_page_with_more(PAGE_SIZE, true);
    assert!(state.next_page());
  }
}
