//! Issue data shared by the three issue-detail tabs (spec 4-1): 브리핑, 댓글,
//! 의견 지도 read one issue and do not refetch it when the tab changes. The
//! shell provides one cache and clears it on every Home visit, so a fresh visit
//! from Home always starts from a new feed.
use {crate::types::Issue, leptos::prelude::*};

#[derive(Clone, Copy)]
pub struct SharedIssueFeed(pub RwSignal<Option<Vec<Issue>>>);

impl SharedIssueFeed {
  pub fn new() -> Self { Self(RwSignal::new(None)) }

  /// The shared feed a tab should use: the shell's cache when it is provided,
  /// otherwise a private one (keeps tests and standalone mounts working).
  pub fn from_context() -> Self { use_context::<Self>().unwrap_or_else(Self::new) }

  pub fn clear(self) { self.0.set(None) }

  /// The cached list when it already contains `article_id`.
  pub fn holding(self, article_id: i64) -> Option<Vec<Issue>> {
    self.0.with_untracked(|cached| {
      cached
        .as_ref()
        .filter(|items| contains_article(items, article_id))
        .cloned()
    })
  }
}

pub fn contains_article(items: &[Issue], article_id: i64) -> bool {
  items
    .iter()
    .any(|issue| issue.articles.iter().any(|article| article.id == article_id))
}

/// The first issue page for a tab. A shared hit returns without a request; a
/// miss fetches once and shares the page so the other tabs reuse it. Failures
/// are not cached, so a retry always asks the server again.
pub async fn issues_for_article(
  shared: SharedIssueFeed,
  article_id: i64,
  token: Option<&str>,
) -> Result<Vec<Issue>, String> {
  if let Some(items) = shared.holding(article_id) {
    return Ok(items);
  }
  let items = crate::api::fetch_issues(token, 0).await?.items;
  shared.0.set(Some(items.clone()));
  Ok(items)
}

#[cfg(test)]
mod tests {
  use {super::contains_article, crate::types::{Article, Issue}};

  fn issue(id: i64, article_id: i64) -> Issue {
    Issue {
      id,
      title: "이슈".into(),
      category: "사회".into(),
      updated_at: 1,
      summary: None,
      ai_generated: false,
      summary_model: None,
      comment_count: 0,
      recommendation_interest: None,
      articles: vec![Article {
        id: article_id,
        url: "https://example.com".into(),
        title: "기사".into(),
        provider: "test".into(),
        category: "사회".into(),
        published_at: "today".into(),
        summary: None,
        ai_generated: false,
        summary_model: None,
        image_url: None,
        video_url: None,
      }],
      briefing: None,
      updates: vec![],
      image_url: None,
      change_note: None,
    }
  }

  #[test]
  fn a_shared_feed_serves_only_the_issues_that_hold_the_article() {
    let items = vec![issue(1, 10), issue(2, 20)];
    assert!(contains_article(&items, 20));
    assert!(!contains_article(&items, 30));
  }
}
