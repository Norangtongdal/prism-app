//! Shared application state and API schemas; this layer has no side effects.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
  Splash,
  Onboarding(u8),
  Nickname,
  Home,
  Search,
  Briefing,
  OpinionMap,
  #[allow(dead_code)] // Reserved for deferred issue-detail navigation.
  Issues,
  // MVP D2: the start/login/register/interests screens are kept for the
  // post-deadline deletion pass but are no longer reachable from any path.
  #[allow(dead_code)]
  Start,
  #[allow(dead_code)]
  Login,
  #[allow(dead_code)]
  Register,
  /// Onboarding consent screen (MVP D5).
  Terms,
  #[allow(dead_code)]
  Interests,
  Saved,
  ActivityComments,
  Comments,
  Thoughts,
  Settings,
  /// Static in-app policy document (MVP G).
  Document(DocKind),
  #[allow(dead_code)] // Figma marks notification behavior as additional scope.
  Notifications,
  #[allow(dead_code)] // Figma attendance-reward policy is undecided.
  Rewards,
}

/// Static documents reachable from Settings → 약관·정책 (Figma 8010:1088).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocKind {
  Terms,
  Privacy,
  Licenses,
}

impl DocKind {
  pub fn title(self) -> &'static str {
    match self {
      Self::Terms => "이용약관",
      Self::Privacy => "개인정보 처리방침",
      Self::Licenses => "오픈소스 라이선스",
    }
  }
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
  /// Representative photo for the item (prism-api `articles.image_url` or a
  /// related-item snapshot); rendered as the related-card thumbnail when present.
  #[serde(default)]
  pub image_url:     Option<String>,
  /// Video page URL (prism-api `articles.video_url`, migration 0031): its
  /// presence marks the related item as a video.
  #[serde(default)]
  pub video_url:     Option<String>,
}

/// Structured report generated from the 10%-sentence-removed copy
/// (prism-api DEC-261116-article-rewrite-pipeline-4a7e). Rendered inside a
/// collapsed details element so it never displaces the rewritten article.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ArticleRewriteReport {
  pub summary:     String,
  pub key_points:  Vec<String>,
  pub context:     String,
  #[serde(default)]
  pub unconfirmed: Vec<String>,
}

/// Derived AI rewrite: the rewritten article plus the report that produced it.
/// The API never includes the crawled source body here.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ArticleRewrite {
  pub report:             ArticleRewriteReport,
  pub body:               Vec<String>,
  pub model:              String,
  pub created_at:         i64,
  pub removed_sentences:  i64,
  pub eligible_sentences: i64,
}

/// `/v1/articles/:id` response: the list contract plus the derived rewrite,
/// which is `None` until the pipeline has produced one.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ArticleDetail {
  #[serde(flatten)]
  pub article: Article,
  #[serde(default)]
  pub rewrite: Option<ArticleRewrite>,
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
  /// Source-add history by crawl hour, newest first (MVP 4-6 업데이트 이력).
  #[serde(default)]
  pub updates: Vec<IssueUpdate>,
  /// Representative photo (8010:156): the earliest-published article's image on the observed
  /// Daum image hosts, or `None` (no thumbnail is shown). See the API DEC for the rule.
  #[serde(default)]
  pub image_url: Option<String>,
  /// 4-6 변경 내용 (8010:5292): one AI sentence for the latest update; `None` when omitted.
  #[serde(default)]
  pub change_note: Option<String>,
}

/// One 업데이트 row: `source_count` sources were added during the hour at `at`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct IssueUpdate {
  pub at: i64,
  pub source_count: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BriefingData {
  pub body:         Vec<String>,
  pub unconfirmed:  Vec<String>,
  pub perspectives: Vec<BriefingPerspective>,
  /// Q3 choices for "다른 입장에서 우려할 점" from the prism-api issue briefing `concerns`; absent in older payloads.
  #[serde(default)]
  pub concerns:     Vec<String>,
  pub related:      Vec<Article>,
  /// 오늘의 질문 (prism-api briefing screen schema). `null` in older cached briefings.
  #[serde(default)]
  pub question:     Option<String>,
  /// 30초 상황 정리: numbered items — what happened, how far it spread, then the
  /// response under way; `null` in older cached briefings.
  #[serde(default)]
  pub facts:        Option<Vec<String>>,
  #[serde(default)]
  pub fact_titles: Vec<String>,
  #[serde(default)]
  pub related_reasons: Vec<RelatedReason>,
  /// 영향 rows for 누구에게 어떤 영향이 있을까요?: each `situation` is a group of
  /// affected people and its three notes are that person's standpoint; `null` in
  /// older cached briefings.
  #[serde(default, deserialize_with = "optional_impact_section")]
  pub impacts:      Option<Vec<BriefingImpact>>,
  /// 내 생각 정리 v2 step-1 options (prism-api `briefing.thought_start`); `null` in older cached briefings.
  #[serde(default)]
  pub thought_start: Option<BriefingThoughtStart>,
}

