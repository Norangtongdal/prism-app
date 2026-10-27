//! Comment and activity presentation components from final Figma Comments.
use leptos::prelude::*;

use super::feedback::ReactionChip;

#[derive(Clone, Debug, Default)]
pub struct CommentCardData {
    pub author: String,
    pub time: String,
    pub body: String,
    pub reaction_count: u32,
    pub reply_count: u32,
    pub reacted: bool,
    pub mine: bool,
    pub toned: bool,
    pub cluster: Option<String>,
}

/// Comment list card with default, mine, and toned presentation states (`4009:528`).
#[component]
pub fn CommentCard(
    props: CommentCardData,
    on_react: Callback<()>,
    on_reply: Callback<()>,
    on_more: Callback<()>,
) -> impl IntoView {
    let class = if props.toned { "comment-card is-toned" } else { "comment-card" };
    let author_initial = props.author.chars().next().unwrap_or('•');
    let reply_label = if props.reply_count == 0 { "답글".to_owned() } else { format!("답글 {}", props.reply_count) };
    view! {
        <article class=class>
            {props.cluster.map(|label| view! { <span class="comment-cluster">{label}</span> })}
            <header class="comment-header">
                <span class="comment-avatar" aria-hidden="true">{author_initial.to_string()}</span>
                <strong>{props.author}</strong>
                {props.mine.then(|| view! { <span class="comment-mine">"내 댓글"</span> })}
                <time class="comment-time">{props.time}</time>
                <button type="button" class="comment-more" aria-label="댓글 메뉴" on:click=move |_| on_more.run(())>"⋯"</button>
            </header>
            <p class="comment-body">{props.body}</p>
            <footer class="comment-footer">
                <ReactionChip count=props.reaction_count selected=props.reacted on_toggle=on_react/>
                <button type="button" class="comment-reply" on:click=move |_| on_reply.run(())>{reply_label}</button>
            </footer>
        </article>
    }
}

#[derive(Clone, Debug, Default)]
pub struct ReplyCardData {
    pub author: String,
    pub target: String,
    pub time: String,
    pub body: String,
    pub reaction_count: u32,
    pub reply_count: u32,
    pub reacted: bool,
    pub mine: bool,
}

/// One-level-indented reply card with an explicit mention (`4017:692`).
#[component]
pub fn ReplyCard(
    props: ReplyCardData,
    on_react: Callback<()>,
    on_reply: Callback<()>,
    on_more: Callback<()>,
) -> impl IntoView {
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
    }
}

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
