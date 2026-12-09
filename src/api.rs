//! Browser HTTP adapter. Tokens are never logged or placed in URLs.
use {
  gloo_net::http::Request,
  serde::{Serialize, de::DeserializeOwned},
};

#[derive(serde::Deserialize)]
struct ErrorBody {
  error: Option<String>,
}

/// Shown under the nickname input when the server rejects a duplicate
/// (`409 {"error":"nickname_taken"}`, DEC-261124-nickname-unique-a7d2).
pub const NICKNAME_TAKEN_MESSAGE: &str = "이미 사용 중인 닉네임이에요";

pub fn error_message(status: u16, code: Option<&str>) -> &'static str {
  match code {
    Some("nickname_taken") => NICKNAME_TAKEN_MESSAGE,
    Some("invalid_input") => "입력한 내용을 확인해 주세요.",
    Some("invalid_filter") => "검색어나 분야 필터를 확인해 주세요.",
    Some("invalid_credentials") => "이메일 또는 비밀번호를 다시 확인해 주세요.",
    Some("login_required") => "로그인 정보가 만료되었습니다. 다시 로그인해 주세요.",
    Some("account_unavailable") => "이미 사용 중인 이메일입니다.",
    Some("rate_limited") => "시도 횟수가 너무 많습니다. 잠시 뒤에 다시 시도해 주세요.",
    Some("not_found") => "요청한 기사나 콘텐츠를 찾을 수 없습니다.",
    Some("origin_denied") => "허용되지 않은 앱 연결입니다.",
    // Suspended accounts get this 403 on every write (comment, report, reaction, thought).
    Some("user_suspended") => "운영 정책에 따라 작성이 제한된 계정이에요.",
    _ if status >= 500 => "서버에 문제가 발생했습니다. 잠시 뒤 다시 시도해 주세요.",
    _ => "요청을 처리하지 못했습니다. 다시 시도해 주세요.",
  }
}

fn endpoint(path: &str) -> Result<String, String> {
  let base = option_env!("PRISM_API_URL").unwrap_or("https://prism.bdev.io");
  if !base.starts_with("https://") && base != "http://127.0.0.1:8787" {
    return Err("HTTPS API 주소가 필요합니다.".into());
  }
  Ok(format!("{base}{path}"))
}

/// A failed request that keeps its HTTP status, so one status (for example a 404
/// from an older server that lacks a route) can be treated as a normal state.
/// `status` is 0 when no HTTP response was received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestFailure {
  pub status:  u16,
  pub message: String,
}

fn failure(status: u16, message: &str) -> RequestFailure {
  RequestFailure {
    status,
    message: message.into(),
  }
}

pub async fn request<T: DeserializeOwned>(
  method: &str,
  path: &str,
  token: Option<&str>,
  payload: Option<&impl Serialize>,
) -> Result<T, String> {
  request_detailed(method, path, token, payload)
    .await
    .map_err(|failure| failure.message)
}

pub async fn request_detailed<T: DeserializeOwned>(
  method: &str,
  path: &str,
  token: Option<&str>,
  payload: Option<&impl Serialize>,
) -> Result<T, RequestFailure> {
  let session_generation = token.map(|_| crate::session::generation());
  let url = endpoint(path).map_err(|message| failure(0, &message))?;
  let mut builder = match method {
    "GET" => Request::get(&url),
    "POST" => Request::post(&url),
    "PUT" => Request::put(&url),
    "PATCH" => Request::patch(&url),
    "DELETE" => Request::delete(&url),
    _ => return Err(failure(0, "지원하지 않는 요청입니다.")),
  };
  if let Some(token) = token {
    builder = builder.header("Authorization", &format!("Bearer {token}"));
  }
  let req = if let Some(body) = payload {
    builder
      .json(body)
      .map_err(|_| failure(0, "요청을 만들지 못했습니다."))?
  } else {
    builder
      .build()
      .map_err(|_| failure(0, "요청을 만들지 못했습니다."))?
  };
  let response = req
    .send()
    .await
    .map_err(|_| failure(0, "네트워크에 연결할 수 없습니다. 다시 시도해 주세요."))?;
  let status = response.status();
  if !response.ok() {
    let code = response
      .json::<ErrorBody>()
      .await
      .ok()
      .and_then(|body| body.error);
    if status == 401 && token.is_some() {
      if let (Some(generation), Some(token)) = (session_generation, token) {
        crate::session::notify_expired(generation, token);
      }
    }
    return Err(RequestFailure {
      status,
      message: error_message(status, code.as_deref()).into(),
    });
  }
  response
    .json::<T>()
    .await
    .map_err(|_| failure(status, "서버 응답을 읽을 수 없습니다."))
}

