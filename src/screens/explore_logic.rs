//! Pure search query and state transitions used by the Explore screen.

pub const MAX_QUERY_CHARS: usize = 80;
pub const MAX_RECENT: usize = 10;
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

/// Identity of the parent-owned page-1 search request (app.rs). The fetch
/// effect is re-run by writes from its own completion and by same-value
/// signal sets, so only a changed key may issue the next request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchKey {
    pub filter:  String,
    pub search:  String,
    pub order:   String,
    pub refresh: u32,
}

/// Fetch guard mirroring `home_feed::connect`: an identical key — however
/// many times the effect re-runs — never issues another request.
pub fn should_refetch(last: Option<&SearchKey>, next: &SearchKey) -> bool {
    last != Some(next)
}

/// Identity of one in-flight offset load-more request: the term plus the
/// full parent page-1 context (filter, sort, retry generation) and the list
/// length the request was issued against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadMoreKey {
    pub term:    String,
    pub filter:  String,
    pub order:   String,
    pub refresh: u32,
    pub offset:  usize,
}

/// Is there an active search request key at all? Mirrors the parent page-1
/// fetch condition: a committed query OR a category filter alone both count,
/// so a category-only search can be paged like a term search.
pub fn has_active_search_key(query: &str, filter: &str) -> bool {
    !(query.is_empty() && filter.is_empty())
}

/// The live request context at completion time, read from the same signals
/// the [`LoadMoreKey`] was captured from. The term is the raw committed
/// query (empty for a category-only search), matching the page-1 key.
pub struct LoadMoreContext {
    pub term_now:    String,
    pub filter_now:  String,
    pub order_now:   String,
    pub refresh_now: u32,
    pub list_len:    usize,
}

/// A delayed load-more response may land after the parent page-1 request
/// changed (query, category, sort or retry) or after the list was replaced.
/// Stale responses must be discarded before applying success OR failure
/// state, or an old filter's page merges into the new filter's list when
/// both happen to render the same row count.
pub fn load_more_is_stale(captured: &LoadMoreKey, context: &LoadMoreContext) -> bool {
    if context.term_now != captured.term {
        return true;
    }
    if context.filter_now != captured.filter
        || context.order_now != captured.order
        || context.refresh_now != captured.refresh
    {
        return true;
    }
    context.list_len != captured.offset
}

/// Verdict for one finished load-more request: only the current owner may
/// apply its result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadMoreOutcome {
    /// This request still owns the load-more state and the context is
    /// unchanged: apply success or failure.
    Apply,
    /// Ownership was superseded (a newer parent request bumped the
    /// generation) or the list context changed: write nothing — the reset
    /// effect or the new owner request manages loading_more, the page and
    /// the error.
    Discard,
}

