//! Pure feed pagination state bounded by the API's 10,000-item offset cap.

pub const PAGE_SIZE: usize = 20;
pub const MAX_ITEMS: usize = 10_000;

pub fn merge_page<T>(existing: &mut Vec<T>, page: Vec<T>, offset: usize) {
  existing.truncate(offset.min(existing.len()));
  existing.extend(page.into_iter().take(MAX_ITEMS.saturating_sub(offset)));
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