// ── Anonymous device identity (MVP A1) ─────────────────────────────

#[derive(serde::Serialize)]
struct AnonymousPayload<'a> {
  device_id: &'a str,
  nickname:  &'a str,
}

#[derive(serde::Deserialize)]
struct TokenBody {
  token: String,
}

/// Issues (or re-issues) the anonymous session token for this device. Re-calling
/// with the same device id returns the same account and a fresh token, so the
/// app never needs a login screen.
pub async fn anonymous_login(device_id: &str, nickname: &str) -> Result<String, String> {
  let body = request::<TokenBody>(
    "POST",
    "/v1/auth/anonymous",
    None,
    Some(&AnonymousPayload {
      device_id,
      nickname,
    }),
  )
  .await?;
  Ok(body.token)
}

/// `GET /v1/nickname/check`: availability plus up to three free suggestions
/// (demo 2–12자). The nickname screen checks before issuing the anonymous session.
pub async fn check_nickname(nickname: &str) -> Result<crate::types::NicknameCheck, String> {
  let path = format!("/v1/nickname/check?nickname={}", encode_query_component(nickname));
  request("GET", &path, None, None::<&()>).await
}

/// One batched behaviour-event post (`POST /v1/events`).
pub async fn post_events(events: &[crate::types::AppEvent], token: &str) -> Result<(), String> {
  let payload = crate::types::AppEventsPayload { events: events.to_vec() };
  let _: serde_json::Value = request("POST", "/v1/events", Some(token), Some(&payload)).await?;
  Ok(())
}

/// 내 생각 정리 v2 step 2/3 question and keyword/clue options (`POST /v1/ai/thought-next`).
pub async fn thought_next(
  payload: &crate::types::ThoughtNextRequest,
  token: &str,
) -> Result<crate::types::ThoughtNextResponse, String> {
  request("POST", "/v1/ai/thought-next", Some(token), Some(payload)).await
}

/// AI draft of the v2 thought from the answers (`POST /v1/ai/thought-draft`).
/// The completion step and 다듬기 send the answers as `lines`, plus the user's
/// current draft when they rewrite it (DEC-261208-ai-draft-refine).
pub async fn thought_draft(
  payload: &crate::types::BoothDraftRequest,
  token: &str,
) -> Result<crate::types::ThoughtDraftResponse, String> {
  request("POST", "/v1/ai/thought-draft", Some(token), Some(payload)).await
}

/// Saves a v2 thought privately (`POST /v1/me/thoughts`).
pub async fn skip_thought(issue_id: i64, token: &str) -> Result<(), String> {
  let payload = crate::types::SkippedThoughtPayload { issue_id, mode: "skipped".into() };
  let _: serde_json::Value = request("POST", "/v1/me/thoughts", Some(token), Some(&payload)).await?;
  Ok(())
}

pub async fn create_thought_v2(
  payload: &crate::types::ThoughtV2Payload,
  token: &str,
) -> Result<crate::types::ThoughtRecord, String> {
  request("POST", "/v1/me/thoughts", Some(token), Some(payload)).await
}

// ── Booth mode (DEC-261202-booth-mode) ─────────────────────────────

#[derive(Clone, Copy, Debug, Default, serde::Deserialize, PartialEq, Eq)]
pub struct BoothStatus {
  pub survey_at: Option<i64>,
}

