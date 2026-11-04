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
  OpinionMap,
  #[allow(dead_code)] // Reserved for deferred issue-detail navigation.
  Issues,
  Login,
  Register,
  Terms,
  Interests,
  Saved,
  ActivityComments,
  Comments,
  Thoughts,
  Settings,
  #[allow(dead_code)] // Figma marks notification behavior as additional scope.
  Notifications,
  #[allow(dead_code)] // Figma attendance-reward policy is undecided.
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
  pub id: i64,
  pub title: String,
  pub category: String,
  pub updated_at: i64,
  pub summary: Option<String>,
  pub ai_generated: bool,
  pub summary_model: Option<String>,
  #[serde(default)]
  pub comment_count: u32,
  #[serde(default)]
  pub recommendation_interest: Option<String>,
  pub articles: Vec<Article>,
  /// Cached AI briefing; present on `/v1/issues/:id`, optional on list items.
  #[serde(default)]
  pub briefing: Option<BriefingData>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BriefingData {
  pub body:         Vec<String>,
  pub unconfirmed:  Vec<String>,
  pub perspectives: Vec<BriefingPerspective>,
  pub related:      Vec<Article>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BriefingPerspective {
  pub name:        String,
  pub keyword:     String,
  pub claim:       String,
  pub evidence:    String,
  pub alternative: Option<String>,
  pub source_ref:  i64,
}

/// One row of `GET /v1/me/blocks` (Figma IA26 차단 목록).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BlockedUser {
  pub user_id:    i64,
  pub nickname:   String,
  pub created_at: i64,
}

/// `GET/PUT /v1/me/profile`: the account's public nickname, separate from the
/// email. It is non-unique and defaults to a neutral value on the server.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ProfileNickname {
  pub nickname: String,
}

