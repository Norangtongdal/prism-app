//! Composer and moderation interaction components for Comments.
use leptos::prelude::*;
use super::{MAX_COMMENT_LENGTH, is_link_only};

// ── Composer ──────────────────────────────────────────────────────

/// An inline composer for new comments or replies.
#[component]
pub fn Composer(
    #[prop(default = false)]
    is_reply: bool,
    #[prop(default = None)]
    reply_target: Option<String>,
    text: RwSignal<String>,
    error: RwSignal<String>,
    posting: RwSignal<bool>,
    on_submit: Callback<()>,
    on_cancel: Option<Callback<()>>,
    #[prop(default = None)] question: Option<RwSignal<String>>,
    #[prop(default = None)] suggestions: Option<RwSignal<Vec<String>>>,
    #[prop(default = None)] on_suggestion: Option<Callback<String>>,
    #[prop(default = None)] on_refresh: Option<Callback<()>>,
    #[prop(default = None)] on_focus: Option<Callback<()>>,
    #[prop(default = None)] on_more: Option<Callback<()>>,
    #[prop(default = None)] on_thought: Option<Callback<()>>,
) -> impl IntoView {
    let expected_mention = reply_target.as_ref().map(|nickname| format!("@{nickname} "));
    let ph = reply_target.as_ref().map(|nickname| format!("{nickname} 님에게 답글 남기기"))
        .unwrap_or_else(|| if is_reply { "답글을 입력해 주세요…".into() } else { "내 생각과 의견을 남겨 보세요".into() });
    view! {
        <form class="comment-composer" on:submit=move |ev| {
            ev.prevent_default();
            on_submit.run(());
        }>
            {move || if text.get().trim().is_empty() {
                let question_text = question.map(|q| q.get()).unwrap_or_else(|| "통행 제한, 누구에게 어떤 변화가 생길까요?".into());
                view! { <div class="suggest-bar" role="group" aria-label="생각해 볼 질문">
                    <span>{question_text}</span>
                    {on_refresh.map(|callback| view! { <button type="button" aria-label="다른 질문" on:click=move |_| callback.run(())>"↻"</button> })}
                </div> }.into_any()
            } else {
                let phrases = suggestions.map(|items| items.get()).unwrap_or_default();
                view! { <div class="suggest-bar" role="group" aria-label="이어 쓸 표현">
                    {phrases.into_iter().take(3).map(|phrase| {
                        let callback = on_suggestion;
                        let insert = phrase.clone();
                        view! { <button type="button" class="suggest-item"
                            on:click=move |_| if let Some(callback) = callback { callback.run(insert.clone()); }>{phrase}</button> }
                    }).collect_view()}
                    {on_more.map(|callback| view! { <button type="button" class="suggest-more" aria-label="추천 문구 더 보기" on:click=move |_| callback.run(())>"⌃"</button> })}
                </div> }.into_any()
            }}
            {reply_target.map(|t| view! {
                <div class="composer-reply-target">
                    <span class="reply-mention">{format!("@{}", t)}</span>
                    {on_cancel.map(|cb| view! {
                        <button type="button" class="composer-cancel" aria-label="답글 취소"
                            on:click=move |_| cb.run(())>"취소"</button>
                    })}
                </div>
            })}
            <textarea id="composer-textarea" maxlength=MAX_COMMENT_LENGTH
                prop:value=move || text.get()
                aria-describedby="composer-count composer-error"
                placeholder=ph
                disabled=move || posting.get()
                on:focus=move |_| if let Some(callback) = on_focus { callback.run(()); }
                on:input=move |ev| {
                    let value = event_target_value(&ev);
                    text.set(value.clone());
                    if is_reply && expected_mention.as_ref().is_some_and(|mention| !value.starts_with(mention)) {
                        if let Some(cancel) = on_cancel { cancel.run(()); }
                    }
                }></textarea>
            <small id="composer-count" class="counter">
                {move || format!("{} / {MAX_COMMENT_LENGTH}", text.get().trim().chars().count())}
            </small>
            <p id="composer-error" role="alert" class="form-error">{move || error.get()}</p>
            <div class="composer-actions">
                {on_thought.map(|callback| view! { <button type="button" class="composer-thought" aria-label="내 생각 정리" on:click=move |_| callback.run(())>"💡"</button> })}
                <button type="submit" disabled=move || posting.get() || text.get().trim().is_empty() || is_link_only(&text.get())
                    class="prism-button prism-button--primary">
                    {move || if posting.get() { "등록 중…" } else { if is_reply { "답글 등록" } else { "댓글 등록" } }}
                </button>
            </div>
        </form>
    }
}

// ── Comment menu (dropdown) ───────────────────────────────────────

/// Actions available in the comment context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Reply,
    Edit,
    Delete,
    Report,
    Block,
    Cancel,
}