#[derive(serde::Deserialize)]
struct BoothSurveyBody {
  submitted_at: i64,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct BoothEvent {
  pub step:   &'static str,
  pub action: &'static str,
  pub value:  String,
}

fn booth_path(issue_id: i64, action: &str) -> String { format!("/v1/booth/{issue_id}/{action}") }

/// This user's survey submission time for the booth issue.
pub async fn booth_status(issue_id: i64, token: &str) -> Result<BoothStatus, RequestFailure> {
  request_detailed("GET", &booth_path(issue_id, "me"), Some(token), None::<&()>).await
}

/// Submits the 1분 설문 answers; returns the first submission time.
pub async fn booth_survey(issue_id: i64, answers: &serde_json::Value, token: &str) -> Result<i64, String> {
  let payload = serde_json::json!({ "answers": answers });
  request::<BoothSurveyBody>("POST", &booth_path(issue_id, "survey"), Some(token), Some(&payload)).await.map(|body| body.submitted_at)
}

/// Behaviour events (best effort; failures are dropped by the caller).
pub async fn booth_events(issue_id: i64, events: &[BoothEvent], token: &str) -> Result<(), String> {
  let payload = serde_json::json!({ "events": events });
  request::<serde_json::Value>("POST", &booth_path(issue_id, "events"), Some(token), Some(&payload)).await.map(|_| ())
}

#[derive(serde::Deserialize)]
struct LatestVersionBody {
  latest: Option<String>,
}

/// Latest published app version (MVP G, Figma 8-14). `Ok(None)` means the API
/// has no value; any `Err` makes the caller show the current version only.
pub async fn fetch_latest_version() -> Result<Option<String>, String> {
  let response = request::<LatestVersionBody>("GET", "/v1/app/version", None, None::<&()>).await?;
  Ok(response.latest.filter(|latest| !latest.trim().is_empty()))
}

/// Published notices (`GET /v1/notices`, public, no auth), newest first as the
/// server orders them. The server is authoritative for order.
pub async fn fetch_notices() -> Result<Vec<crate::types::Notice>, String> {
  notices_or_empty(request_detailed::<crate::types::Items<crate::types::Notice>>("GET", "/v1/notices", None, None::<&()>).await)
}

/// A 404 means the server predates the notices route. That is an empty notice
/// list, not an error, so an older server never breaks the settings screen.
fn notices_or_empty(result: Result<crate::types::Items<crate::types::Notice>, RequestFailure>) -> Result<Vec<crate::types::Notice>, String> {
  match result {
    Ok(body) => Ok(body.items),
    Err(failure) if failure.status == 404 => Ok(Vec::new()),
    Err(failure) => Err(failure.message),
  }
}

// ── Comment operations ─────────────────────────────────────────────

/// Fetch comments for an article, with optional sort and pagination.
pub async fn fetch_comments(
  article_id: i64,
  token: Option<&str>,
  sort: &crate::types::CommentSort,
  tone_filter: bool,
) -> Result<crate::types::Items<crate::types::Comment>, String> {
  let sort_str = match sort {
    crate::types::CommentSort::Newest => "latest",
    crate::types::CommentSort::Reactions => "reactions",
    crate::types::CommentSort::Diverse => "diverse",
  };
  let path = format!("/v1/articles/{article_id}/comments?sort={sort_str}&tone_filter={tone_filter}");
  request("GET", &path, token, None::<&()>).await
}

/// Fetch issue metadata for the issue that owns a selected article.
pub async fn fetch_issues(
  token: Option<&str>,
  offset: usize,
) -> Result<crate::types::Items<crate::types::Issue>, String> {
  request("GET", &issues_list_path(offset), token, None::<&()>).await
}

/// `/v1/issues` list path; the API pages by issue (150 per page) and rejects
/// offsets above 10,000, which the pagination boundary never requests.
pub fn issues_list_path(offset: usize) -> String { format!("/v1/issues?offset={offset}") }

pub async fn fetch_saved_issues(token: &str) -> Result<crate::types::Items<crate::types::ActivitySavedIssue>, String> {
  request("GET", "/v1/me/saved-issues", Some(token), None::<&()>).await
}

pub async fn unsave_issue(
  issue_id: i64,
  token: &str,
) -> Result<crate::types::Items<crate::types::ActivitySavedIssue>, String> {
  request(
    "DELETE",
    &format!("/v1/issues/{issue_id}/saved"),
    Some(token),
    None::<&()>,
  )
  .await
}

pub async fn save_issue(
  issue_id: i64,
  token: &str,
) -> Result<crate::types::Items<crate::types::ActivitySavedIssue>, String> {
  request(
    "POST",
    &format!("/v1/issues/{issue_id}/saved"),
    Some(token),
    None::<&()>,
  )
  .await
}

pub async fn unsave_saved_article(
  article_id: i64,
  token: &str,
) -> Result<crate::types::Items<crate::types::ActivitySavedIssue>, String> {
  let _: serde_json::Value = request(
    "DELETE",
    &format!("/v1/me/saved/{article_id}"),
    Some(token),
    None::<&()>,
  )
  .await?;
  fetch_saved_issues(token).await
}

pub async fn fetch_my_comments(token: &str) -> Result<crate::types::Items<crate::types::ActivityComment>, String> {
  request("GET", "/v1/me/comments", Some(token), None::<&()>).await
}

pub async fn fetch_thoughts(token: &str) -> Result<crate::types::Items<crate::types::ThoughtRecord>, String> {
  request("GET", "/v1/me/thoughts", Some(token), None::<&()>).await
}

/// Replaces a v2 thought's answers and draft (`PATCH /v1/me/thoughts/:id`, complete v2 payload).
pub async fn update_thought_v2(
  id: i64,
  payload: &crate::types::ThoughtV2Payload,
  token: &str,
) -> Result<crate::types::ThoughtRecord, String> {
  request("PATCH", &format!("/v1/me/thoughts/{id}"), Some(token), Some(payload)).await
}

pub async fn update_thought(
  id: i64,
  payload: &crate::types::ThoughtPayload,
  token: &str,
) -> Result<crate::types::ThoughtRecord, String> {
  request(
    "PATCH",
    &format!("/v1/me/thoughts/{id}"),
    Some(token),
    Some(payload),
  )
  .await
}

pub async fn update_legacy_thought(id: i64, body: &str, token: &str) -> Result<crate::types::ThoughtRecord, String> {
  let payload = serde_json::json!({ "body": body });
  request(
    "PATCH",
    &format!("/v1/me/thoughts/{id}"),
    Some(token),
    Some(&payload),
  )
  .await
}

pub async fn delete_thought(id: i64, token: &str) -> Result<(), String> {
  let result: Result<serde_json::Value, String> = request(
    "DELETE",
    &format!("/v1/me/thoughts/{id}"),
    Some(token),
    None::<&()>,
  )
  .await;
  result.map(|_| ())
}

/// Shared percent-encoding for query components (moved from home_feed so
/// every request path builds its arguments in one layer).
pub(crate) fn encode_query_component(value: &str) -> String {
  let mut encoded = String::with_capacity(value.len());
  for byte in value.bytes() {
    if byte.is_ascii_alphanumeric()
      || matches!(
        byte,
        b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
      )
    {
      encoded.push(char::from(byte));
    } else {
      encoded.push_str(&format!("%{byte:02X}"));
    }
  }
  encoded
}

/// The single origin for `/v1/articles` search paths: the parent page-1
/// request and every offset load-more MUST build their request here, so all
/// pages of one search mean the same filter, term, sort and offset.
pub fn articles_search_path(filter: &str, term: &str, order: &str, offset: usize) -> String {
  format!(
    "/v1/articles?category={}&q={}&sort={}&offset={}",
    encode_query_component(filter),
    encode_query_component(term),
    order,
    offset
  )
}

/// Search articles. The parent page-1 effect and the offset load-more both
/// call this, so every page of one search shares one path builder — a
/// load-more built without the filter and sort merged foreign rows into a
/// filtered page 1.
pub async fn search_articles(
  filter: &str,
  term: &str,
  order: &str,
  offset: usize,
) -> Result<crate::types::Items<crate::types::Article>, String> {
  request(
    "GET",
    &articles_search_path(filter, term, order, offset),
    None,
    None::<&()>,
  )
  .await
}

/// Issue-detail path; ids come from API integers so no path injection is
/// possible.
pub fn issue_path(issue_id: i64) -> String { format!("/v1/issues/{issue_id}") }

/// Article-detail path; ids come from API integers so no path injection is
/// possible.
pub fn article_path(article_id: i64) -> String { format!("/v1/articles/{article_id}") }

/// Fetch a single article with its derived AI rewrite. The endpoint is public,
/// so no token is sent; `rewrite` is `None` until the API has produced one.
pub async fn fetch_article(article_id: i64) -> Result<crate::types::ArticleDetail, String> {
  request("GET", &article_path(article_id), None, None::<&()>).await
}

/// Fetch a single issue (live or archived) by id, including its cached
/// briefing.
pub async fn fetch_issue(issue_id: i64, token: Option<&str>) -> Result<crate::types::Issue, String> {
  request("GET", &issue_path(issue_id), token, None::<&()>).await
}

pub async fn fetch_issue_detailed(issue_id: i64, token: Option<&str>) -> Result<crate::types::Issue, RequestFailure> {
  request_detailed("GET", &issue_path(issue_id), token, None::<&()>).await
}

pub async fn fetch_opinion_map(
  article_id: i64,
  token: Option<&str>,
  offset: usize,
) -> Result<crate::types::OpinionMapResponse, RequestFailure> {
  let path = format!("/v1/articles/{article_id}/opinion-map?comments_offset={offset}");
  request_detailed("GET", &path, token, None::<&()>).await
}

pub async fn fetch_opinion_intersection(
  article_id: i64,
  group_a: &str,
  group_b: &str,
  page: u32,
  token: Option<&str>,
) -> Result<crate::types::OpinionMapIntersection, String> {
  let a = js_sys::encode_uri_component(group_a);
  let b = js_sys::encode_uri_component(group_b);
  let path = format!("/v1/articles/{article_id}/opinion-map/intersection?group_a={a}&group_b={b}&page={page}");
  request("GET", &path, token, None::<&()>).await
}

pub async fn request_opinion_correction(
  comment_id: i64,
  requested_group: Option<&str>,
  token: &str,
) -> Result<(), String> {
  let payload = serde_json::json!({ "requested_group": requested_group });
  let path = format!("/v1/comments/{comment_id}/opinion-map-correction");
  let result: Result<serde_json::Value, String> = request("POST", &path, Some(token), Some(&payload)).await;
  result.map(|_| ())
}

/// Outcome of `POST /v1/articles/:id/comments`. The route branches on the
/// article's `issue_articles` linkage (prism-api `router.ts:125-166`): an
/// article without an issue linkage returns the refreshed record list with
/// status 200 (`recordRoute`, router.ts:245-253), while an issue-linked
/// article returns the created comment alone with status 201
/// (`createComment`, adapters/comments.ts:115). The markers carry no
/// payload because the re-fetched list stays the single source of truth;
/// parsing already validates the full shape against the typed models.
#[derive(Debug)]
pub enum CommentPostOutcome {
  /// 200 `{items:[…]}` — the refreshed list from the unlinked branch.
  Refreshed,
  /// 201 single comment — the created comment from the linked branch.
  Created,
}

/// Classify one POST response body into its router branch (see
/// [`CommentPostOutcome`]). Pure, so both captured contracts stay pinned by
/// unit tests without a network round trip.
fn parse_comment_post(value: serde_json::Value) -> Result<CommentPostOutcome, String> {
  if value.get("items").is_some() {
    serde_json::from_value::<crate::types::Items<crate::types::Comment>>(value)
      .map(|_| CommentPostOutcome::Refreshed)
      .map_err(|_| "댓글 응답을 이해하지 못했어요. 다시 시도해 주세요.".into())
  } else {
    serde_json::from_value::<crate::types::Comment>(value)
      .map(|_| CommentPostOutcome::Created)
      .map_err(|_| "댓글 응답을 이해하지 못했어요. 다시 시도해 주세요.".into())
  }
}

/// Post a new comment or reply. The API answers with two contracts by
/// `issue_articles` linkage — the refreshed list (200) for an unlinked
/// article and the created comment alone (201) for a linked one — so the
/// outcome is reported as [`CommentPostOutcome`] instead of guessing one
/// shape (parsing every response as the list made linked-article posts
/// report a parse failure and re-posting created duplicates).
pub async fn post_comment(
  article_id: i64,
  body: &str,
  parent_id: Option<i64>,
  from_draft: bool,
  draft_edited: bool,
  token: &str,
) -> Result<CommentPostOutcome, String> {
  let payload = crate::types::CommentPayload {
    body: body.to_owned(),
    parent_id,
    from_draft: from_draft.then_some(true),
    draft_edited: draft_edited.then_some(true),
  };
  let path = format!("/v1/articles/{article_id}/comments");
  let value: serde_json::Value = request("POST", &path, Some(token), Some(&payload)).await?;
  parse_comment_post(value)
}

/// Edit an existing comment body.
pub async fn edit_comment(comment_id: i64, body: &str, token: &str) -> Result<crate::types::Comment, String> {
  let payload = serde_json::json!({ "body": body });
  let path = comment_path(comment_id);
  request("PATCH", &path, Some(token), Some(&payload)).await
}

/// Delete a comment (own only).
pub async fn delete_comment(comment_id: i64, token: &str) -> Result<(), String> {
  let path = comment_path(comment_id);
  let result: Result<serde_json::Value, String> = request("DELETE", &path, Some(token), None::<&()>).await;
  result.map(|_| ())
}

fn comment_path(comment_id: i64) -> String { format!("/v1/comments/{comment_id}") }

/// Block a user by their author id (from comment context).
pub async fn block_user(author_id: i64, token: &str) -> Result<(), String> {
  let path = format!("/v1/users/{author_id}/block");
  let result: Result<serde_json::Value, String> = request("POST", &path, Some(token), None::<&()>).await;
  result.map(|_| ())
}

/// Fetch replies for a specific comment.
pub async fn fetch_replies(
  article_id: i64,
  comment_id: i64,
  token: Option<&str>,
) -> Result<crate::types::Items<crate::types::Comment>, String> {
  let path = format!("/v1/comments/{comment_id}/replies?article_id={article_id}");
  request("GET", &path, token, None::<&()>).await
}

/// Fetch a profile summary for a comment author.
pub async fn fetch_author_profile(
  author_id: i64,
  issue_id: i64,
  token: Option<&str>,
) -> Result<serde_json::Value, String> {
  let path = format!("/v1/users/{author_id}/profile-stats?article_id={issue_id}");
  request("GET", &path, token, None::<&()>).await
}

/// Toggle reaction (lightbulb) on a comment.
pub async fn toggle_reaction(
  _article_id: i64,
  comment_id: i64,
  token: &str,
) -> Result<crate::types::CommentReaction, String> {
  let path = format!("/v1/comments/{comment_id}/reactions");
  request("POST", &path, Some(token), None::<&()>).await
}

/// Report a comment.
pub async fn report_comment(
  _article_id: i64,
  comment_id: i64,
  reason: &crate::types::ReportReason,
  note: Option<&str>,
  block_user: bool,
  token: &str,
) -> Result<(), String> {
  let payload = serde_json::json!({ "reason": reason, "note": note, "block_user": block_user });
  let path = format!("/v1/comments/{comment_id}/report");
  let result: Result<serde_json::Value, String> = request("POST", &path, Some(token), Some(&payload)).await;
  result.map(|_| ())
}

/// Run the server-side cached tone filter for a comment draft.
pub async fn comment_tone_check(body: &str, token: &str) -> Result<serde_json::Value, String> {
  let payload = serde_json::json!({ "body": body });
  request("POST", "/v1/ai/tone-check", Some(token), Some(&payload)).await
}

/// Request a user-reviewed, toned rewrite; this never posts automatically.
pub async fn comment_toned_rewrite(body: &str, token: &str) -> Result<serde_json::Value, String> {
  let payload = serde_json::json!({ "body": body });
  request("POST", "/v1/ai/toned-rewrite", Some(token), Some(&payload)).await
}

/// Fetch the cached issue-aware question suggestion.
pub async fn comment_suggestions(issue_id: i64, token: &str) -> Result<serde_json::Value, String> {
  let payload = serde_json::json!({ "article_id": issue_id });
  request("POST", "/v1/ai/suggestions", Some(token), Some(&payload)).await
}

/// Fetch the number of accounts blocked by the viewer.
pub async fn fetch_block_count(token: &str) -> Result<serde_json::Value, String> {
  request("GET", "/v1/me/blocks", Some(token), None::<&()>).await
}

/// Blocked users for the Settings block list (Figma IA26). The same route backs
/// `fetch_block_count`; both read `GET /v1/me/blocks`.
pub async fn fetch_blocked_users(token: &str) -> Result<crate::types::Items<crate::types::BlockedUser>, String> {
  request("GET", "/v1/me/blocks", Some(token), None::<&()>).await
}

/// Release a block by the blocked user's id (Settings 차단 해제). Idempotent on
/// the server (`DELETE /v1/users/:id/block`).
pub async fn unblock_user(user_id: i64, token: &str) -> Result<(), String> {
  let result: Result<serde_json::Value, String> = request(
    "DELETE",
    &format!("/v1/users/{user_id}/block"),
    Some(token),
    None::<&()>,
  )
  .await;
  result.map(|_| ())
}

/// Read the account's public nickname (`GET /v1/me/profile`).
pub async fn fetch_profile(token: &str) -> Result<crate::types::ProfileNickname, String> {
  request("GET", "/v1/me/profile", Some(token), None::<&()>).await
}

/// Set the account's public nickname (`PUT /v1/me/profile`). The server trims,
/// bounds and re-validates the value; the response carries the stored value.
pub async fn save_profile(nickname: &str, token: &str) -> Result<crate::types::ProfileNickname, String> {
  let payload = serde_json::json!({ "nickname": nickname });
  request("PUT", "/v1/me/profile", Some(token), Some(&payload)).await
}

/// Read the personalization preference (`GET /v1/me/recommendation`).
pub async fn fetch_recommendation(token: &str) -> Result<crate::types::RecommendationSettings, String> {
  request("GET", "/v1/me/recommendation", Some(token), None::<&()>).await
}

/// Persist the personalization preference (`PUT /v1/me/recommendation`).
pub async fn save_recommendation(
  personalization: bool,
  token: &str,
) -> Result<crate::types::RecommendationSettings, String> {
  let payload = serde_json::json!({ "personalization": personalization });
  request("PUT", "/v1/me/recommendation", Some(token), Some(&payload)).await
}

#[cfg(test)]
mod tests {
  use super::{comment_path, error_message, issue_path, issues_list_path};

