//! Version-row status for Settings 8-14 (MVP G): compares the compiled app
//! version with the API's latest published value. Pure, so it is unit-tested.

/// The 8-14 status label for the version row: `최신 버전이에요` when the
/// compiled version is not older than the API's latest, `업데이트가 있어요` when
/// it is. Without a usable latest value (fetch failed, unset, or unparseable)
/// there is no label; the row shows the current version only.
pub fn version_label(current: &str, latest: Option<&str>) -> &'static str {
  let (Some(current), Some(latest)) = (parse_version(current), latest.and_then(parse_version)) else {
    return "";
  };
  let width = current.len().max(latest.len());
  let pad = |mut parts: Vec<u64>| {
    parts.resize(width, 0);
    parts
  };
  if pad(current) < pad(latest) {
    "업데이트가 있어요"
  } else {
    "최신 버전이에요"
  }
}

fn parse_version(value: &str) -> Option<Vec<u64>> {
  let parts: Option<Vec<u64>> = value.trim().split('.').map(|part| part.parse::<u64>().ok()).collect();
  parts.filter(|parts| !parts.is_empty())
}

#[cfg(test)]
mod version_label_tests {
  use super::version_label;

  #[test]
  fn a_newer_latest_version_shows_the_update_label() {
    assert_eq!(version_label("0.2.6", Some("0.2.7")), "업데이트가 있어요");
    assert_eq!(version_label("0.2.9", Some("0.10.0")), "업데이트가 있어요");
  }

  #[test]
  fn an_equal_or_older_latest_version_shows_the_latest_label() {
    assert_eq!(version_label("0.2.6", Some("0.2.6")), "최신 버전이에요");
    assert_eq!(version_label("0.2.6", Some("0.2")), "최신 버전이에요");
  }

  #[test]
  fn a_missing_or_unparseable_latest_version_shows_no_label() {
    assert_eq!(version_label("0.2.6", None), "");
    assert_eq!(version_label("0.2.6", Some("latest")), "");
    assert_eq!(version_label("0.2.6", Some("")), "");
  }
}