/// `GET/PUT /v1/me/recommendation`: whether interest-based personalization is
/// applied to the feed's recommended order and the recommendation reason.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct RecommendationSettings {
  pub personalization: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ActivitySavedIssue {
  #[serde(flatten)]
  pub issue:    Issue,
  pub issue_id: Option<i64>,
  pub saved_at: Option<i64>,
  pub is_new:   bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ThoughtAnswer {
  pub kind:  String,
  pub value: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ThoughtPayload {
  pub issue_id: i64,
  pub q1:       Option<ThoughtAnswer>,
  pub q2_text:  String,
  pub q3:       ThoughtAnswer,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ThoughtRecord {
  pub id:         i64,
  pub issue_id:   Option<i64>,
  pub article_id: Option<i64>,
  pub q1:         Option<ThoughtAnswer>,
  pub q2_text:    Option<String>,
  pub q3:         Option<ThoughtAnswer>,
  pub body:       String,
  pub created_at: i64,
  pub updated_at: i64,
  pub title:      String,
  pub q1_options: Vec<String>,
  pub is_private: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ActivityComment {
  pub id:             i64,
  pub issue_id:       Option<i64>,
  pub article_id:     i64,
  pub parent_id:      Option<i64>,
  pub issue_title:    String,
  pub body:           String,
  pub created_at:     i64,
  pub edited_at:      Option<i64>,
  pub reaction_count: u32,
  pub reply_count:    u32,
  pub reacted:        bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct HomeFeed {
  pub items:             Vec<Issue>,
  pub new_issue_count:   usize,
  pub last_home_view_at: Option<i64>,
  pub snapshot_at:       i64,
  pub interests:         Vec<String>,
  pub has_more:          bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct HomeViewUpdated {
  pub last_home_view_at: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct IssueHeader {
  pub title:        String,
  pub category:     String,
  pub updated_at:   i64,
  pub source_count: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct OpinionMapGroup {
  pub id:          String,
  pub name:        String,
  pub count:       u32,
  pub percent:     u32,
  pub core_claim:  String,
  pub reasons:     Vec<String>,
  pub comment_ids: Vec<i64>,
  pub mine:        bool,
  #[serde(default)]
  pub my_comment:  Option<OpinionMapComment>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct OpinionMapComment {
  pub id:         i64,
  pub body:       String,
  pub mine:       bool,
  pub created_at: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct OpinionMapResponse {
  pub state:                String,
  pub header:               IssueHeader,
  pub public_comment_count: u32,
  pub analyzed_at:          Option<i64>,
  pub groups:               Vec<OpinionMapGroup>,
  pub comments:             Vec<OpinionMapComment>,
  pub has_more_comments:    bool,
  pub cached:               bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct OpinionMapIntersection {
  pub group_a:       String,
  pub group_b:       String,
  pub common_points: Vec<String>,
  pub divergence:    String,
  pub page:          u32,
  pub pages:         u32,
  pub none:          bool,
}

// ── Comment types (Figma Comments section 4091:13932) ──────────────

/// Top-level or reply comment from the API.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Comment {
  pub id:             i64,
  #[serde(default)]
  pub article_id:     i64,
  #[serde(default)]
  pub parent_id:      Option<i64>,
  #[serde(default, alias = "nickname")]
  pub author:         String,
  // NOTE: the API sends both `user_id` and `author_id` with the same
  // value (toComment, adapters/comments.ts:81), so no alias here — a
  // serde alias would see the pair as a duplicate field and reject the
  // whole response.
  #[serde(default)]
  pub author_id:      Option<i64>,
  pub body:           String,
  #[serde(default)]
  pub toned_body:     Option<String>,
  pub created_at:     i64,
  #[serde(default)]
  pub edited_at:      Option<i64>,
  #[serde(default)]
  pub deleted:        bool,
  #[serde(default)]
  pub reaction_count: u32,
  #[serde(default)]
  pub reply_count:    u32,
  #[serde(default)]
  pub reacted:        bool,
  #[serde(default)]
  pub mine:           bool,
  #[serde(default)]
  pub toned:          bool,
  #[serde(default)]
  pub tone_flagged:   bool,
  #[serde(default)]
  pub cluster:        Option<String>,
  #[serde(default)]
  pub replies:        Vec<Comment>,
}

/// Sort order for comment listing.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum CommentSort {
  #[default]
  #[serde(rename = "latest")]
  Newest,
  #[serde(rename = "reactions")]
  Reactions,
  #[serde(rename = "diverse")]
  Diverse,
}

/// Report reason variant.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReportReason {
  #[serde(rename = "스팸·광고")]
  Spam,
  #[serde(rename = "인신공격·괴롭힘")]
  Harassment,
  #[serde(rename = "허위 정보")]
  Misinformation,
  #[serde(rename = "혐오 표현")]
  HateSpeech,
  #[serde(rename = "욕설·비하")]
  Insult,
  #[serde(rename = "개인정보 노출")]
  PersonalInformation,
  #[serde(rename = "기타")]
  Other,
}

/// Reaction type on comments.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct CommentReaction {
  pub reacted: bool,
  pub count:   u32,
}

/// A server-generated or fixed phrase for the M07 suggestion sheet.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SuggestionPhrase {
  pub label: String,
  pub text:  String,
}

/// Payload for posting/editing a comment.
#[derive(Clone, Debug, Serialize)]
pub struct CommentPayload {
  pub body:      String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub parent_id: Option<i64>,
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
  use super::{CATEGORIES, Issue, visible_summary};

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

  #[test]
  fn legacy_public_issue_payload_defaults_home_metadata() {
    let issue: Issue = serde_json::from_str(r#"{"id":1,"title":"이슈","category":"정치","updated_at":1,"summary":null,"ai_generated":false,"summary_model":null,"articles":[]}"#).unwrap();
    assert_eq!(issue.comment_count, 0);
    assert_eq!(issue.recommendation_interest, None);
    assert_eq!(issue.briefing, None);
  }

  #[test]
  fn issue_detail_payload_parses_the_cached_briefing() {
    let issue: Issue = serde_json::from_str(
      r#"{"id":7,"title":"이슈","category":"정치","updated_at":9,"summary":"요약","ai_generated":true,
          "summary_model":"m","comment_count":2,"recommendation_interest":null,"articles":[],
          "briefing":{"body":["본문"],"unconfirmed":["미확인"],
          "perspectives":[{"name":"A","keyword":"k","claim":"주장","evidence":"근거","alternative":null,"source_ref":3}],
          "related":[{"id":3,"title":"관련","url":"https://x","provider":"P","category":"정치","published_at":"2026-11-01T00:00:00Z"}]}}"#,
    )
    .unwrap();
    let briefing = issue.briefing.expect("briefing parsed");
    assert_eq!(briefing.body, vec!["본문".to_owned()]);
    assert_eq!(briefing.unconfirmed, vec!["미확인".to_owned()]);
    assert_eq!(briefing.perspectives[0].source_ref, 3);
    assert_eq!(briefing.related[0].id, 3);
  }
}