  #[test]
  fn comment_mutations_are_addressed_by_comment_id() {
    assert_eq!(comment_path(73), "/v1/comments/73");
  }

  #[test]
  fn issue_list_paths_carry_the_issue_offset() {
    assert_eq!(issues_list_path(0), "/v1/issues?offset=0");
    assert_eq!(issues_list_path(150), "/v1/issues?offset=150");
    assert_eq!(issues_list_path(10_000), "/v1/issues?offset=10000");
  }

  #[test]
  fn issue_paths_are_built_from_bounded_integer_ids() {
    assert_eq!(issue_path(42), "/v1/issues/42");
    assert_eq!(issue_path(1), "/v1/issues/1");
    assert_eq!(issue_path(9_999_999_999_999), "/v1/issues/9999999999999");
  }

  #[test]
  fn api_codes_have_distinct_korean_messages() {
    let codes = [
      "invalid_input",
      "invalid_filter",
      "invalid_credentials",
      "login_required",
      "account_unavailable",
      "rate_limited",
      "not_found",
      "origin_denied",
    ];
    let messages: std::collections::HashSet<_> = codes
      .iter()
      .map(|code| error_message(400, Some(code)))
      .collect();
    assert_eq!(messages.len(), codes.len());
    assert_eq!(
      error_message(401, Some("invalid_credentials")),
      "이메일 또는 비밀번호를 다시 확인해 주세요."
    );
    assert_eq!(
      error_message(503, None),
      "서버에 문제가 발생했습니다. 잠시 뒤 다시 시도해 주세요."
    );
    assert_eq!(
      error_message(418, None),
      "요청을 처리하지 못했습니다. 다시 시도해 주세요."
    );
  }

