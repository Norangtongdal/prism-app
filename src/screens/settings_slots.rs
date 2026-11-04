//! Pure concurrency primitives for the Settings requests: a write-aware load
//! revision, a ticket-owned write slot, and a per-row pending set. They hold no
//! signals and no I/O, so every ownership rule is unit-tested here.

/// A monotonic revision a load records when it starts and must still match when
/// it lands. A local write settles it, so a GET issued *before* a PUT can never
/// overwrite the value that PUT stored — the case a plain "is a write in
/// flight" check misses, because the write may already have settled by the time
/// the stale GET arrives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadRevision(u64);

impl LoadRevision {
  /// The ticket a load records at start.
  pub fn ticket(&self) -> u64 { self.0 }

  /// A local write settled: invalidate every load that started before it.
  pub fn settle(&mut self) { self.0 = self.0.wrapping_add(1); }

  /// Whether a load holding `ticket` may still apply.
  pub fn admits(&self, ticket: u64) -> bool { self.0 == ticket }
}

/// One setting's write slot. Writes are serialized: only one may be in flight
/// at a time, so the server cannot receive two PUTs it applies out of order and
/// settle on a value the user did not choose last.
///
/// Ownership is by ticket, not a boolean: completing a request releases the
/// slot only while that exact request still owns it. A session change clears
/// the slot and invalidates every prior ticket, so a previous session's late
/// completion can never release the new session's slot. Releasing also settles
/// the load revision, so a load that started before the write cannot overwrite
/// it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WriteSlot {
  owner:   Option<u64>,
  next:    u64,
  settled: LoadRevision,
}

impl WriteSlot {
  /// Claim the slot for a new write, or `None` when one is already in flight.
  pub fn begin(&mut self) -> Option<u64> {
    if self.owner.is_some() {
      return None;
    }
    self.next = self.next.wrapping_add(1);
    self.owner = Some(self.next);
    self.owner
  }

  /// Release the slot — only while `ticket` still holds it — and record that a
  /// write settled.
  pub fn release(&mut self, ticket: u64) {
    if self.owner == Some(ticket) {
      self.owner = None;
      self.settled.settle();
    }
  }

  /// A session change: free the slot and invalidate every prior ticket and
  /// load.
  pub fn reset(&mut self) {
    self.owner = None;
    self.settled.settle();
  }

  /// The ticket a load records when it starts.
  pub fn load_ticket(&self) -> u64 { self.settled.ticket() }

  /// Whether a load holding `ticket` may apply: no write in flight now and none
  /// settled since the load started.
  pub fn admits_load(&self, ticket: u64) -> bool { self.owner.is_none() && self.settled.admits(ticket) }

  pub fn owns(&self, ticket: u64) -> bool { self.owner == Some(ticket) }

  pub fn is_in_flight(&self) -> bool { self.owner.is_some() }
}

/// Per-row in-flight block releases. Ownership is per row *and per request*: a
/// delayed completion for row A must never clear row B's pending state, and a
/// stale completion must never clear a newer release for the same row. This
/// mirrors `screens::home::SavedState`'s per-issue ownership.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockPendingSet {
  rows: Vec<BlockRelease>,
  next: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BlockRelease {
  user_id: i64,
  ticket:  u64,
}

impl BlockPendingSet {
  /// Begin a release for one row and return the ticket this request owns, or
  /// `None` when that row already has one in flight (a second tap must not
  /// start another — it would release twice and could land out of order). A
  /// different row may start concurrently. Tickets only ever count up, so a
  /// ticket from an earlier release never matches a later one.
  pub fn begin(&mut self, user_id: i64) -> Option<u64> {
    if self.is_pending(user_id) {
      return None;
    }
    self.next = self.next.wrapping_add(1);
    self.rows.push(BlockRelease {
      user_id,
      ticket: self.next,
    });
    Some(self.next)
  }

  /// This row's own request landed (success or failure). The row is cleared
  /// only while `ticket` still owns it, so a stale completion cannot free a
  /// newer request's slot.
  pub fn settle(&mut self, user_id: i64, ticket: u64) {
    self
      .rows
      .retain(|row| !(row.user_id == user_id && row.ticket == ticket));
  }

  /// A session change: nothing from the previous session is in flight any more.
  pub fn clear(&mut self) { self.rows.clear(); }

  pub fn is_pending(&self, user_id: i64) -> bool { self.rows.iter().any(|row| row.user_id == user_id) }

  pub fn any(&self) -> bool { !self.rows.is_empty() }
}

#[cfg(test)]
mod tests {
  use super::{BlockPendingSet, LoadRevision, WriteSlot};