/// Why the related article with this ID is relevant.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct RelatedReason {
  pub id: i64,
  pub reason: String,
}

/// The pre-generated step-1 question and its four issue options.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BriefingThoughtStartClue {
  pub label: String,
  #[serde(default)]
  pub desc:  Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BriefingThoughtStart {
  pub question: String,
  pub issues:   Vec<String>,
  /// Step-1 "아직 잘 모르겠어요" clues (authored flows only); empty on AI issues.
  #[serde(default)]
  pub clues:    Vec<BriefingThoughtStartClue>,
}

/// One 영향 row: how an issue may touch one group of people (for example 수험생).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BriefingImpact {
  pub situation: String,
  pub change:    String,
  pub worry:     String,
  pub unknown:   String,
}

fn optional_impact_section<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where D: serde::Deserializer<'de>, T: Deserialize<'de> {
  #[derive(Deserialize)]
  #[serde(untagged)]
  enum Row<T> { Parsed(T), Unusable(serde::de::IgnoredAny) }
  #[derive(Deserialize)]
  #[serde(untagged)]
  enum Section<T> { Rows(Vec<Row<T>>), Unusable(serde::de::IgnoredAny) }
  Ok(match Section::deserialize(deserializer)? {
    Section::Rows(rows) => Some(rows.into_iter().filter_map(|r| match r {
      Row::Parsed(row) => Some(row),
      Row::Unusable(_) => None,
    }).collect()),
    Section::Unusable(_) => None,
  })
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

/// Step-1 answer sent to `thought-next`, with the optional clue index that
/// routes an "아직 잘 모르겠어요" answer (prism-api `answers.step1.clue`).
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ThoughtAnswerWithClue {
  pub kind:  String,
  pub value: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub clue:  Option<u8>,
}

impl From<&ThoughtAnswer> for ThoughtAnswerWithClue {
  fn from(answer: &ThoughtAnswer) -> Self {
    Self { kind: answer.kind.clone(), value: answer.value.clone(), clue: None }
  }
}

/// Step-2 answer. `clue` is always sent (null unless the "아직 모르겠어요" keyword is chosen).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ThoughtStep2Answer {
  pub keywords: Vec<String>,
  pub text:     String,
  pub clue:     Option<String>,
}

/// Step-3 answer. `clue` is optional for compatibility with existing records.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ThoughtStep3Answer {
  pub keywords: Vec<String>,
  pub text:     String,
  #[serde(default)]
  pub clue:     Option<String>,
}

/// The adaptive v2 answers (內 생각 정리 v2) as stored and sent to the API.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ThoughtFlowAnswers {
  pub step1: ThoughtAnswer,
  pub step2: ThoughtStep2Answer,
  pub step3: ThoughtStep3Answer,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ThoughtFlowV2 {
  pub answers: ThoughtFlowAnswers,
  pub draft:   String,
}

