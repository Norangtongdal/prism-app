//! Comment and activity presentation components from final Figma Comments.
use {super::feedback::ReactionChip, leptos::prelude::*};

pub const MAX_COMMENT_LENGTH: usize = 1000;

/// Validate and trim comment body.
pub fn validate_body(raw: &str) -> Result<String, &'static str> {
  let body = raw.trim();
  if is_link_only(body) {
    return Err("링크 외에 의견을 입력해 주세요.");
  }
  match body.chars().count() {
    0 => Err("내용을 입력해 주세요."),
    n if n > MAX_COMMENT_LENGTH => Err("내용은 1000자 이하로 입력해 주세요."),
    _ => Ok(body.to_owned()),
  }
}

pub fn is_link_only(text: &str) -> bool {
  let words: Vec<_> = text.split_whitespace().collect();
  !words.is_empty() && words.iter().all(|word| is_url_token(word))
}

pub fn has_reply_content(text: &str) -> bool { text.split_whitespace().any(|word| !word.starts_with('@')) }

fn is_url_token(word: &str) -> bool {
  let value = word.trim_matches(|ch: char| matches!(ch, '(' | ')' | '[' | ']' | ',' | '.' | '!' | '?'));
  value.starts_with("https://")
    || value.starts_with("http://")
    || (value.contains('.')
      && value
        .split('.')
        .next_back()
        .is_some_and(|suffix| suffix.chars().any(char::is_alphabetic)))
}

fn body_views(text: &str) -> Vec<AnyView> {
  text
    .split_whitespace()
    .enumerate()
    .map(|(index, word)| {
      let space = if index == 0 { "" } else { " " };
      let is_link = word.starts_with("https://")
        || word.starts_with("http://")
        || (word.contains('.')
          && word
            .split('.')
            .next_back()
            .is_some_and(|suffix| suffix.chars().any(char::is_alphabetic)));
      if is_link {
        let href = if word.starts_with("http://") || word.starts_with("https://") {
          word.to_owned()
        } else {
          format!("https://{word}")
        };
        let label = word
          .strip_prefix("https://")
          .or_else(|| word.strip_prefix("http://"))
          .unwrap_or(word)
          .to_owned();
        view! { <>{space}<a class="comment-url" href=href target="_blank" rel="noopener noreferrer">{label}</a></> }
          .into_any()
      } else {
        view! { <>{space}{word.to_owned()}</> }.into_any()
      }
    })
    .collect()
}

/// Format a timestamp as the relative time shown in the Figma comments feed.
pub fn format_time(seconds: i64) -> String {
  let now = (js_sys::Date::now() / 1000.0) as i64;
  let age = now.saturating_sub(seconds).max(0);
  if age < 60 {
    return "방금".into();
  }
  if age < 3_600 {
    return format!("{}분 전", age / 60);
  }
  if age < 86_400 {
    return format!("{}시간 전", age / 3_600);
  }
  if age < 172_800 {
    return "어제".into();
  }
  format!("{}일 전", age / 86_400)
}

// ── Comment card ──────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct CommentCardData {
  pub id:             i64,
  pub author:         String,
  pub author_id:      Option<i64>,
  pub time:           String,
  pub edited_at:      Option<i64>,
  pub body:           String,
  pub reaction_count: u32,
  pub reply_count:    u32,
  pub reacted:        bool,
  pub mine:           bool,
  pub editing:        bool,
  pub toned:          bool,
  pub tone_flagged:   bool,
  pub toned_body:     Option<String>,
  pub deleted:        bool,
  pub cluster:        Option<String>,
}