  #[test]
  fn articles_search_path_carries_filter_term_sort_and_offset() {
    assert_eq!(
      super::articles_search_path("", "검색 경계", "newest", 0),
      "/v1/articles?category=&q=%EA%B2%80%EC%83%89%20%EA%B2%BD%EA%B3%84&sort=newest&offset=0"
    );
    assert_eq!(
      super::articles_search_path("사회", "검색", "recommended", 20),
      "/v1/articles?category=%EC%82%AC%ED%9A%8C&q=%EA%B2%80%EC%83%89&sort=recommended&offset=20"
    );
  }

  #[test]
  fn page_one_and_load_more_paths_differ_only_in_offset() {
    let page1 = super::articles_search_path("사회", "검색 경계", "newest", 0);
    let page2 = super::articles_search_path("사회", "검색 경계", "newest", 20);
    assert_eq!(
      page1.strip_suffix("offset=0"),
      page2.strip_suffix("offset=20"),
      "every page of one search must share one path prefix"
    );
  }

  #[test]
  fn comment_post_response_parses_the_unlinked_branch_as_the_refreshed_list() {
    // Ground truth captured from the local API (2026-10-29): POST
    // /v1/articles/:id/comments on an article WITHOUT issue_articles
    // linkage answers 200 with the refreshed record list (recordRoute,
    // router.ts:245-253). Parsing it as one Comment made every
    // successful post report a parse failure.
    let captured = r#"{"items":[{"id":18,"article_id":1,"body":"검증-1793275539-uniq","created_at":1793275539,"title":"[샘플] 가상의 시의회, 회의록 공개 방식 논의"},{"id":17,"article_id":1,"body":"@ 실패 경로 답글입니다","created_at":1793274899,"title":"[샘플] 가상의 시의회, 회의록 공개 방식 논의"}]}"#;
    let parsed: serde_json::Value = serde_json::from_str(captured).expect("captured body");
    assert!(matches!(
      super::parse_comment_post(parsed),
      Ok(super::CommentPostOutcome::Refreshed)
    ));
    // Field-level pins: the full typed model accepts the captured rows.
    let items: crate::types::Items<crate::types::Comment> = serde_json::from_str(captured).expect("typed list parse");
    assert_eq!(items.items.len(), 2);
    assert_eq!(items.items[0].body, "검증-1793275539-uniq");
  }

