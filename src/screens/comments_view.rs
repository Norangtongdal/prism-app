//! Presentation-only Comments screen view; state and network effects stay in comments.rs.
use crate::{components::comments::{self as ui, ActionConfirm, CommentMenu, Composer, ReportSheet, MenuAction}, types::{CommentSort, ReportReason, Screen}};
use leptos::prelude::*;
use super::comments_state::{ActiveSheet, CommentsState};
pub(super) struct ViewState {
    pub screen: RwSignal<Screen>,
    pub token: Option<RwSignal<Option<String>>>,
    pub selected: Option<RwSignal<Option<crate::types::Article>>>,
    pub comments: RwSignal<CommentsState>,
    pub sort: RwSignal<CommentSort>,
    pub sort_menu_open: RwSignal<bool>,
    pub tone_filter: RwSignal<bool>,
    pub filter_sheet_open: RwSignal<bool>,
    pub block_count: RwSignal<u32>,
    pub composer_text: RwSignal<String>,
    pub composer_error: RwSignal<String>,
    pub posting: RwSignal<bool>,
    pub login_prompt: RwSignal<bool>,
    pub active_sheet: RwSignal<ActiveSheet>,
    pub reply_parent_id: RwSignal<Option<i64>>,
    pub reply_text: RwSignal<String>,
    pub reply_error: RwSignal<String>,
    pub editing_id: RwSignal<Option<i64>>,
    pub editing_text: RwSignal<String>,
    pub editing_error: RwSignal<String>,
    pub delete_completed: RwSignal<bool>,
    pub report_done: RwSignal<bool>,
    pub block_done: RwSignal<bool>,
    pub hidden_reported: RwSignal<Vec<i64>>,
    pub profile_data: RwSignal<Option<serde_json::Value>>,
    pub profile_author_id: RwSignal<Option<i64>>,
    pub tone_suggestion: RwSignal<Option<(String, String)>>,
    pub tone_bypass: RwSignal<bool>,
    pub suggestion_question: RwSignal<String>,
    pub phrase_suggestions: RwSignal<Vec<String>>,
    pub m07_phrases: RwSignal<Vec<crate::types::SuggestionPhrase>>,
    pub phrase_sheet_open: RwSignal<bool>,
}
pub(super) struct ViewActions {
    pub submit_comment: Callback<()>,
    pub submit_reply: Callback<()>,
    pub submit_edit: Callback<i64>,
    pub handle_menu: Callback<(i64, MenuAction)>,
    pub submit_report: Callback<(i64, ReportReason, String, bool)>,
    pub confirm_delete: Callback<i64>,
    pub confirm_block: Callback<i64>,
    pub toggle_react: Callback<i64>,
    pub load_replies: Callback<i64>,
    pub open_profile: Callback<i64>,
    pub block_profile: Callback<i64>,
    pub unhide_reported: Callback<i64>,
    pub begin_reply: Callback<i64>,
    pub refresh_suggestions: Callback<()>,
    pub open_thought: Callback<()>,
    pub retry: Callback<()>,
}
pub(super) fn view(state: ViewState, actions: ViewActions) -> AnyView {
    let ViewState { screen, token, selected, comments, sort, sort_menu_open, tone_filter, filter_sheet_open, block_count, composer_text, composer_error, posting,
        login_prompt, active_sheet, reply_parent_id, reply_text, reply_error, editing_id,
        editing_text, editing_error, delete_completed, report_done, block_done, hidden_reported, profile_data, profile_author_id,
        tone_suggestion, tone_bypass, suggestion_question, phrase_suggestions, m07_phrases, phrase_sheet_open } = state;
    let ViewActions { submit_comment: on_submit_comment, submit_reply: on_submit_reply,
        submit_edit: on_submit_edit, handle_menu: on_handle_menu, submit_report: on_submit_report,
        confirm_delete: on_confirm_delete, confirm_block: on_confirm_block,
        toggle_react: on_toggle_react, load_replies: on_load_replies,
        open_profile: on_profile, block_profile: on_block_profile, unhide_reported, begin_reply, refresh_suggestions, open_thought, retry: on_retry } = actions;
    view! {
        <section class="comments-section" aria-label="댓글">
            {move || selected.and_then(|state| state.get().map(|article| view! {
                <header class="comments-issue-header">
                    <p class="eyebrow">{article.category}</p>
                    <h1>{article.title}</h1>
                </header>
            }.into_any()))}
            {super::comments_controls::render(super::comments_controls::ControlsState {
                sort, sort_menu_open, tone_filter, filter_sheet_open, block_count,
            })}
            // ── Composer ───────────────────────────────────────────
            <Composer
                text=composer_text
                error=composer_error
                posting=posting
                on_submit=Callback::new(move |()| on_submit_comment.run(()))
                on_cancel=None
                on_focus=Some(Callback::new(move |()| if token.and_then(|state| state.get_untracked()).is_none() { login_prompt.set(true); }))
                question=Some(suggestion_question)
                suggestions=Some(phrase_suggestions)
                on_suggestion=Some(Callback::new(move |phrase: String| composer_text.update(|text| {
                    if !text.ends_with(' ') { text.push(' '); }
                    text.push_str(&phrase);
                    text.push(' ');
                })))
                on_more=Some(Callback::new(move |()| phrase_sheet_open.set(true)))
                on_refresh=Some(refresh_suggestions)
                on_thought=Some(open_thought)
            />
            // ── Reply composer (shown when replying) ──────────────
            {move || reply_parent_id.get().map(|parent_id| {
                let target_author = comments.with(|state| {
                    if let CommentsState::Ready(items) = state {
                        super::comments_render::find_comment(items, parent_id).map(|c| c.author.clone())
                    } else { None }
                });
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
                                reply_text.set(String::new());
                                reply_error.set(String::new());
                            }))
                            on_focus=Some(Callback::new(move |()| if token.and_then(|state| state.get_untracked()).is_none() { login_prompt.set(true); }))
                            question=Some(suggestion_question)
                            suggestions=Some(phrase_suggestions)
                            on_suggestion=Some(Callback::new(move |phrase: String| reply_text.update(|text| {
                                if !text.ends_with(' ') { text.push(' '); }
                                text.push_str(&phrase);
                                text.push(' ');
                            })))
                            on_more=Some(Callback::new(move |()| phrase_sheet_open.set(true)))
                            on_refresh=Some(refresh_suggestions)
                            on_thought=Some(open_thought)
                        />
                    </div>
                }
            })}
            // ── Edit inline editor ─────────────────────────────────
            {move || editing_id.get().map(|edit_id| {
                view! {
                    <div class="edit-inline-wrapper">
                        <form on:submit=move |ev| {
                            ev.prevent_default();
                            on_submit_edit.run(edit_id);
                        }>
                            <textarea maxlength=ui::MAX_COMMENT_LENGTH
                                prop:value=move || editing_text.get()
                                placeholder="댓글을 수정해 주세요…"
                                on:input=move |ev| editing_text.set(event_target_value(&ev))></textarea>
                            <small class="counter">
                                {move || format!("{} / {}", editing_text.get().trim().chars().count(), ui::MAX_COMMENT_LENGTH)}
                            </small>
                            <p role="alert" class="form-error">{move || editing_error.get()}</p>
                            <div class="edit-actions">
                                <button type="button" class="prism-button prism-button--ghost"
                                    on:click=move |_| editing_id.set(None)>
                                    "취소"
                                </button>
                                <button type="submit" class="prism-button prism-button--primary"
                                    disabled=move || posting.get() || editing_text.get().trim().is_empty()>
                                    "수정 완료"
                                </button>
                            </div>
                        </form>
                    </div>
                }
            })}
            // ── Feedback banners ───────────────────────────────────
            {move || if delete_completed.get() {
                view! {
                    <div class="feedback-banner" role="status">
                        <span>"댓글이 삭제되었어요"</span>
                        <button type="button" class="feedback-dismiss"
                            on:click=move |_| delete_completed.set(false)>"×"</button>
                    </div>
                }.into_any()
            } else if report_done.get() {
                view! {
                    <div class="feedback-banner" role="status">
                        <span>"신고가 접수되었어요"</span>
                        <button type="button" class="feedback-dismiss"
                            on:click=move |_| report_done.set(false)>"×"</button>
                    </div>
                }.into_any()
            } else if block_done.get() {
                view! {
                    <div class="feedback-banner" role="status">
                        <span>"차단되었어요"</span>
                        <button type="button" class="feedback-dismiss"
                            on:click=move |_| block_done.set(false)>"×"</button>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}
            // ── Comment list ───────────────────────────────────────
            {move || match comments.get() {
                CommentsState::Loading => view! {
                    <div class="comments-loading" role="status" aria-busy="true">
                        <p>"댓글을 불러오는 중…"</p>
                    </div>
                }.into_any(),
                CommentsState::Failed(msg) => view! {
                    <div class="comments-error" role="alert">
                        <p>{msg}</p>
                        <button class="prism-button" on:click=move |_| on_retry.run(())>
                            "다시 시도"
                        </button>
                    </div>
                }.into_any(),
                CommentsState::Ready(items) if items.is_empty() => view! {
                    <div class="comments-empty" role="status">
                        <p>"아직 댓글이 없어요"</p>
                        <span>"이 이슈에 대한 첫 의견을 남겨 보세요."</span>
                    </div>
                }.into_any(),
                CommentsState::Ready(items) => {
                    let items = items.clone();
                    view! {
                        <div class="comments-list">
                            {items.into_iter().map(|comment| {
                                super::comments_render::render_comment(
                                    comment, super::comments_render::ThreadContext {
                                        active_sheet,
                                        toggle_react: on_toggle_react, load_all_replies: on_load_replies,
                                        on_profile, hidden_reported, unhide_reported, begin_reply,
                                    },
                                )
                            }).collect_view()}
                        </div>
                    }
                }.into_any(),
            }}
            // ── Overlays ───────────────────────────────────────────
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
                    view! {
                        <ReportSheet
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
                            tone="danger"
                            on_confirm=Callback::new(move |()| on_confirm_block.run(author_id))
                            on_cancel=Callback::new(move |()| active_sheet.set(ActiveSheet::None))/>
                    }.into_any()
                },
                ActiveSheet::None => view! { <span></span> }.into_any(),
            }}
            {move || if phrase_sheet_open.get() {
                view! { <div class="comments-sheet-overlay" role="presentation" on:click=move |_| phrase_sheet_open.set(false)>
                    <section class="comments-sheet" role="dialog" aria-modal="true" aria-label="추천 문구" on:click=|ev| ev.stop_propagation()>
                        <header><h2>"추천 문구"</h2><button type="button" aria-label="닫기" on:click=move |_| phrase_sheet_open.set(false)>"×"</button></header>
                        <p>"누르면 입력창에 들어가요. 자유롭게 고쳐 쓸 수 있어요."</p>
                        {move || m07_phrases.get().into_iter().map(|phrase| {
                            let text = phrase.text.clone();
                            view! { <button type="button" class="phrase-option" on:click=move |_| {
                                composer_text.update(|body| { if !body.ends_with(' ') { body.push(' '); } body.push_str(&text); body.push(' '); });
                                phrase_sheet_open.set(false);
                            }><strong>{phrase.label}</strong><span>{phrase.text}</span></button> }
                        }).collect_view()}
                    </section>
                </div> }.into_any()
            } else { view! { <span></span> }.into_any() }}
            {super::comments_view_sheets::render(
                super::comments_view_sheets::OverlayState {
                    screen, login_prompt, profile_data, profile_author_id, tone_suggestion, tone_bypass, composer_text, composer_error,
                },
                super::comments_view_sheets::OverlayActions { submit_comment: on_submit_comment, block_profile: on_block_profile },
            )}
        </section>
    }.into_any()
}