/// Comment list card with default, mine, toned, and deleted presentation
/// states.
#[component]
pub fn CommentCard(
  props: CommentCardData,
  on_react: Callback<()>,
  on_reply: Callback<()>,
  on_more: Callback<()>,
  #[prop(default = None)] on_profile: Option<Callback<i64>>,
) -> impl IntoView {
  let class = if props.editing {
    "comment-card is-editing"
  } else if props.deleted {
    "comment-card is-deleted"
  } else if props.toned {
    "comment-card is-toned"
  } else {
    "comment-card"
  };
  let author_initial = props.author.chars().next().unwrap_or('•');
  let author_id = props.author_id;
  let author = props.author.clone();
  let show_static_author = props.mine || author_id.is_none() || on_profile.is_none();
  let profile_button = if !props.mine {
    on_profile.zip(author_id).map(|(callback, id)| {
      view! {
          <button type="button" class="comment-profile-link" aria-label=format!("{} 프로필 보기", author.clone())
              on:click=move |_| callback.run(id)>
              <span class="comment-avatar" aria-hidden="true">{author_initial.to_string()}</span>
              <strong>{author.clone()}</strong>
          </button>
      }
    })
  } else {
    None
  };
  let static_author = show_static_author.then(|| view! {
        <><span class="comment-avatar" aria-hidden="true">{author_initial.to_string()}</span><strong>{props.author.clone()}</strong></>
    });
  let reply_label = if props.reply_count == 0 {
    "답글".to_owned()
  } else {
    format!("답글 {}", props.reply_count)
  };
  let revealed = RwSignal::new(false);

  if props.deleted {
    return view! {
        <article class=class aria-label="삭제된 댓글">
            <p class="comment-deleted-hint"><img src="public/brand/icons/eye-off.svg" alt=""/>"삭제된 댓글이에요"</p>
        </article>
    }
    .into_any();
  }

  view! {
        <article class=class>
            {props.cluster.map(|label| view! { <span class="comment-cluster">{label}</span> })}
            <header class="comment-header">
                {profile_button}
                {static_author}
                {props.mine.then(|| view! { <span class="comment-mine">"내 댓글"</span> })}
                <time class="comment-time">{if props.editing { "수정 중".to_owned() } else if let Some(edited_at) = props.edited_at { format!("{} · 수정됨", format_time(edited_at)) } else { props.time.clone() }}</time>
                <button type="button" class="comment-more" aria-label="댓글 메뉴" on:click=move |_| on_more.run(())>"⋯"</button>
            </header>
            {props.toned.then(|| view! {
                <div class="comment-toned-banner">
                    <span>"다른 시각을 고려해 톤다운된 댓글이에요"</span>
                </div>
            })}
            <p class="comment-body">{move || {
                let body = if props.tone_flagged && !revealed.get() {
                    "공격적인 표현이 포함되어 숨겨졌어요.".to_owned()
                } else if props.tone_flagged {
                    props.toned_body.clone().unwrap_or_default()
                } else { props.body.clone() };
                body_views(&body).into_iter().collect_view()
            }}</p>
            {props.tone_flagged.then(|| view! {
                <div class="comment-tone-controls">
                    {move || if revealed.get() {
                        view! { <><span>"AI가 표현을 다듬어 보여주고 있어요"</span>
                            <button type="button" on:click=move |_| revealed.set(false)>"다시 숨기기"</button></> }.into_any()
                    } else {
                        view! { <button type="button" on:click=move |_| revealed.set(true)>"허용 범위 내 보기"</button> }.into_any()
                    }}
                </div>
            })}
            <footer class="comment-footer">
                <ReactionChip count=props.reaction_count selected=props.reacted on_toggle=on_react/>
                // HIDDEN (MVP P2/D2): 답글 진입점. 답글은 2순위라 버튼·개수만
                // 숨기고 작성/조회 배선은 보존한다.
                <button type="button" class="comment-reply" hidden=true on:click=move |_| on_reply.run(())>{reply_label}</button>
            </footer>
        </article>
    }.into_any()
}

// ── Reply card ────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct ReplyCardData {
  pub id:             i64,
  pub author:         String,
  pub author_id:      Option<i64>,
  pub target:         String,
  pub time:           String,
  pub body:           String,
  pub reaction_count: u32,
  pub reply_count:    u32,
  pub reacted:        bool,
  pub mine:           bool,
  pub deleted:        bool,
}

