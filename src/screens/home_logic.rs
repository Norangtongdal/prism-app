//! Pure formatting and policy helpers for the Home view.

pub fn relative_update_time(updated_at: i64, snapshot_at: i64) -> String {
  if updated_at <= 0 || snapshot_at < updated_at { return "시각 정보 없음".into(); }
  let age = snapshot_at.saturating_sub(updated_at).max(0);
  if age < 60 {
    "방금 전".to_owned()
  } else if age < 3_600 {
    format!("{}분 전", age / 60)
  } else if age < 86_400 {
    format!("{}시간 전", age / 3_600)
  } else {
    format!("{}일 전", age / 86_400)
  }
}

pub fn fresh_issue_reason(updated_at: i64, snapshot_at: i64) -> bool {
  crate::core::issue_was_updated_within(updated_at, snapshot_at, 3_600)
}

#[cfg(test)]
mod tests {
  use super::{fresh_issue_reason, relative_update_time};

  #[test]
  fn relative_time_formats_the_figma_home_units() {
    assert_eq!(relative_update_time(1_000, 1_030), "방금 전");
    assert_eq!(relative_update_time(0, 1_030), "시각 정보 없음");
    assert_eq!(relative_update_time(1_000, 0), "시각 정보 없음");
    assert_eq!(relative_update_time(1_000, 2_500), "25분 전");
    assert_eq!(relative_update_time(1_000, 4_600), "1시간 전");
    assert_eq!(relative_update_time(1_000, 90_000), "1일 전");
  }

  #[test]
  fn recent_reason_uses_the_one_hour_cutoff() {
    assert!(fresh_issue_reason(1_000, 4_600));
    assert!(!fresh_issue_reason(999, 4_600));
    assert!(!fresh_issue_reason(4_601, 4_600));
  }
}