/// Ownership + context gate for a finished load-more completion. The
/// epoch check comes first: once a newer parent request (or a screen
/// leave/re-entry) bumped the epoch, an old completion must not even clear
/// the spinner — a late A response that lowered B's in-flight load-more
/// state would re-open a double-click window over B's request and let the
/// next click skip a page. `run`/`current` are parent-scoped epoch values,
/// so both reads stay valid for the app's lifetime.
pub fn classify_load_more_completion(
    run: u64,
    current: u64,
    captured: &LoadMoreKey,
    context: &LoadMoreContext,
) -> LoadMoreOutcome {
    if run != current {
        return LoadMoreOutcome::Discard;
    }
    if load_more_is_stale(captured, context) {
        return LoadMoreOutcome::Discard;
    }
    LoadMoreOutcome::Apply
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
    fn identical_request_keys_never_refetch() {
        let key = SearchKey {
            filter: String::new(),
            search: "검색 경계".into(),
            order: "newest".into(),
            refresh: 0,
        };
        assert!(should_refetch(None, &key));
        assert!(!should_refetch(Some(&key), &key));
        assert!(!should_refetch(Some(&key.clone()), &key));
    }

    #[test]
    fn any_request_key_component_change_refetches() {
        let base = SearchKey {
            filter: String::new(),
            search: "검색 경계".into(),
            order: "newest".into(),
            refresh: 0,
        };
        let query_changed = SearchKey { search: "대기질".into(), ..base.clone() };
        let filter_changed = SearchKey { filter: "환경".into(), ..base.clone() };
        let sort_changed = SearchKey { order: "recommended".into(), ..base.clone() };
        let retry_changed = SearchKey { refresh: 1, ..base.clone() };
        for changed in [query_changed, filter_changed, sort_changed, retry_changed] {
            assert!(should_refetch(Some(&base), &changed));
        }
    }

    #[test]
    fn active_search_key_covers_term_and_category_only_requests() {
        assert!(has_active_search_key("검색 경계", ""));
        assert!(has_active_search_key("", "사회"));
        assert!(has_active_search_key("검색 경계", "사회"));
        assert!(!has_active_search_key("", ""));
    }

    #[test]
    fn stale_load_more_checks_every_request_key_component() {
        let base = LoadMoreKey {
            term: "검색 경계".into(),
            filter: String::new(),
            order: "newest".into(),
            refresh: 0,
            offset: 20,
        };
        let stale = |term: &str, filter: &str, order: &str, refresh: u32, len: usize| {
            load_more_is_stale(
                &base,
                &LoadMoreContext {
                    term_now: term.to_owned(),
                    filter_now: filter.to_owned(),
                    order_now: order.to_owned(),
                    refresh_now: refresh,
                    list_len: len,
                },
            )
        };
        // The same request context still applies its result.
        assert!(!stale("검색 경계", "", "newest", 0, 20));
        // Any key component change — even when the new list renders the
        // same 20 rows — makes the in-flight response stale.
        assert!(stale("대기질", "", "newest", 0, 20));
        assert!(stale("검색 경계", "환경", "newest", 0, 20));
        assert!(stale("검색 경계", "", "recommended", 0, 20));
        assert!(stale("검색 경계", "", "newest", 1, 20));
        // A cleared query is a different key than a term search.
        assert!(stale("", "", "newest", 0, 20));
        // A replaced (reset or clobbered) list never accepts the old page.
        assert!(stale("검색 경계", "", "newest", 0, 0));
    }

    #[test]
    fn load_more_completion_applies_only_for_the_current_owner_and_context() {
        let base = LoadMoreKey {
            term: "A".into(),
            filter: String::new(),
            order: "newest".into(),
            refresh: 0,
            offset: 20,
        };
        let classify =
            |run: u64, epoch: u64, term: &str, filter: &str, order: &str, refresh: u32, len: usize| {
                classify_load_more_completion(
                    run,
                    epoch,
                    &base,
                    &LoadMoreContext {
                        term_now: term.to_owned(),
                        filter_now: filter.to_owned(),
                        order_now: order.to_owned(),
                        refresh_now: refresh,
                        list_len: len,
                    },
                )
            };
        // The current owner with an unchanged context applies its result.
        assert_eq!(classify(1, 1, "A", "", "newest", 0, 20), LoadMoreOutcome::Apply);
        // A late response after the context moved on (epoch bumped by a
        // newer parent request or a screen leave/re-entry) must not even
        // lower the new request's spinner.
        assert_eq!(classify(1, 2, "A", "", "newest", 0, 20), LoadMoreOutcome::Discard);
        // Even with the epoch intact, any context change discards.
        assert_eq!(classify(1, 1, "B", "", "newest", 0, 20), LoadMoreOutcome::Discard);
        assert_eq!(classify(1, 1, "A", "환경", "newest", 0, 20), LoadMoreOutcome::Discard);
        assert_eq!(classify(1, 1, "A", "", "recommended", 0, 20), LoadMoreOutcome::Discard);
        assert_eq!(classify(1, 1, "A", "", "newest", 1, 20), LoadMoreOutcome::Discard);
        assert_eq!(classify(1, 1, "A", "", "newest", 0, 0), LoadMoreOutcome::Discard);
    }

    #[test]
    fn recent_history_dedupes_and_caps() {
        let mut recent = Vec::new();
        for n in 0..MAX_RECENT + 2 {
            remember(&mut recent, &n.to_string());
        }
        remember(&mut recent, "5");
        assert_eq!(recent.len(), MAX_RECENT);
        assert_eq!(recent[0], "5");
        assert_eq!(recent.iter().filter(|term| *term == "5").count(), 1);
    }
}