  #[test]
  fn comment_post_response_parses_the_linked_branch_as_the_created_comment() {
    // Ground truth from the createComment handler (adapters/comments.ts
    // :115, toComment :81): an issue-LINKED article answers 201 with the
    // created comment alone — no items key. The live test article must
    // be issue-linked for this branch to exist, which no local seed had
    // until the 2026-10-29 branch verification.
    let captured = r#"{"id":92,"issue_id":9100,"parent_id":91,"user_id":5,"nickname":"e2e-fidelity","author_id":5,"mine":true,"toned":false,"deleted":false,"body":"검증-연결-답글-uniq","toned_body":null,"created_at":1795000001,"edited_at":null,"deleted_at":null,"reaction_count":0,"reacted":false,"reply_count":0,"blocked":false}"#;
    let parsed: serde_json::Value = serde_json::from_str(captured).expect("captured body");
    assert!(matches!(
      super::parse_comment_post(parsed),
      Ok(super::CommentPostOutcome::Created)
    ));
    // Field-level pins: the captured shape carries BOTH user_id and
    // author_id (toComment), so the typed model must accept the pair —
    // a serde alias on author_id rejected the whole response before.
    let comment: crate::types::Comment = serde_json::from_str(captured).expect("typed comment parse");
    assert_eq!(comment.id, 92);
    assert_eq!(comment.parent_id, Some(91));
    assert_eq!(comment.body, "검증-연결-답글-uniq");
    assert_eq!(comment.author, "e2e-fidelity");
    assert!(comment.mine);
  }
}

#[cfg(test)]
mod notice_and_suspension_tests {
  use super::{NICKNAME_TAKEN_MESSAGE, RequestFailure, error_message, notices_or_empty};
  use crate::types::{Items, Notice};

