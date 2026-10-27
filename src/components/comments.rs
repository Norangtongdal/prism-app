//! Comment and activity presentation components from final Figma Comments.
use leptos::prelude::*;

use super::feedback::ReactionChip;

pub const MAX_COMMENT_LENGTH: usize = 1000;

/// Validate and trim comment body.
pub fn validate_body(raw: &str) -> Result<String, &'static str> {
    let body = raw.trim();
    match body.chars().count() {
        0 => Err("내용을 입력해 주세요."),
        n if n > MAX_COMMENT_LENGTH => Err("내용은 1000자 이하로 입력해 주세요."),
        _ => Ok(body.to_owned()),
    }
}

/// Format a Unix-seconds timestamp into a Korean-locale string.
pub fn format_time(seconds: i64) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(seconds as f64 * 1000.0));
    String::from(date.to_locale_string("ko-KR", &wasm_bindgen::JsValue::UNDEFINED))
}

// ── Comment card ──────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct CommentCardData {
    pub id: i64,
    pub author: String,
    pub author_id: Option<i64>,
    pub time: String,
    pub body: String,
    pub reaction_count: u32,
    pub reply_count: u32,
    pub reacted: bool,
    pub mine: bool,
    pub toned: bool,
    pub tone_flagged: bool,
    pub toned_body: Option<String>,
    pub deleted: bool,
    pub cluster: Option<String>,
}

/// Comment list card with default, mine, toned, and deleted presentation states.
#[component]
pub fn CommentCard(
    props: CommentCardData,
    on_react: Callback<()>,
    on_reply: Callback<()>,
    on_more: Callback<()>,
    #[prop(default = None)] on_profile: Option<Callback<i64>>,
) -> impl IntoView {
    let class = if props.deleted {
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
        on_profile.zip(author_id).map(|(callback, id)| view! {
            <button type="button" class="comment-profile-link" aria-label=format!("{} 프로필 보기", author.clone())
                on:click=move |_| callback.run(id)>
                <span class="comment-avatar" aria-hidden="true">{author_initial.to_string()}</span>
                <strong>{author.clone()}</strong>
            </button>
        })
    } else { None };
    let static_author = show_static_author.then(|| view! {
        <><span class="comment-avatar" aria-hidden="true">{author_initial.to_string()}</span><strong>{props.author.clone()}</strong></>
    });
    let reply_label = if props.reply_count == 0 { "답글".to_owned() } else { format!("답글 {}", props.reply_count) };
    let revealed = RwSignal::new(false);

    if props.deleted {
        return view! {
            <article class=class aria-label="삭제된 댓글">
                <p class="comment-deleted-hint">"삭제된 댓글이에요"</p>
            </article>
        }.into_any();
    }

    view! {
        <article class=class>
            {props.cluster.map(|label| view! { <span class="comment-cluster">{label}</span> })}
            <header class="comment-header">
                {profile_button}
                {static_author}
                {props.mine.then(|| view! { <span class="comment-mine">"내 댓글"</span> })}
                <time class="comment-time">{props.time}</time>
                <button type="button" class="comment-more" aria-label="댓글 메뉴" on:click=move |_| on_more.run(())>"⋯"</button>
            </header>
            {props.toned.then(|| view! {
                <div class="comment-toned-banner">
                    <span>"다른 시각을 고려해 톤다운된 댓글이에요"</span>
                </div>
            })}
            <p class="comment-body">{move || if props.tone_flagged && !revealed.get() {
                "공격적인 표현이 포함되어 숨겨졌어요.".to_owned()
            } else if props.tone_flagged {
                props.toned_body.clone().unwrap_or_default()
            } else { props.body.clone() }}</p>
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
                <button type="button" class="comment-reply" on:click=move |_| on_reply.run(())>{reply_label}</button>
            </footer>
        </article>
    }.into_any()
}

// ── Reply card ────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct ReplyCardData {
    pub id: i64,
    pub author: String,
    pub author_id: Option<i64>,
    pub target: String,
    pub time: String,
    pub body: String,
    pub reaction_count: u32,
    pub reply_count: u32,
    pub reacted: bool,
    pub mine: bool,
    pub deleted: bool,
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
                <p class="comment-deleted-hint">"삭제된 댓글이에요"</p>
            </article>
        }.into_any();
    }
    view! {
        <article class="reply-card">
            <header class="comment-header">
                <strong>{props.author}</strong>
                {props.mine.then(|| view! { <span class="comment-mine">"내 답글"</span> })}
                <time class="comment-time">{props.time}</time>
                <button type="button" class="comment-more" aria-label="답글 메뉴" on:click=move |_| on_more.run(())>"⋯"</button>
            </header>
            <p class="comment-body"><span class="reply-mention">{format!("@{}", props.target)}</span>" "{props.body}</p>
            <footer class="comment-footer">
                <ReactionChip count=props.reaction_count selected=props.reacted on_toggle=on_react/>
                <button type="button" class="comment-reply" on:click=move |_| on_reply.run(())>
                    {if props.reply_count == 0 { "답글".to_owned() } else { format!("답글 {}", props.reply_count) }}
                </button>
            </footer>
        </article>
    }.into_any()
}

// ── Activity card ─────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct ActivityCardData {
    pub issue_title: String,
    pub body: String,
    pub time: String,
    pub reaction_count: u32,
    pub reply_count: u32,
    pub reacted: bool,
}

/// Activity list card variant without author/avatar (`4071:13411`).
#[component]
pub fn ActivityCard(
    props: ActivityCardData,
    on_open_issue: Callback<()>,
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
            <p class="comment-body">{props.body}</p>
            <footer class="comment-footer">
                <ReactionChip count=props.reaction_count selected=props.reacted on_toggle=on_react/>
                <button type="button" class="comment-reply" on:click=move |_| on_reply.run(())>
                    {if props.reply_count == 0 { "답글".to_owned() } else { format!("답글 {}", props.reply_count) }}
                </button>
            </footer>
        </article>
    }
}


#[path = "comments_interactions.rs"]
mod interactions;
pub use interactions::{ActionConfirm, CommentMenu, Composer, MenuAction, ReportSheet};
