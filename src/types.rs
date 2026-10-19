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

pub const CATEGORIES: [&str; 5] = ["정치", "경제", "사회", "기술", "문화"];
