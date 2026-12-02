//! Plain-text rendering for API-provided AI summaries and safe source
//! attribution. The derived AI rewrite is fetched lazily from
//! `/v1/articles/:id` when the reader opens it, so a list of cards never
//! issues one request per article.

use {
  crate::{
    api,
    types::{Article, ArticleRewrite, visible_rewrite, visible_summary},
  },
  leptos::{prelude::*, task::spawn_local},
};

/// Lazy-load state for the collapsible rewrite section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RewriteState {
  Idle,
  Loading,
  Ready(ArticleRewrite),
  Empty,
  Failed,
}

pub(crate) fn safe_source(url: &str) -> Option<String> {
  let rest = url.strip_prefix("https://")?;
  let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
  let (host, port) = authority
    .split_once(':')
    .map_or((authority, None), |(host, port)| (host, Some(port)));
  let valid_labels = host.split('.').all(|label| {
    !label.is_empty()
      && label.len() <= 63
      && label
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
      && label
        .as_bytes()
        .last()
        .is_some_and(u8::is_ascii_alphanumeric)
      && label
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
  });
  let valid_port = match port {
    None => true,
    Some(value) => value.parse::<u16>().is_ok_and(|port| port != 0),
  };
  let clean = !url
    .chars()
    .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '<' | '>' | '\\'));
  (clean && host.contains('.') && valid_labels && valid_port && !authority.contains('@')).then(|| url.to_string())
}

#[component]
pub fn ArticleSummary(article: Article) -> impl IntoView {
  let article_id = article.id;
  match visible_summary(article.summary.as_deref(), article.ai_generated) {
    Some(summary) => {
      let source = safe_source(&article.url);
      view! { <section class="ai-summary" aria-label="AI 생성 기사 요약">
                <strong class="ai-label">"AI 생성 요약"</strong>
                <p>{summary.to_string()}</p>
                {source.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer">{article.provider.clone()} " 원문 보기 ↗"</a> })}
                <ArticleRewriteSection article_id=article_id/>
            </section> }.into_any()
    },
    None => {
      let source = safe_source(&article.url);
      view! { <div class="summary-unavailable">
                <p>"AI 요약이 없어 기사 제목과 출처 정보를 표시합니다."</p>
                {source.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer">{article.provider.clone()} " 원문 보기 ↗"</a> })}
                <ArticleRewriteSection article_id=article_id/>
            </div> }.into_any()
    },
  }
}

/// Collapsible derived-rewrite section. Collapsed by default and fetched on
/// first open; the rewritten article keeps the original title and links back to
/// the source article through the card's "원문 보기 ↗" anchor.
#[component]
pub fn ArticleRewriteSection(article_id: i64) -> impl IntoView {
  let open = RwSignal::new(false);
  let state = RwSignal::new(RewriteState::Idle);
  let panel_id = format!("ai-rewrite-panel-{article_id}");
  let controls = panel_id.clone();
  let toggle = move |_| {
    let expanded = !open.get_untracked();
    open.set(expanded);
    // Only the first open (and a retry after failure) hits the API; a
    // collapse/reopen reuses the already loaded rewrite.
    if !expanded
      || !matches!(
        state.get_untracked(),
        RewriteState::Idle | RewriteState::Failed
      )
    {
      return;
    }
    state.set(RewriteState::Loading);
    spawn_local(async move {
      match api::fetch_article(article_id).await {
        Ok(detail) => {
          let next = match visible_rewrite(detail.rewrite.as_ref()) {
            Some(rewrite) => RewriteState::Ready(rewrite.clone()),
            None => RewriteState::Empty,
          };
          state.set(next);
        },
        Err(_) => state.set(RewriteState::Failed),
      }
    });
  };
  view! {
      <div class="ai-rewrite">
          <button type="button" class="ai-rewrite-toggle"
            aria-expanded=move || open.get().to_string() aria-controls=controls on:click=toggle>
              "AI 재작성 기사 보기"
          </button>
          <Show when=move || open.get()>
              <div class="ai-rewrite-panel" id=panel_id.clone()>
                  {move || match state.get() {
                      RewriteState::Idle => ().into_any(),
                      RewriteState::Loading => view! { <p role="status">"AI 재작성 기사를 불러오는 중…"</p> }.into_any(),
                      RewriteState::Failed => view! { <p role="status">"AI 재작성 기사를 불러오지 못했습니다."</p> }.into_any(),
                      RewriteState::Empty => view! { <p>"AI 재작성 기사가 아직 없습니다."</p> }.into_any(),
                      RewriteState::Ready(rewrite) => view! {
                          <section aria-label="AI 재작성 기사">
                              <strong class="ai-label">"AI 재작성 기사"</strong>
                              {rewrite.body.iter().map(|paragraph| view! { <p>{paragraph.clone()}</p> }).collect_view()}
                              <details class="ai-report">
                                  <summary>"AI 보고서 보기"</summary>
                                  <p>{rewrite.report.summary.clone()}</p>
                                  <ul>{rewrite.report.key_points.iter().map(|point| view! { <li>{point.clone()}</li> }).collect_view()}</ul>
                                  <p>{rewrite.report.context.clone()}</p>
                                  {(!rewrite.report.unconfirmed.is_empty()).then(|| view! {
                                      <div class="ai-report-unconfirmed">
                                          <strong>"확인되지 않은 내용"</strong>
                                          <ul>{rewrite.report.unconfirmed.iter().map(|item| view! { <li>{item.clone()}</li> }).collect_view()}</ul>
                                      </div>
                                  })}
                              </details>
                          </section>
                      }.into_any(),
                  }}
              </div>
          </Show>
      </div>
  }
}

#[component]
pub fn IssueSummary(summary: Option<String>, ai_generated: bool, articles: Vec<Article>) -> impl IntoView {
  let visible = visible_summary(summary.as_deref(), ai_generated);
  let sources = articles
    .into_iter()
    .filter_map(|article| safe_source(&article.url).map(|url| (url, article.provider, article.title)))
    .collect_view();
  match visible {
    Some(text) => view! { <section class="ai-summary issue-summary" aria-label="AI 생성 이슈 비교 요약">
        <strong class="ai-label">"AI 생성 다매체 비교 요약"</strong>
        <p>{text.to_string()}</p>
        <div class="summary-sources" aria-label="요약에 포함된 원문 출처">{sources}</div>
    </section> }
    .into_any(),
    None => view! { <p class="summary-unavailable">"AI 비교 요약이 없어 이슈 제목과 각 기사 정보를 표시합니다."</p> }
      .into_any(),
  }
}

#[cfg(test)]
mod tests {
  use super::safe_source;

  #[test]
  fn source_links_require_a_valid_https_authority() {
    assert!(safe_source("https://news.example.com/article").is_some());
    assert!(safe_source("https://news.example.com:443/article").is_some());
    assert!(safe_source("https://news..example/article").is_none());
    assert!(safe_source("https://news.example.com:/article").is_none());
    assert!(safe_source("https://news.example.com:70000/article").is_none());
    assert!(safe_source("https://user@news.example.com/article").is_none());
  }
}