  #[test]
  fn a_revision_admits_only_the_ticket_it_issued() {
    let mut revision = LoadRevision::default();
    let issued = revision.ticket();
    assert!(revision.admits(issued));
    revision.settle();
    assert!(!revision.admits(issued));
    assert!(revision.admits(revision.ticket()));
  }

  #[test]
  fn only_one_write_may_hold_the_slot() {
    let mut slot = WriteSlot::default();
    let owner = slot.begin().expect("the first write claims the slot");
    assert!(slot.is_in_flight());
    assert!(slot.owns(owner));
    // A second PUT must not start: the server could apply the pair out of
    // order.
    assert!(slot.begin().is_none());
    // The owner releases its own slot.
    slot.release(owner);
    assert!(!slot.is_in_flight());
    assert!(slot.begin().is_some());
  }

  #[test]
  fn a_previous_completion_cannot_release_a_newer_session_slot() {
    let mut slot = WriteSlot::default();
    let previous = slot.begin().expect("the previous session claims the slot");
    // Session change: the slot is freed for the new session.
    slot.reset();
    assert!(!slot.is_in_flight());
    let current = slot.begin().expect("the new session may write");
    assert_ne!(previous, current);
    // The previous session's late completion must not release it.
    slot.release(previous);
    assert!(slot.is_in_flight());
    assert!(slot.owns(current));
    // The current owner still releases its own slot.
    slot.release(current);
    assert!(!slot.is_in_flight());
  }

  #[test]
  fn a_load_issued_before_a_settled_write_cannot_overwrite_it() {
    let mut slot = WriteSlot::default();
    // A GET starts, then a PUT starts and completes before the GET lands.
    let load = slot.load_ticket();
    let write = slot.begin().expect("the PUT claims the slot");
    slot.release(write);
    // The write has already settled, so no write is in flight — a plain
    // in-flight check would wrongly admit the stale GET.
    assert!(!slot.is_in_flight());
    assert!(
      !slot.admits_load(load),
      "a GET issued before the PUT must not apply"
    );
    // A GET issued after the write settled may apply.
    assert!(slot.admits_load(slot.load_ticket()));
  }

  #[test]
  fn a_load_does_not_apply_while_a_write_is_in_flight() {
    let mut slot = WriteSlot::default();
    let load = slot.load_ticket();
    let write = slot.begin().expect("the PUT claims the slot");
    // The optimistic value must not be overwritten by a load that predates it.
    assert!(!slot.admits_load(load));
    slot.release(write);
    assert!(!slot.admits_load(load));
  }

  #[test]
  fn a_delayed_release_settles_only_its_own_row() {
    let mut pending = BlockPendingSet::default();
    let first = pending.begin(1).expect("row 1 starts");
    let second = pending.begin(2).expect("row 2 starts");
    // Row 1's response lands first: row 2 keeps its own pending state.
    pending.settle(1, first);
    assert!(!pending.is_pending(1));
    assert!(pending.is_pending(2));
    assert!(pending.any());
    pending.settle(2, second);
    assert!(!pending.any());
  }

  #[test]
  fn a_second_tap_on_the_same_row_is_refused_but_another_row_may_start() {
    let mut pending = BlockPendingSet::default();
    assert!(pending.begin(7).is_some());
    assert!(
      pending.begin(7).is_none(),
      "the same row must not release twice"
    );
    assert!(
      pending.begin(8).is_some(),
      "a different row may release concurrently"
    );
  }

  #[test]
  fn a_failed_release_frees_only_its_own_row() {
    let mut pending = BlockPendingSet::default();
    let first = pending.begin(1).expect("row 1 starts");
    let second = pending.begin(2).expect("row 2 starts");
    // Row 1's request failed: only its own pending state is dropped.
    pending.settle(1, first);
    assert!(!pending.is_pending(1));
    assert!(pending.is_pending(2));
    assert!(pending.begin(1).is_some(), "the failed row may be retried");
    pending.settle(2, second);
  }

  #[test]
  fn a_stale_completion_cannot_free_a_newer_release_for_the_same_row() {
    let mut pending = BlockPendingSet::default();
    let stale = pending.begin(4).expect("the first release claims the row");
    // Session change clears it, then the same row starts a new release.
    pending.clear();
    let current = pending.begin(4).expect("the new release claims the row");
    assert_ne!(stale, current);
    // The previous ticket must not free the new request's slot.
    pending.settle(4, stale);
    assert!(pending.is_pending(4));
    assert!(pending.begin(4).is_none());
    pending.settle(4, current);
    assert!(!pending.is_pending(4));
  }

  #[test]
  fn a_session_change_clears_every_row_release() {
    let mut pending = BlockPendingSet::default();
    pending.begin(1);
    pending.begin(2);
    pending.clear();
    assert!(!pending.any());
    assert!(pending.begin(1).is_some());
  }
}
