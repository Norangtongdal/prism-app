//! Plain-text rendering for API-provided AI summaries and safe source
//! attribution.

use {
    crate::types::{Article, visible_summary},
    leptos::prelude::*,
};

pub(super) fn safe_source(url: &str) -> Option<String> {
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
    match visible_summary(article.summary.as_deref(), article.ai_generated) {
        Some(summary) => {
            let source = safe_source(&article.url);
            view! { <section class="ai-summary" aria-label="AI 생성 기사 요약">
                <strong class="ai-label">"AI 생성 요약"</strong>
                <p>{summary.to_string()}</p>
                {source.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer">{article.provider.clone()} " 원문 보기 ↗"</a> })}
            </section> }.into_any()
        },
        None => {
            let source = safe_source(&article.url);
            view! { <div class="summary-unavailable">
                <p>"AI 요약이 없어 기사 제목과 출처 정보를 표시합니다."</p>
                {source.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer">{article.provider.clone()} " 원문 보기 ↗"</a> })}
            </div> }.into_any()
        },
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
        None => {
            view! { <p class="summary-unavailable">"AI 비교 요약이 없어 이슈 제목과 각 기사 정보를 표시합니다."</p> }
                .into_any()
        },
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
