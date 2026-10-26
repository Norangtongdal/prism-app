//! Pure search query and state transitions used by the Explore screen.

pub const MAX_QUERY_CHARS: usize = 80;
pub const MAX_RECENT: usize = 10;
pub const SORTS: [(&str, &str); 2] = [
    ("recommended", "추천순 (최근 등록 기준)"),
    ("newest", "최신순"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExploreState {
    Initial,
    Typing,
    Loading,
    Failed,
    NoResults,
    Results,
}

pub fn classify(
    draft: &str,
    committed: &str,
    has_category: bool,
    loading: bool,
    failed: bool,
    count: usize,
) -> ExploreState {
    let draft = draft.trim();
    match () {
        _ if draft.is_empty() && !has_category => ExploreState::Initial,
        _ if draft != committed => ExploreState::Typing,
        _ if loading => ExploreState::Loading,
        _ if failed => ExploreState::Failed,
        _ if count == 0 => ExploreState::NoResults,
        _ => ExploreState::Results,
    }
}

pub fn normalize_query(raw: &str) -> Option<String> {
    let term: String = raw.trim().chars().take(MAX_QUERY_CHARS).collect();
    (!term.is_empty()).then_some(term)
}

pub fn remember(recent: &mut Vec<String>, term: &str) {
    recent.retain(|item| item != term);
    recent.insert(0, term.to_string());
    recent.truncate(MAX_RECENT);
}

pub fn sort_label(value: &str) -> &'static str {
    SORTS
        .iter()
        .find(|(key, _)| *key == value)
        .map_or("정렬", |(_, label)| label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_cover_initial_loading_failure_empty_typing_and_results() {
        assert_eq!(
            classify("", "", false, false, false, 3),
            ExploreState::Initial
        );
        assert_eq!(
            classify("", "", true, true, false, 0),
            ExploreState::Loading
        );
        assert_eq!(classify("", "", true, false, true, 0), ExploreState::Failed);
        assert_eq!(
            classify("", "", true, false, false, 0),
            ExploreState::NoResults
        );
        assert_eq!(
            classify("", "", true, false, false, 2),
            ExploreState::Results
        );
        assert_eq!(
            classify("통행", "", false, false, false, 0),
            ExploreState::Typing
        );
        assert_eq!(
            classify("통행", "통행", false, true, false, 0),
            ExploreState::Loading
        );
        assert_eq!(
            classify("통행", "통행", false, false, true, 0),
            ExploreState::Failed
        );
        assert_eq!(
            classify("우주", "우주", false, false, false, 0),
            ExploreState::NoResults
        );
        assert_eq!(
            classify(" 환경 ", "환경", false, false, false, 2),
            ExploreState::Results
        );
    }

    #[test]
    fn query_is_trimmed_bounded_and_blank_is_rejected() {
        assert_eq!(normalize_query("   "), None);
        assert_eq!(normalize_query(" 대기질 ").as_deref(), Some("대기질"));
        assert_eq!(
            normalize_query(&"가".repeat(85)).map(|s| s.chars().count()),
            Some(MAX_QUERY_CHARS)
        );
    }

    #[test]
    fn recent_history_dedupes_caps_and_sort_label_is_known() {
        let mut recent = Vec::new();
        for n in 0..MAX_RECENT + 2 {
            remember(&mut recent, &n.to_string());
        }
        remember(&mut recent, "5");
        assert_eq!(recent.len(), MAX_RECENT);
        assert_eq!(recent[0], "5");
        assert_eq!(recent.iter().filter(|term| *term == "5").count(), 1);
        assert_eq!(sort_label("recommended"), "추천순 (최근 등록 기준)");
    }
}
