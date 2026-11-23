//! Comment-thread rendering helpers for the Comments screen.
use {
  super::comments_state::ActiveSheet,
  crate::{
    components::comments::{CommentCard, CommentCardData, ReplyCard, ReplyCardData, format_time},
    types::Comment,
  },
  leptos::prelude::*,
};

/// Replies shown inline under a comment before the '더 보기' control (spec 5-6).
const INLINE_REPLY_LIMIT: usize = 2;

// ── Render a single comment with its replies ─────────────────────

pub(super) struct ThreadContext {
  pub(super) active_sheet:     RwSignal<ActiveSheet>,
  pub(super) editing_id:       RwSignal<Option<i64>>,
  pub(super) editing_text:     RwSignal<String>,
  pub(super) editing_error:    RwSignal<String>,
  pub(super) posting:          RwSignal<bool>,
  pub(super) submit_edit:      Callback<i64>,
  pub(super) toggle_react:     Callback<i64>,
  pub(super) on_profile:       Callback<i64>,
  pub(super) begin_reply:      Callback<i64>,
  pub(super) hidden_reported:  RwSignal<Vec<i64>>,
  pub(super) unhide_reported:  Callback<i64>,
  pub(super) open_thread:      Callback<i64>,
  /// The comment the reply composer targets; its card gets the 5-16 highlight.
  pub(super) reply_target:     RwSignal<Option<i64>>,
  /// True in the full thread view (5-7): every reply shows; the list caps replies inline (5-6).
  pub(super) show_all_replies: bool,
}

pub(super) fn render_comment(comment: Comment, context: ThreadContext) -> AnyView {
  let show_all = context.show_all_replies;
  let reply_limit = if show_all { usize::MAX } else { INLINE_REPLY_LIMIT };
  let ThreadContext {
    active_sheet,
    editing_id,
    editing_text,
    editing_error,
    posting,
    submit_edit,
    toggle_react,
    on_profile,
    hidden_reported,
    unhide_reported,
    begin_reply,
    open_thread,
    show_all_replies: _,
    reply_target,
  } = context;
  if hidden_reported.get().contains(&comment.id) {
    let id = comment.id;
    return view! { <article class="comment-reported-hidden" role="status">
        <p>"신고한 댓글이라 내 화면에서 숨겼어요."</p>
        <button type="button" on:click=move |_| unhide_reported.run(id)>"그래도 보기"</button>
    </article> }
    .into_any();
  }
  // Main comment card
  let card = {
    let c = comment.clone();
    let comment_id = c.id;
    view! {
        <div class=move || if reply_target.get() == Some(comment_id) { "comment-thread is-reply-target" } else { "comment-thread" }>
            <CommentCard
                props=CommentCardData {
                    id: c.id,
                    author: c.author.clone(),
                    author_id: c.author_id,
                    time: format_time(c.created_at),
                    edited_at: c.edited_at,
                    body: c.body.clone(),
                    reaction_count: c.reaction_count,
                    reply_count: c.reply_count,
                    reacted: c.reacted,
                    mine: c.mine,
                    editing: editing_id.get() == Some(c.id),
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
                    move |()| begin_reply.run(tid)
                })
                on_more=Callback::new({
                    let tid = c.id;
                    // MVP E: an own comment's ⋯ goes straight to the delete
                    // confirmation — no menu sheet in between.
                    let mine = c.mine;
                    move |()| active_sheet.set(if mine { ActiveSheet::DeleteConfirm(tid) } else { ActiveSheet::Menu(tid) })
                })
                on_profile=Some(on_profile)
            />
            {(editing_id.get() == Some(c.id)).then(|| {
                let id = c.id;
                view! { <div class="edit-inline-wrapper"><form on:submit=move |ev| { ev.prevent_default(); submit_edit.run(id); }>
                    <textarea maxlength=crate::components::comments::MAX_COMMENT_LENGTH prop:value=move || editing_text.get()
                        placeholder="댓글을 수정해 주세요…" on:input=move |ev| editing_text.set(event_target_value(&ev))></textarea>
                    <p role="alert" class="form-error">{move || editing_error.get()}</p>
                    <div class="edit-actions"><button type="button" on:click=move |_| editing_id.set(None)>"취소"</button>
                        <button type="submit" disabled=move || posting.get() || editing_text.get().trim().is_empty()>"✓"</button>
                    </div>
                </form></div> }
            })}

            // ── Replies ────────────────────────────────────────────
            // Spec 5-6: the two oldest replies show inline; the rest open through '답글 N개 더 보기'.
            {(!c.replies.is_empty()).then(|| {
                let replies: Vec<_> = c.replies.iter().take(reply_limit).cloned().collect();
                view! {
                    <div class="reply-list">
                        {replies.into_iter().map(|reply| {
                            let r = reply.clone();
                            view! {
                                <ReplyCard
                                    props=ReplyCardData {
                                        id: r.id,
                                        author: r.author.clone(),
                                        author_id: r.author_id,
                                        target: c.author.clone(),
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
                                        move |()| begin_reply.run(rid)
                                    })
                                    on_more=Callback::new({
                                        let rid = r.id;
                                        let mine = r.mine;
                                        move |()| active_sheet.set(if mine { ActiveSheet::DeleteConfirm(rid) } else { ActiveSheet::Menu(rid) })
                                    })
                                />
                                {(editing_id.get() == Some(r.id)).then(|| {
                                    let id = r.id;
                                    view! { <div class="edit-inline-wrapper"><form on:submit=move |ev| { ev.prevent_default(); submit_edit.run(id); }>
                                        <textarea maxlength=crate::components::comments::MAX_COMMENT_LENGTH prop:value=move || editing_text.get()
                                            on:input=move |ev| editing_text.set(event_target_value(&ev))></textarea>
                                        <p role="alert" class="form-error">{move || editing_error.get()}</p>
                                        <div class="edit-actions"><button type="button" on:click=move |_| editing_id.set(None)>"취소"</button>
                                            <button type="submit" disabled=move || posting.get() || editing_text.get().trim().is_empty()>"✓"</button>
                                        </div>
                                    </form></div> }
                                })}
                            }
                        }).collect_view()}
                    </div>
                }
            })}
            {(!show_all && c.reply_count as usize > INLINE_REPLY_LIMIT).then(|| {
                let comment_id = c.id;
                view! {
                    // MVP tier 2 (5-7): '답글 N개 더 보기' opens the full thread view (root + every reply).
                    <button type="button" class="more-replies"
                        on:click=move |_| open_thread.run(comment_id)>
                        {format!("답글 {}개 더 보기", c.reply_count.saturating_sub(INLINE_REPLY_LIMIT as u32))}
                        <img src="public/brand/icons/chevron-right.svg" alt=""/>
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
    if item.id == id {
      return Some(item);
    }
    for reply in &item.replies {
      if reply.id == id {
        return Some(reply);
      }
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
    if item.id == id {
      return Some(item);
    }
    if let Some(reply) = item.replies.iter_mut().find(|reply| reply.id == id) {
      return Some(reply);
    }
  }
  None
}
