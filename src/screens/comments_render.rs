//! Comment-thread rendering helpers for the Comments screen.
use crate::{components::comments::{CommentCard, CommentCardData, ReplyCard, ReplyCardData, format_time}, types::Comment};
use leptos::prelude::*;
use super::comments_state::ActiveSheet;

// ── Render a single comment with its replies ─────────────────────

pub(super) struct ThreadContext {
    pub(super) reply_parent_id: RwSignal<Option<i64>>,
    pub(super) reply_text: RwSignal<String>,
    pub(super) reply_error: RwSignal<String>,
    pub(super) active_sheet: RwSignal<ActiveSheet>,
    pub(super) toggle_react: Callback<i64>,
    pub(super) load_all_replies: Callback<i64>,
    pub(super) on_profile: Callback<i64>,
}

pub(super) fn render_comment(comment: Comment, context: ThreadContext) -> AnyView {
    let ThreadContext { reply_parent_id, reply_text, reply_error, active_sheet, toggle_react, load_all_replies, on_profile } = context;
    // Main comment card
    let card = {
        let c = comment.clone();
        let root_author = c.author.clone();
    view! {
        <div class="comment-thread">
            <CommentCard
                props=CommentCardData {
                    id: c.id,
                    author: c.author.clone(),
                    author_id: c.author_id,
                    time: format_time(c.created_at),
                    body: c.body.clone(),
                    reaction_count: c.reaction_count,
                    reply_count: c.reply_count,
                    reacted: c.reacted,
                    mine: c.mine,
                    toned: c.toned,
                    deleted: c.deleted,
                    tone_flagged: c.tone_flagged,
                    toned_body: c.toned_body.clone(),
                    cluster: c.cluster.clone(),
                }
                on_react=Callback::new({
                    let tid = c.id;
                    let t = toggle_react;
                    move |()| t.run(tid)
                })
                on_reply=Callback::new({
                    let tid = c.id;
                    let target = root_author;
                    move |()| {
                        reply_parent_id.set(Some(tid));
                        reply_text.set(format!("@{target} "));
                        reply_error.set(String::new());
                    }
                })
                on_more=Callback::new({
                    let tid = c.id;
                    move |()| active_sheet.set(ActiveSheet::Menu(tid))
                })
                on_profile=Some(on_profile)
            />

            // ── Replies ────────────────────────────────────────────
            {(!c.replies.is_empty()).then(|| {
                let replies = c.replies.clone();
                view! {
                    <div class="reply-list">
                        {replies.into_iter().map(|reply| {
                            let r = reply.clone();
                            let reply_author = r.author.clone();
                            view! {
                                <ReplyCard
                                    props=ReplyCardData {
                                        id: r.id,
                                        author: r.author.clone(),
                                        author_id: r.author_id,
                                        target: r.author.clone(),
                                        time: format_time(r.created_at),
                                        body: r.body.clone(),
                                        reaction_count: r.reaction_count,
                                        reply_count: r.reply_count,
                                        reacted: r.reacted,
                                        mine: r.mine,
                                        deleted: r.deleted,
                                    }
                                    on_react=Callback::new({
                                        let rid = r.id;
                                        let t = toggle_react;
                                        move |()| t.run(rid)
                                    })
                                    on_reply=Callback::new({
                                        let rid = r.id;
                                        let target = reply_author;
                                        move |()| {
                                            reply_parent_id.set(Some(rid));
                                            reply_text.set(format!("@{target} "));
                                            reply_error.set(String::new());
                                        }
                                    })
                                    on_more=Callback::new({
                                        let rid = r.id;
                                        move |()| active_sheet.set(ActiveSheet::Menu(rid))
                                    })
                                />
                            }
                        }).collect_view()}
                    </div>
                }
            })}
            {(c.reply_count as usize > c.replies.len()).then(|| {
                let comment_id = c.id;
                view! {
                    <button type="button" class="more-replies"
                        on:click=move |_| load_all_replies.run(comment_id)>
                        {format!("답글 {}개 더 보기", c.reply_count.saturating_sub(c.replies.len() as u32))}
                    </button>
                }
            })}
        </div>
    }.into_any()
    };

    card
}


// ── Helpers ───────────────────────────────────────────────────────

pub(super) fn find_comment(items: &[Comment], id: i64) -> Option<&Comment> {
    for item in items {
        if item.id == id { return Some(item); }
        for reply in &item.replies {
            if reply.id == id { return Some(reply); }
        }
    }
    None
}

pub(super) fn update_comment_reaction(items: &mut [Comment], id: i64, active: bool, count: u32) {
    if let Some(c) = find_comment_mut(items, id) {
        c.reacted = active;
        c.reaction_count = count;
    }
}

pub(super) fn find_comment_mut(items: &mut [Comment], id: i64) -> Option<&mut Comment> {
    for item in items.iter_mut() {
        if item.id == id { return Some(item); }
        if let Some(reply) = item.replies.iter_mut().find(|reply| reply.id == id) { return Some(reply); }
    }
    None
}
