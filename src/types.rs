//! Shared application state and API schemas; this layer has no side effects.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Splash,
    Onboarding(u8),
    Start,
    Home,
    Search,
    Briefing,
    Issues,
    Login,
    Register,
    Terms,
    Interests,
    Saved,
    Comments,
    Thoughts,
    Notifications,
    Rewards,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Article {
    pub id:            i64,
    pub title:         String,
    pub url:           String,
    pub provider:      String,
    pub category:      String,
    pub published_at:  String,
    #[serde(default)]
    pub summary:       Option<String>,
    #[serde(default)]
    pub ai_generated:  bool,
    #[serde(default)]
    pub summary_model: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Issue {
    pub id:            i64,
    pub title:         String,
    pub category:      String,
    pub updated_at:    i64,
    pub summary:       Option<String>,
    pub ai_generated:  bool,
    pub summary_model: Option<String>,
    pub articles:      Vec<Article>,
}

/// Returns summary text only when the API marks it as generated and supplies
/// nonblank text.
pub fn visible_summary(summary: Option<&str>, ai_generated: bool) -> Option<&str> {
    match (summary, ai_generated) {
        (Some(text), true) if !text.trim().is_empty() => Some(text),
        _ => None,
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Items<T> {
    pub items: Vec<T>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Auth {
    pub token: String,
}

pub const CATEGORIES: [&str; 8] = [
    "정치",
    "사회",
    "경제",
    "국제",
    "환경",
    "과학·기술",
    "교육",
    "문화",
];

#[cfg(test)]
mod tests {
    use super::{CATEGORIES, visible_summary};

    #[test]
    fn categories_match_the_shared_eight_category_contract() {
        assert_eq!(
            CATEGORIES,
            [
                "정치",
                "사회",
                "경제",
                "국제",
                "환경",
                "과학·기술",
                "교육",
                "문화"
            ]
        );
    }

    #[test]
    fn summary_is_visible_only_when_present_and_marked_generated() {
        assert_eq!(
            visible_summary(Some("  핵심 요약  "), true),
            Some("  핵심 요약  ")
        );
        assert_eq!(visible_summary(None, true), None);
        assert_eq!(visible_summary(Some("요약"), false), None);
        assert_eq!(visible_summary(Some("  "), true), None);
    }
}
