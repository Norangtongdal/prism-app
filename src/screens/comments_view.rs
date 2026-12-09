//! Presentation-only Comments screen view; state and network effects stay in
//! comments.rs.
use {
  super::comments_state::{ActiveSheet, CommentsState},
  crate::{
    components::comments::{
      ActionConfirm, CommentMenu, CommentsEmptyState, CommentsErrorState, CommentsLoadingState, Composer, MenuAction,
      ReportSheet,
    },
    types::{CommentSort, ReportReason, Screen},
  },
  leptos::prelude::*,
};
pub(super) struct ViewState {
  pub screen:              RwSignal<Screen>,
  pub token:               Option<RwSignal<Option<String>>>,
  pub leave_to:            Option<RwSignal<Option<Screen>>>,
  pub comments:            RwSignal<CommentsState>,
  pub issue_header:        RwSignal<Option<crate::types::IssueHeader>>,
  pub save_control:        crate::screens::issue_tabs::IssueSaveControl,
  pub tab_navigation:      Callback<Screen>,
  pub cluster_filter:      Option<RwSignal<Option<String>>>,
  pub sort:                RwSignal<CommentSort>,
  pub sort_menu_open:      RwSignal<bool>,
  pub tone_filter:         RwSignal<bool>,
  pub filter_sheet_open:   RwSignal<bool>,
  pub block_count:         RwSignal<u32>,
  pub composer_text:       RwSignal<String>,
  pub composer_error:      RwSignal<String>,
  pub composer_retryable:  RwSignal<bool>,
  /// One-line hint shown above the composer after an AI draft is applied
  /// (Figma 8010:558). Empty hides it.
  pub draft_notice:        RwSignal<String>,
  pub posting:             RwSignal<bool>,
  pub comment_posted:      RwSignal<bool>,
  pub reauth_failed:       RwSignal<bool>,
  pub login_prompt:        RwSignal<bool>,
  pub active_sheet:        RwSignal<ActiveSheet>,
  pub reply_parent_id:     RwSignal<Option<i64>>,
  pub reply_target_author: RwSignal<Option<String>>,
  pub thread_root:         RwSignal<Option<i64>>,
  pub reply_text:          RwSignal<String>,
  pub reply_error:         RwSignal<String>,
  pub reply_retryable:     RwSignal<bool>,
  pub editing_id:          RwSignal<Option<i64>>,
  pub editing_text:        RwSignal<String>,
  pub editing_error:       RwSignal<String>,
  pub delete_completed:    RwSignal<bool>,
  pub report_done:         RwSignal<bool>,
  pub block_done:          RwSignal<bool>,
  pub hidden_reported:     RwSignal<Vec<i64>>,
  pub profile_data:        RwSignal<Option<serde_json::Value>>,
  pub profile_author_id:   RwSignal<Option<i64>>,
  pub tone_suggestion:     RwSignal<Option<(String, String)>>,
  pub tone_bypass:         RwSignal<bool>,
  pub suggestion_question: RwSignal<String>,
}
pub(super) struct ViewActions {
  pub submit_comment:      Callback<()>,
  pub submit_reply:        Callback<()>,
  pub submit_edit:         Callback<i64>,
  pub handle_menu:         Callback<(i64, MenuAction)>,
  pub submit_report:       Callback<(i64, ReportReason, String, bool)>,
  pub confirm_delete:      Callback<i64>,
  pub confirm_block:       Callback<i64>,
  pub toggle_react:        Callback<i64>,
  /// Opens the 5-7 reply thread (root + all replies) for a comment id.
  pub open_thread:         Callback<i64>,
  pub open_profile:        Callback<i64>,
  pub block_profile:       Callback<i64>,
  pub unhide_reported:     Callback<i64>,
  pub begin_reply:         Callback<i64>,
  pub back_from_replies:   Callback<()>,
  pub refresh_suggestions: Callback<()>,
  pub open_thought:        Callback<()>,
  pub retry:               Callback<()>,
  pub discard_leave:       Callback<()>,
}
pub(super) fn view(state: ViewState, actions: ViewActions) -> AnyView {
  let ViewState {
    screen,
    token,
    leave_to,
    comments,
    issue_header,
    save_control,
    tab_navigation,
    cluster_filter,
    sort,
    sort_menu_open,
    tone_filter,
    filter_sheet_open,
    block_count,
    composer_text,
    composer_error,
    composer_retryable,
    draft_notice,
    posting,
    comment_posted,
    reauth_failed,
    login_prompt,
    active_sheet,
    reply_parent_id,
    reply_target_author,
    thread_root,
    reply_text,
    reply_error,
    reply_retryable,
    editing_id,
    editing_text,
    editing_error,
    delete_completed,
    report_done,
    block_done,
    hidden_reported,
    profile_data,
    profile_author_id,
    tone_suggestion,
    tone_bypass,
    suggestion_question,
  } = state;
  let post_card_closed = RwSignal::new(false);
  Effect::new(move |_| { if comment_posted.get() { post_card_closed.set(false); } });
  // The 5-7 thread view is active only for the root opened by the thread entry;
  // inline 5-16 reply mode (`reply_parent_id` alone) keeps the full list.
  let in_thread = move || thread_root.get().is_some() && thread_root.get() == reply_parent_id.get();
  let ViewActions {
    submit_comment: on_submit_comment,
    submit_reply: on_submit_reply,
    submit_edit: on_submit_edit,
    handle_menu: on_handle_menu,
    submit_report: on_submit_report,
    confirm_delete: on_confirm_delete,
    confirm_block: on_confirm_block,
    toggle_react: on_toggle_react,
    open_thread: on_open_thread,
    open_profile: on_profile,
    block_profile: on_block_profile,
    unhide_reported,
    begin_reply,
    back_from_replies,
    refresh_suggestions,
    open_thought,
    retry: on_retry,
    discard_leave,
  } = actions;
  view! {
        <section class="comments-section" aria-label="댓글">
            // Figma 8010:5361: the reply thread shows only the 답글 header, the root
            // comment, its replies and the reply composer — no issue header or tabs.
            {move || if in_thread() {
                view! { <span></span> }.into_any()
            } else if let Some(header) = issue_header.get() {
                view! { <crate::components::issue_header::IssueHeaderView header=header/> }.into_any()
            } else {
                // Only the resolved issue has a header. The selected article's own
                // title used to stand in here, which showed the original article
                // headline on every tab switch until the issue lookup answered.
                view! { <span></span> }.into_any()
            }}
            {move || if in_thread() {
                view! { <header class="comments-replies-header">
                    <button type="button" aria-label="댓글 목록으로" on:click=move |_| { thread_root.set(None); back_from_replies.run(()); }>"‹"</button>
                    <h2>"답글"</h2>
                </header> }.into_any()
            } else {
                view! { <>
            <crate::components::step_bar::StepBar step=3
                on_back=Callback::new(move |()| tab_navigation.run(Screen::Home))/>
            <crate::screens::issue_tabs::IssueTabs active=Screen::Comments on_navigate=tab_navigation
                save=Some(save_control)/>
            {super::comments_controls::render(super::comments_controls::ControlsState {
                sort, sort_menu_open, tone_filter, filter_sheet_open, block_count, screen,
            })}
            // Figma 8010:5404: while replying, only the reply composer shows.
            <div class=move || if reply_parent_id.get().is_some() { "comments-main-composer is-reply-active" } else { "comments-main-composer" }>
            <crate::components::coach::Coach key="composer" text="초안을 고친 뒤 보내기를 눌러요" class="coach-composer".to_owned()/>
            <Composer
                text=composer_text
                error=composer_error
                posting=posting
                notice=Some(draft_notice)
                on_submit=Callback::new(move |()| on_submit_comment.run(()))
                on_cancel=None
                on_focus=Some(Callback::new(move |()| super::comments_state::restore_session(token, reauth_failed)))
                question=Some(suggestion_question)
                question_visible=Some(leptos::prelude::Signal::derive(move || {
                    comments.with(|state| matches!(state, CommentsState::Ready(items) if !items.is_empty()))
                }))
                on_refresh=Some(refresh_suggestions)
                on_thought=Some(open_thought)
                on_retry=Some(Callback::new(move |()| if composer_retryable.get() { on_submit_comment.run(()); }))
                retryable=Some(composer_retryable)
            />
            </div>
                </> }.into_any()
            }}
            {move || reply_parent_id.get().map(|parent_id| {
                let target_author = reply_target_author.get().or_else(|| comments.with(|state| {
                    if let CommentsState::Ready(items) = state {
                        super::comments_render::find_comment(items, parent_id).map(|c| c.author.clone())
                    } else { None }
                }));
                view! {
                    <div class="reply-composer-wrapper">
                        <Composer
                            is_reply=true
                            reply_target=target_author
                            text=reply_text
                            error=reply_error
                            posting=posting
                            on_submit=Callback::new(move |()| on_submit_reply.run(()))
                            on_cancel=Some(Callback::new(move |()| {
                                reply_parent_id.set(None);
                                reply_target_author.set(None);
                                reply_text.set(String::new());
                                reply_error.set(String::new());
                            }))
                            on_focus=Some(Callback::new(move |()| super::comments_state::restore_session(token, reauth_failed)))
                            retryable=Some(reply_retryable)
                            on_retry=Some(Callback::new(move |()| on_submit_reply.run(())))
                            question=Some(suggestion_question)
                            on_refresh=Some(refresh_suggestions)
                            on_thought=Some(open_thought)
                        />
                    </div>
                }
            })}
            // Demo: after a post, a card offers the opinion map instead of a toast.
            {move || (comment_posted.get() && !post_card_closed.get()).then(|| view! {
                <div class="post-next-layer">
                    <div class="post-next-dim" on:click=move |_| post_card_closed.set(true)></div>
                    <section class="post-next-card" role="dialog" aria-label="의견을 남겼어요">
                        <h2>"의견을 남겼어요!"</h2>
                        <p>"다른 사람들은 어떻게 생각할까요? 내 의견이 의견 지도 어디쯤인지 확인해 보세요."</p>
                        <button type="button" class="prism-button prism-button--primary"
                            on:click=move |_| { post_card_closed.set(true); tab_navigation.run(Screen::OpinionMap); }>
                            "다음: 의견 지도 보러 가기"<img src="public/brand/demo/chevron-right-brand.svg" alt=""/></button>
                    </section>
                </div>
            })}
            // MVP G: one shared bottom toast for every other transient confirmation.
            {move || {
                let (open, message) = if delete_completed.get() {
                    (Some(delete_completed), "댓글을 삭제했어요")
                } else if report_done.get() {
                    (Some(report_done), "신고가 접수되었어요")
                } else if block_done.get() {
                    (Some(block_done), "차단되었어요")
                } else {
                    (None, "")
                };
                open.map(|open| view! {
                    <crate::components::toast::Toast open=open message=message.to_owned()/>
                })
            }}
            <crate::components::toast::Toast open=reauth_failed message="연결이 불안정해요. 잠시 후 다시 시도해 주세요".to_owned()/>
            {move || match comments.get() {
                CommentsState::Loading => view! { <CommentsLoadingState/> }.into_any(),
                CommentsState::Failed(_message) => view! { <CommentsErrorState on_retry=on_retry/> }.into_any(),
                // Figma 8010:5393: a hidden (reported/blocked) or missing root is
                // unavailable. A deleted root (8010:5377) keeps its replies visible.
                CommentsState::Ready(items) if reply_parent_id.get().filter(|_| in_thread()).is_some_and(|id| {
                    hidden_reported.get().contains(&id)
                        || super::comments_render::find_comment(&items, id).is_none()
                }) => super::comments_view_sheets::reply_unavailable(back_from_replies),
                CommentsState::Ready(items) if items.is_empty() => view! { <CommentsEmptyState/> }.into_any(),
                CommentsState::Ready(items) => {
                    let reply_root = reply_parent_id.get().filter(|_| in_thread());
                    let cluster = cluster_filter.and_then(|filter| filter.get());
                    let items = items.iter().filter(|item| {
                        reply_root.is_none_or(|id| item.id == id)
                            && cluster.as_ref().is_none_or(|name| item.cluster.as_ref() == Some(name))
                    }).cloned().collect::<Vec<_>>();
                    if items.is_empty() { view! { <CommentsEmptyState/> }.into_any() } else { view! {
                        <div class="comments-list">
                            {items.into_iter().map(|comment| {
                                super::comments_render::render_comment(
                                    comment, super::comments_render::ThreadContext {
                                        active_sheet, editing_id, editing_text, editing_error, posting,
                                        submit_edit: on_submit_edit, toggle_react: on_toggle_react,
                                        on_profile, hidden_reported, unhide_reported, begin_reply, open_thread: on_open_thread,
                                        reply_target: reply_parent_id,
                                        show_all_replies: reply_root.is_some(),
                                    },
                                )
                            }).collect_view()}
                        </div>
                    }.into_any() }
                }.into_any(),
            }}
            {move || match active_sheet.get() {
                ActiveSheet::Menu(comment_id) => {
                    let mine = comments.with(|state| {
                        if let CommentsState::Ready(items) = state {
                            super::comments_render::find_comment(items, comment_id).map(|c| c.mine).unwrap_or(false)
                        } else { false }
                    });
                    view! {
                        <CommentMenu mine=mine
                            on_action=Callback::new(move |a| on_handle_menu.run((comment_id, a)))
                            on_close=Callback::new(move |()| active_sheet.set(ActiveSheet::None))/>
                    }.into_any()
                },
                ActiveSheet::Report(comment_id) => {
                    let nickname = comments.with(|state| match state {
                        CommentsState::Ready(items) => super::comments_render::find_comment(items, comment_id).map(|comment| comment.author.clone()).unwrap_or_default(),
                        _ => String::new(),
                    });
                    view! {
                        <ReportSheet
                            nickname=nickname
                            on_submit=Callback::new(move |(reason, note, block_user)| on_submit_report.run((comment_id, reason, note, block_user)))
                            on_close=Callback::new(move |()| active_sheet.set(ActiveSheet::None))/>
                    }.into_any()
                },
                ActiveSheet::DeleteConfirm(comment_id) => {
                    view! {
                        <ActionConfirm
                            title="댓글을 삭제할까요?".into()
            message="삭제한 댓글은 되돌릴 수 없어요. 달린 답글이 있으면 '삭제된 댓글이에요'로 남아요.".into()
                            confirm_label="삭제".into()
                            cancel_label="취소".into()
                            tone="danger"
                            on_confirm=Callback::new(move |()| on_confirm_delete.run(comment_id))
                            on_cancel=Callback::new(move |()| active_sheet.set(ActiveSheet::None))/>
                    }.into_any()
                },
                ActiveSheet::BlockConfirm(name, author_id) => {
                    view! {
                        <ActionConfirm
                            title=format!("{name}님을 차단할까요?")
                            message="이 사용자의 댓글과 답글이 더 이상 보이지 않아요. 설정의 차단 목록에서 언제든 해제할 수 있어요.".into()
                            confirm_label="차단".into()
                            cancel_label="취소".into()
                            tone="danger"
                            on_confirm=Callback::new(move |()| on_confirm_block.run(author_id))
                            on_cancel=Callback::new(move |()| active_sheet.set(ActiveSheet::None))/>
                    }.into_any()
                },
                ActiveSheet::None => view! { <span></span> }.into_any(),
            }}
            {super::comments_view_sheets::render(
                super::comments_view_sheets::OverlayState {
                    login_prompt, leave_to, profile_data, profile_author_id, tone_suggestion, tone_bypass, composer_text, composer_error,
                },
                super::comments_view_sheets::OverlayActions { submit_comment: on_submit_comment, block_profile: on_block_profile, discard_leave },
            )}
        </section>
    }.into_any()
}
