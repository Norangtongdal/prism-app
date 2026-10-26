//! Shared application state and API schemas; this layer has no side effects.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Splash,
    Onboarding(u8),
    Home,
    Search,
    Briefing,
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
    pub id: i64,
    pub title: String,
    pub url: String,
    pub provider: String,
    pub category: String,
    pub published_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Items<T> {
    pub items: Vec<T>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Auth {
    pub token: String,
}

pub const CATEGORIES: [&str; 8] = ["정치", "경제", "사회", "국제", "IT과학", "문화", "생활", "스포츠"];

#[cfg(test)]
mod tests {
    use super::CATEGORIES;

    #[test]
    fn categories_match_the_shared_eight_category_contract() {
        assert_eq!(
            CATEGORIES,
            ["정치", "경제", "사회", "국제", "IT과학", "문화", "생활", "스포츠"]
        );
    }
}