/// One-level-indented reply card with an explicit mention.
#[component]
pub fn ReplyCard(
  props: ReplyCardData,
  on_react: Callback<()>,
  on_reply: Callback<()>,
  on_more: Callback<()>,
) -> impl IntoView {
  if props.deleted {
    return view! {
        <article class="reply-card is-deleted" aria-label="삭제된 답글">
            <p class="comment-deleted-hint"><img src="public/brand/icons/eye-off.svg" alt=""/>"삭제된 댓글이에요"</p>
        </article>
    }
    .into_any();
  }
  view! {
        <article class="reply-card">
            <header class="comment-header">
                <strong>{props.author}</strong>
                {props.mine.then(|| view! { <span class="comment-mine">"내 답글"</span> })}
                <time class="comment-time">{props.time}</time>
                <button type="button" class="comment-more" aria-label="답글 메뉴" on:click=move |_| on_more.run(())>"⋯"</button>
            </header>
            <p class="comment-body">{body_views(&props.body).into_iter().collect_view()}</p>
            <footer class="comment-footer">
                <ReactionChip count=props.reaction_count selected=props.reacted on_toggle=on_react/>
                <button type="button" class="comment-reply" hidden=true on:click=move |_| on_reply.run(())>
                    {if props.reply_count == 0 { "답글".to_owned() } else { format!("답글 {}", props.reply_count) }}
                </button>
            </footer>
        </article>
    }.into_any()
}

// ── Activity card ─────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct ActivityCardData {
  pub issue_title:    String,
  pub body:           String,
  pub time:           String,
  pub reaction_count: u32,
  pub reply_count:    u32,
  pub reacted:        bool,
}

/// Activity list card variant without author/avatar (`4071:13411`).
#[component]
pub fn ActivityCard(
  props: ActivityCardData,
  on_open_issue: Callback<()>,
  on_open_comment: Callback<()>,
  on_react: Callback<()>,
  on_reply: Callback<()>,
  on_more: Callback<()>,
) -> impl IntoView {
  view! {
      <article class="activity-card">
          <header class="activity-header">
              <button type="button" class="activity-issue-link" on:click=move |_| on_open_issue.run(())>
                  {props.issue_title}" ›"
              </button>
              <time class="comment-time">{props.time}</time>
              <button type="button" class="comment-more" aria-label="활동 메뉴" on:click=move |_| on_more.run(())>"⋯"</button>
          </header>
          <button type="button" class="activity-comment-body" on:click=move |_| on_open_comment.run(())>
              {body_views(&props.body).into_iter().collect_view()}
          </button>
          <footer class="comment-footer">
              <ReactionChip count=props.reaction_count selected=props.reacted on_toggle=on_react/>
              <button type="button" class="comment-reply" hidden=true on:click=move |_| on_reply.run(())>
                  {if props.reply_count == 0 { "답글".to_owned() } else { format!("답글 {}", props.reply_count) }}
              </button>
          </footer>
      </article>
  }
}

#[path = "comments_interactions.rs"]
mod interactions;
pub use interactions::{ActionConfirm, CommentMenu, Composer, MenuAction, ReportSheet, insert_at_caret};
#[path = "comments_states.rs"]
mod states;
pub use states::{CommentsEmptyState, CommentsErrorState, CommentsLoadingState};

#[cfg(test)]
mod tests {
  use super::{has_reply_content, is_link_only};

  #[test]
  fn link_only_draft_is_disabled_but_comment_text_is_valid() {
    assert!(is_link_only("https://news.example.kr/story"));
    assert!(is_link_only("news.example.kr/story"));
    assert!(!is_link_only(
      "다른 도시 사례를 확인해 주세요 news.example.kr/story"
    ));
  }

  #[test]
  fn reply_mention_alone_is_not_reply_content() {
    assert!(!has_reply_content("@도심출근러 "));
    assert!(has_reply_content("@도심출근러 저도 그렇게 생각해요."));
  }
}