/// Dropdown menu for comment interactions: my comments get edit/delete,
/// other comments get report/block.
#[component]
pub fn CommentMenu(
    mine: bool,
    on_action: Callback<MenuAction>,
    on_close: Callback<()>,
) -> impl IntoView {
    let items: Vec<(&'static str, MenuAction)> = if mine {
        vec![
            ("수정하기", MenuAction::Edit),
            ("삭제하기", MenuAction::Delete),
        ]
    } else {
        vec![
            ("답글 달기", MenuAction::Reply),
            ("신고하기", MenuAction::Report),
            ("이 사용자 차단", MenuAction::Block),
        ]
    };
    view! {
        <div class="comment-menu-overlay" on:click=move |_| on_close.run(())>
            <div class="comment-menu" role="menu" aria-label="댓글 메뉴">
                {items.into_iter().map(|(label, action)| {
                    view! {
                        <button type="button" class=if matches!(action, MenuAction::Delete | MenuAction::Block) { "comment-menu-item danger-text" } else { "comment-menu-item" } role="menuitem"
                            on:click=move |_| on_action.run(action)>
                            {label}
                        </button>
                    }
                }).collect_view()}
                <button type="button" class="comment-menu-item comment-menu-cancel" role="menuitem"
                    on:click=move |_| on_action.run(MenuAction::Cancel)>
                    "취소"
                </button>
            </div>
        </div>
    }
}

// ── Report reason sheet ───────────────────────────────────────────

/// Bottom-sheet picker for report reasons.
#[component]
pub fn ReportSheet(
    nickname: String,
    on_submit: Callback<(crate::types::ReportReason, String, bool)>,
    on_close: Callback<()>,
) -> impl IntoView {
    let selected = RwSignal::new(None::<crate::types::ReportReason>);
    let note = RwSignal::new(String::new());
    let block_user = RwSignal::new(false);
    let reasons = [
        (crate::types::ReportReason::Spam, "스팸·광고"),
        (crate::types::ReportReason::Harassment, "인신공격·괴롭힘"),
        (crate::types::ReportReason::Misinformation, "허위 정보"),
        (crate::types::ReportReason::HateSpeech, "혐오 표현"),
        (crate::types::ReportReason::Insult, "욕설·비하"),
        (crate::types::ReportReason::PersonalInformation, "개인정보 노출"),
        (crate::types::ReportReason::Other, "기타"),
    ];
    view! {
        <div class="report-sheet-overlay" on:click=move |_| on_close.run(())>
            <div class="bottom-sheet" role="dialog" aria-label="신고 사유 선택">
                <h2>"신고하기"</h2>
                <p>{format!("{} 님의 댓글을 신고하는 이유를 골라 주세요.", nickname)}</p>
                <ul class="report-reason-list">
                    {reasons.into_iter().map(|(reason, label)| {
                        view! {
                            <li><button type="button" class="report-reason-item" aria-pressed=move || selected.get() == Some(reason)
                                on:click=move |_| selected.set(Some(reason))>{label}</button></li>
                        }
                    }).collect_view()}
                </ul>
                <textarea maxlength="500" placeholder="추가로 알려줄 내용 (선택)"
                    prop:value=move || note.get()
                    on:input=move |ev| note.set(event_target_value(&ev))></textarea>
                <label><input type="checkbox" prop:checked=move || block_user.get()
                    on:change=move |ev| block_user.set(event_target_checked(&ev))/>"이 사용자도 차단하기"</label>
                <button type="button" class="report-submit" disabled=move || selected.get().is_none()
                    on:click=move |_| if let Some(reason) = selected.get() { on_submit.run((reason, note.get(), block_user.get())); }>
                    "신고하기"
                </button>
                <button type="button" class="report-cancel" on:click=move |_| on_close.run(())>"취소"</button>
            </div>
        </div>
    }
}

// ── Confirm dialog (for delete/block) ─────────────────────────────

/// Action confirmation dialog with confirm/cancel.
#[component]
pub fn ActionConfirm(
    title: String,
    message: String,
    confirm_label: String,
    tone: &'static str,
    on_confirm: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let btn_class = if tone == "danger" {
        "prism-button--danger"
    } else {
        "prism-button--primary"
    };
    let accessible_title = title.clone();
    view! {
        <div class="confirm-overlay" on:click=move |_| on_cancel.run(())>
            <div class="confirm-dialog" role="alertdialog" aria-label=accessible_title>
                <h2>{title}</h2>
                <p>{message}</p>
                <div class="confirm-actions">
                    <button type="button" class="prism-button" on:click=move |_| on_cancel.run(())>"취소"</button>
                    <button type="button" class=btn_class on:click=move |_| on_confirm.run(())>{confirm_label}</button>
                </div>
            </div>
        </div>
    }
}