/// `POST /v1/me/thoughts` and `PATCH /v1/me/thoughts/:id` body for a v2 thought.
#[derive(Clone, Debug, Serialize)]
pub struct SkippedThoughtPayload {
  pub issue_id: i64,
  pub mode:     String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ThoughtV2Payload {
  pub issue_id:   i64,
  pub thought_v2: ThoughtFlowV2,
  /// Demo alignment: how the user finished the sheet. The API stores it beside
  /// the v2 record so 내 활동 can show the badge.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub mode:          Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub draft_initial: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub draft_final:   Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub draft_source:  Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub draft_form:    Option<u8>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ThoughtNextAnswers {
  pub step1: ThoughtAnswerWithClue,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub step2: Option<ThoughtStep2Answer>,
}

/// `POST /v1/ai/thought-next`: step 2 sends step 1 only; step 3 also sends step 2.
#[derive(Clone, Debug, Serialize)]
pub struct ThoughtNextRequest {
  pub issue_id: i64,
  pub step:     u8,
  pub answers:  ThoughtNextAnswers,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ThoughtNextResponse {
  pub question: String,
  pub keywords: Vec<String>,
  pub clues:    Vec<String>,
  pub fallback: bool,
  /// Step-1 clue context shown in the step 2/3 box (authored flows).
  #[serde(default)]
  pub description:       Option<String>,
  /// Chosen step-2 clue context shown in the step 3 box (authored flows).
  #[serde(default)]
  pub clue_description:  Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct BoothDraftRequest {
  pub answers: ThoughtFlowAnswers,
  pub issue_id: i64,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub issue_title: Option<String>,
  pub lines: Vec<DraftAnswerLine>,
  /// One of the five demo draft forms; the server resolves it and returns the same form.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub form: Option<u8>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DraftAnswerLine {
  pub q: String,
  pub a: String,
}

/// `POST /v1/ai/thought-draft`: the AI draft of a v2 thought.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ThoughtDraftResponse {
  pub draft:    String,
  pub fallback: bool,
  #[serde(default)]
  pub source:   Option<String>,
  #[serde(default)]
  pub form:     Option<u8>,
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
  /// Briefing concerns offered for Q3; absent on payloads from before the concerns contract.
  #[serde(default)]
  pub q3_options: Vec<String>,
  /// 내 생각 정리 v2 answers and draft; `null` for legacy thoughts.
  #[serde(default)]
  pub thought_v2: Option<ThoughtFlowV2>,
  /// Demo alignment: comment_draft|private|skipped and the draft snapshots.
  #[serde(default)]
  pub mode: String,
  #[serde(default)]
  pub draft_source: Option<String>,
  #[serde(default)]
  pub draft_form: Option<u8>,
  pub is_private: bool,
}

/// `GET /v1/nickname/check` result (demo 2–12자 + suggestions).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct NicknameCheck {
  pub available: bool,
  #[serde(default)]
  pub error: String,
  #[serde(default)]
  pub suggestions: Vec<String>,
}

/// One normal-app behaviour event (`POST /v1/events`).
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct AppEvent {
  pub article: String,
  pub step:    String,
  pub action:  String,
  pub value:   String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AppEventsPayload {
  pub events: Vec<AppEvent>,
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
  /// Older APIs send SQLite's `0`/`1` here instead of a boolean.
  #[serde(deserialize_with = "bool_or_int")]
  pub reacted:        bool,
}

fn bool_or_int<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
  #[derive(Deserialize)]
  #[serde(untagged)]
  enum Flag { Bool(bool), Int(i64) }
  Ok(match Flag::deserialize(deserializer)? {
    Flag::Bool(value) => value,
    Flag::Int(value) => value != 0,
  })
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
  /// Points comments from several groups share, with their evidence counts
  /// (DEC-261202-common-ground); empty on older servers or when none is found.
  #[serde(default)]
  pub common_ground:        Vec<OpinionCommonGround>,
  /// Pairs that genuinely intersect, so the map can open the first one.
  #[serde(default)]
  pub intersections:        Vec<OpinionMapPairRef>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct OpinionMapPairRef {
  pub group_a: String,
  pub group_b: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct OpinionCommonGround {
  pub point:         String,
  pub comment_count: u32,
  pub group_count:   u32,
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

/// Payload for posting/editing a comment.
#[derive(Clone, Debug, Serialize)]
pub struct CommentPayload {
  pub body:      String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub parent_id: Option<i64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub from_draft: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub draft_edited: Option<bool>,
}

/// Returns summary text only when the API marks it as generated and supplies
/// nonblank text.
pub fn visible_summary(summary: Option<&str>, ai_generated: bool) -> Option<&str> {
  match (summary, ai_generated) {
    (Some(text), true) if !text.trim().is_empty() => Some(text),
    _ => None,
  }
}

/// Returns a rewrite only when it is renderable: at least two nonblank
/// paragraphs and a nonblank report summary. Anything else falls back to the
/// "아직 없습니다" state instead of rendering an empty section.
pub fn visible_rewrite(rewrite: Option<&ArticleRewrite>) -> Option<&ArticleRewrite> {
  rewrite.filter(|value| {
    value.body.len() >= 2
      && value.body.iter().all(|paragraph| !paragraph.trim().is_empty())
      && !value.report.summary.trim().is_empty()
  })
}

#[derive(Clone, Debug, Deserialize)]
pub struct Items<T> {
  pub items: Vec<T>,
}

/// One published notice from `GET /v1/notices`. The body is plain text and is
/// always rendered as text, never as HTML. Unknown fields are ignored.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Notice {
  pub id:         i64,
  pub title:      String,
  pub body:       String,
  /// The server sends `0` or `1`; pinned is display metadata only.
  #[serde(default)]
  pub pinned:     i64,
  #[serde(default)]
  pub created_at: i64,
  #[serde(default)]
  pub updated_at: i64,
}

impl Notice {
  pub fn is_pinned(&self) -> bool { self.pinned != 0 }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Auth {
  pub token: String,
}

/// Categories the app shows (DEC-261202-active-categories); the API keeps the
/// full eight-category taxonomy only for stored data.
pub const CATEGORIES: [&str; 3] = ["사회", "과학·기술", "교육"];

#[cfg(test)]
mod tests {
  use super::{
    ArticleDetail, BriefingData, CATEGORIES, Issue, visible_rewrite, visible_summary,
  };

  #[test]
  fn activity_comment_accepts_a_boolean_or_sqlite_flag() {
    let row = |reacted: &str| format!(r#"{{"id":1,"issue_id":2,"article_id":3,"parent_id":null,"issue_title":"이슈","body":"댓글",
      "created_at":10,"edited_at":null,"reaction_count":0,"reply_count":0,"reacted":{reacted}}}"#);
    for (raw, expected) in [("0", false), ("1", true), ("false", false), ("true", true)] {
      let parsed: super::ActivityComment = serde_json::from_str(&row(raw)).unwrap();
      assert_eq!(parsed.reacted, expected, "{raw}");
    }
  }

  #[test]
  fn categories_match_the_active_category_contract() {
    assert_eq!(CATEGORIES, ["사회", "과학·기술", "교육"]);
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
  fn issue_payload_parses_update_history_and_defaults_it_when_absent() {
    let with_history: Issue = serde_json::from_str(r#"{"id":1,"title":"이슈","category":"정치","updated_at":1,"summary":null,"ai_generated":false,"summary_model":null,"articles":[],"updates":[{"at":7200,"source_count":2}]}"#).unwrap();
    assert_eq!(with_history.updates, vec![crate::types::IssueUpdate { at: 7200, source_count: 2 }]);
    let legacy: Issue = serde_json::from_str(r#"{"id":1,"title":"이슈","category":"정치","updated_at":1,"summary":null,"ai_generated":false,"summary_model":null,"articles":[]}"#).unwrap();
    assert!(legacy.updates.is_empty());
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
    assert!(briefing.concerns.is_empty());
  }

  #[test]
  fn briefing_payload_parses_the_screen_fields_and_old_cache_nulls() {
    let fresh: BriefingData = serde_json::from_str(
      r#"{"body":[],"unconfirmed":[],"perspectives":[],"related":[],
          "question":"무엇을 살펴볼까요?","facts":["사실 1","사실 2"],
          "impacts":[{"situation":"직장인","change":"c","worry":"w","unknown":"u"}],
           "thought_start":null}"#,
    )
    .unwrap();
    assert_eq!(fresh.question.as_deref(), Some("무엇을 살펴볼까요?"));
    assert_eq!(fresh.facts.as_ref().map(Vec::len), Some(2));
    assert_eq!(fresh.impacts.as_ref().map(|items| items[0].situation.as_str()), Some("직장인"));

    // Old cached briefings return the screen fields as null, and absent keys default the same way.
    let old: BriefingData = serde_json::from_str(
      r#"{"body":["본문"],"unconfirmed":[],"perspectives":[],"related":[],
           "question":null,"facts":null,"impacts":null,"applies_to":"레거시 캐시 키"}"#,
    )
    .unwrap();
    assert_eq!(old.question, None);
    assert_eq!(old.facts, None);
    assert_eq!(old.impacts, None);
    assert_eq!(old.body, vec!["본문".to_owned()]);
    let absent: BriefingData =
      serde_json::from_str(r#"{"body":[],"unconfirmed":[],"perspectives":[],"related":[]}"#).unwrap();
    assert_eq!(absent.impacts, None);
  }

  #[test]
  fn briefing_payload_parses_concerns_when_present() {
    let briefing: BriefingData = serde_json::from_str(
      r#"{"body":["본문"],"unconfirmed":[],"perspectives":[],"concerns":["상권 영향","도로 혼잡"],"related":[]}"#,
    )
    .unwrap();
    assert_eq!(briefing.concerns, vec!["상권 영향".to_owned(), "도로 혼잡".to_owned()]);
  }

  #[test]
  fn article_detail_flattens_the_list_contract_and_parses_the_rewrite() {
    let detail: ArticleDetail = serde_json::from_str(
      r#"{"id":5,"title":"기사","url":"https://v.daum.net/v/5","provider":"Daum","category":"정치",
          "published_at":"2026-11-16T09:00:00Z","summary":null,"ai_generated":false,"summary_model":null,
          "rewrite":{"report":{"summary":"보고서 요약","key_points":["요점1","요점2"],"context":"배경","unconfirmed":["미확인"]},
          "body":["첫 문단","둘째 문단"],"model":"test/model","created_at":7,"removed_sentences":1,"eligible_sentences":10}}"#,
    )
    .unwrap();
    assert_eq!(detail.article.id, 5);
    assert_eq!(detail.article.title, "기사");
    let rewrite = detail.rewrite.expect("rewrite parsed");
    assert_eq!(rewrite.body, vec!["첫 문단".to_owned(), "둘째 문단".to_owned()]);
    assert_eq!(rewrite.report.key_points.len(), 2);
    assert_eq!(rewrite.removed_sentences, 1);
    assert_eq!(rewrite.eligible_sentences, 10);
  }

  #[test]
  fn article_detail_defaults_a_missing_rewrite_to_none() {
    let detail: ArticleDetail = serde_json::from_str(
      r#"{"id":6,"title":"기사","url":"https://v.daum.net/v/6","provider":"Daum","category":"정치",
          "published_at":"2026-11-16T09:00:00Z","summary":null,"ai_generated":false,"summary_model":null,"rewrite":null}"#,
    )
    .unwrap();
    assert_eq!(detail.rewrite, None);
  }

  #[test]
  fn rewrite_is_visible_only_with_two_nonblank_paragraphs_and_a_summary() {
    let rewrite: super::ArticleRewrite = serde_json::from_str(
      r#"{"report":{"summary":"요약","key_points":["a","b"],"context":"배경","unconfirmed":[]},
          "body":["첫 문단","둘째 문단"],"model":"m","created_at":1,"removed_sentences":1,"eligible_sentences":10}"#,
    )
    .unwrap();
    assert!(visible_rewrite(Some(&rewrite)).is_some());

    let mut single = rewrite.clone();
    single.body = vec!["한 문단".to_owned()];
    assert!(visible_rewrite(Some(&single)).is_none());

    let mut blank = rewrite.clone();
    blank.body = vec!["첫 문단".to_owned(), "  ".to_owned()];
    assert!(visible_rewrite(Some(&blank)).is_none());

    let mut unsummarized = rewrite.clone();
    unsummarized.report.summary = " ".to_owned();
    assert!(visible_rewrite(Some(&unsummarized)).is_none());
    assert!(visible_rewrite(None).is_none());
  }
}

#[cfg(test)]
mod notice_parse_tests {
  use super::{Items, Notice};

  #[test]
  fn notice_payload_parses_pinned_as_integer_and_ignores_unknown_fields() {
    let body: Items<Notice> = serde_json::from_str(
      r#"{"items":[{"id":1,"title":"점검 안내","body":"본문","pinned":1,"created_at":2,"updated_at":3,"extra":"무시"}]}"#,
    )
    .unwrap();
    let notice = &body.items[0];
    assert_eq!(notice.title, "점검 안내");
    assert!(notice.is_pinned());
    let unpinned: Notice = serde_json::from_str(r#"{"id":2,"title":"t","body":"b","pinned":0}"#).unwrap();
    assert!(!unpinned.is_pinned());
    assert_eq!(unpinned.created_at, 0);
  }

  #[test]
  fn notice_body_keeps_markup_as_plain_text() {
    let notice: Notice = serde_json::from_str(r#"{"id":3,"title":"t","body":"<img src=x onerror=alert(1)>"}"#).unwrap();
    assert_eq!(notice.body, "<img src=x onerror=alert(1)>");
  }

  #[test]
  fn notice_without_required_fields_is_rejected() {
    assert!(serde_json::from_str::<Notice>(r#"{"id":4,"title":"제목만"}"#).is_err());
  }
}