  #[test]
  fn suspended_writes_map_to_a_distinct_korean_message() {
    assert_eq!(
      error_message(403, Some("user_suspended")),
      "운영 정책에 따라 작성이 제한된 계정이에요."
    );
    // Other 403s keep the generic request failure message.
    assert_eq!(error_message(403, None), "요청을 처리하지 못했습니다. 다시 시도해 주세요.");
  }

  #[test]
  fn duplicate_nicknames_map_to_the_shared_taken_message() {
    assert_eq!(error_message(409, Some("nickname_taken")), NICKNAME_TAKEN_MESSAGE);
    assert_eq!(NICKNAME_TAKEN_MESSAGE, "이미 사용 중인 닉네임이에요");
  }

  #[test]
  fn a_missing_notices_route_is_an_empty_list_not_an_error() {
    let missing = RequestFailure { status: 404, message: "요청한 기사나 콘텐츠를 찾을 수 없습니다.".into() };
    assert_eq!(notices_or_empty(Err(missing)), Ok(Vec::new()));
  }

  #[test]
  fn other_notice_failures_stay_errors() {
    let server = RequestFailure { status: 503, message: "서버에 문제가 발생했습니다. 잠시 뒤 다시 시도해 주세요.".into() };
    assert_eq!(
      notices_or_empty(Err(server)),
      Err("서버에 문제가 발생했습니다. 잠시 뒤 다시 시도해 주세요.".to_owned())
    );
  }

  #[test]
  fn notices_keep_server_order_and_pass_through_the_list() {
    let body = Items {
      items: vec![
        Notice { id: 2, title: "나중".into(), body: "b".into(), pinned: 0, created_at: 3, updated_at: 3 },
        Notice { id: 1, title: "먼저".into(), body: "a".into(), pinned: 1, created_at: 2, updated_at: 2 },
      ],
    };
    let items = notices_or_empty(Ok(body)).expect("ok");
    assert_eq!(items.iter().map(|n| n.id).collect::<Vec<_>>(), vec![2, 1]);
  }
}
