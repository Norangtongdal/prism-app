//! Login, profile, and tone suggestion overlays for the Comments screen.
use crate::types::Screen;
use leptos::prelude::*;

pub(super) struct OverlayState {
    pub screen: RwSignal<Screen>,
    pub login_return_to: Option<RwSignal<Option<Screen>>>,
    pub leave_to: Option<RwSignal<Option<Screen>>>,
    pub login_prompt: RwSignal<bool>,
    pub profile_data: RwSignal<Option<serde_json::Value>>,
    pub profile_author_id: RwSignal<Option<i64>>,
    pub tone_suggestion: RwSignal<Option<(String, String)>>,
    pub tone_bypass: RwSignal<bool>,
    pub composer_text: RwSignal<String>,
    pub composer_error: RwSignal<String>,
}
pub(super) struct OverlayActions { pub submit_comment: Callback<()>, pub block_profile: Callback<i64>, pub discard_leave: Callback<()> }

/// Chrome class hooks shared by every comment-series sheet so their handle,
/// titled header, and 44px close match the home sheet. Exposed as a pure
/// function so a unit test can pin the exact `components.css` class names.
#[derive(Clone, Copy)]
pub(super) struct SheetChrome {
    pub handle: &'static str,
    pub header: &'static str,
    pub close: &'static str,
}

pub(super) fn sheet_chrome() -> SheetChrome {
    SheetChrome {
        handle: "prism-sheet-handle",
        header: "prism-sheet-header",
        close: "prism-sheet-close",
    }
}

pub(super) fn render(state: OverlayState, actions: OverlayActions) -> AnyView {
    let OverlayState { screen, login_prompt, login_return_to, leave_to, profile_data, profile_author_id, tone_suggestion, tone_bypass, composer_text, composer_error } = state;
    let OverlayActions { submit_comment: on_submit_comment, block_profile: on_block_profile, discard_leave } = actions;
    let chrome = sheet_chrome();
    view! { <>
            {move || profile_data.get().map(|data| view! {
                <div class="comments-sheet-overlay" role="presentation" on:click=move |_| profile_data.set(None)>
                    <section class="comments-sheet" role="dialog" aria-modal="true" aria-label="프로필"
                        on:click=|ev| ev.stop_propagation()>
                        <div class=chrome.handle aria-hidden="true"></div>
                        <header class=chrome.header>
                            <h2>"프로필"</h2>
                            <button type="button" class=chrome.close aria-label="닫기" on:click=move |_| profile_data.set(None)>"×"</button>
                        </header>
                        <strong>{data.get("nickname").and_then(serde_json::Value::as_str).unwrap_or("").to_owned()}</strong>
                        <p>{format!("최근 활동 {}", data.get("lastActive").and_then(serde_json::Value::as_i64).map(crate::components::comments::format_time).unwrap_or_default())}</p>
                        <div class="profile-stats">
                            <p>"남긴 의견 "{data.get("commentCount").and_then(serde_json::Value::as_u64).unwrap_or(0)}</p>
                            <p>"받은 전구 "{data.get("reactionCount").and_then(serde_json::Value::as_u64).unwrap_or(0)}</p>
                            <p>"이 이슈 의견 "{data.get("issueCommentCount").and_then(serde_json::Value::as_u64).unwrap_or(0)}</p>
                        </div>
                        {profile_author_id.get().map(|id| view! {
                            <button type="button" class="danger-text" on:click=move |_| on_block_profile.run(id)>"이 사용자 차단하기"</button>
                        })}
                    </section>
                </div>
            }.into_any()).unwrap_or_else(|| view! { <span></span> }.into_any())}

            {move || tone_suggestion.get().map(|(original, suggestion)| view! {
                <div class="comments-sheet-overlay" role="presentation">
                    <section class="comments-sheet tone-suggestion" role="dialog" aria-modal="true" aria-label="표현 수정 제안">
                        <div class=chrome.handle aria-hidden="true"></div>
                        <header class=chrome.header>
                            <h2>"이렇게 바꿔 볼까요?"</h2>
                            <button type="button" class=chrome.close aria-label="닫기" on:click=move |_| tone_suggestion.set(None)>"×"</button>
                        </header>
                        <p>"뜻은 그대로 두고, 공격적으로 읽힐 수 있는 표현만 다듬었어요."</p>
                        <h3>"내가 쓴 문장"</h3><p>{original.clone()}</p>
                        <h3>"제안"</h3><p>{suggestion.clone()}</p>
                        <p>"그대로 올리면 AI 톤 필터를 켠 사람에게는 가려질 수 있어요."</p>
                        <button type="button" on:click=move |_| {
                            composer_text.set(original.clone());
                            tone_suggestion.set(None);
                            tone_bypass.set(true);
                            on_submit_comment.run(());
                        }>
                            "내 문장 유지"
                        </button>
                        <button type="button" on:click=move |_| {
                            composer_text.set(suggestion.clone());
                            tone_suggestion.set(None);
                            tone_bypass.set(false);
                            composer_error.set("제안한 문장으로 바꿨어요. 확인하고 보내 주세요".into());
                        }>
                            "제안 적용"
                        </button>
                    </section>
                </div>
            }.into_any()).unwrap_or_else(|| view! { <span></span> }.into_any())}

            // ── Login prompt ───────────────────────────────────────
            {move || leave_to.and_then(|target| target.get().map(|_| view! {
                <div class="comments-sheet-overlay" role="presentation">
                    <section class="confirm-dialog" role="alertdialog" aria-label="댓글 작성을 그만둘까요?">
                        <h2>"댓글 작성을 그만둘까요?"</h2>
                        <p>"쓰던 내용은 저장되지 않아요."</p>
                        <button type="button" on:click=move |_| discard_leave.run(())>"그만두기"</button>
                        <button type="button" on:click=move |_| target.set(None)>"계속 쓰기"</button>
                    </section>
                </div>
            }.into_any()))}
            {move || if login_prompt.get() {
                view! {
                    <div class="confirm-overlay" on:click=move |_| login_prompt.set(false)>
                        <div class="confirm-dialog" role="alertdialog" aria-label="로그인 필요">
                            <h2>"로그인이 필요해요"</h2>
                            <p>"의견을 남기거나 반응하려면 로그인해 주세요."</p>
                            <div class="confirm-actions">
                                <button type="button" class="prism-button"
                                    on:click=move |_| login_prompt.set(false)>"취소"</button>
                                <button type="button" class="prism-button prism-button--primary"
                                    on:click=move |_| { login_prompt.set(false); if let Some(target) = login_return_to { target.set(Some(Screen::Comments)); } screen.set(Screen::Login); }>
                                    "로그인하기"
                                </button>
                            </div>
                        </div>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}
    </> }.into_any()
}

pub(super) fn phrase_sheet(open: RwSignal<bool>, phrases: RwSignal<Vec<crate::types::SuggestionPhrase>>, text: RwSignal<String>, reply_text: RwSignal<String>, reply_parent: RwSignal<Option<i64>>) -> AnyView {
    let chrome = sheet_chrome();
    view! { {move || if open.get() {
        view! { <div class="comments-sheet-overlay" role="presentation" on:click=move |_| open.set(false)>
            <section class="comments-sheet" role="dialog" aria-modal="true" aria-label="추천 문구" on:click=|ev| ev.stop_propagation()>
                <div class=chrome.handle aria-hidden="true"></div>
                <header class=chrome.header>
                    <h2>"추천 문구"</h2>
                    <button type="button" class=chrome.close aria-label="닫기" on:click=move |_| open.set(false)>"×"</button>
                </header>
                <p>"누르면 입력창에 들어가요. 자유롭게 고쳐 쓸 수 있어요."</p>
                {move || phrases.get().into_iter().map(|phrase| {
                    let insertion = phrase.text.clone();
                    view! { <button type="button" class="phrase-option" on:click=move |_| {
                        if reply_parent.get().is_some() {
                            crate::components::comments::insert_at_caret(reply_text, &format!("{insertion} "), "reply-composer-textarea");
                        } else {
                            crate::components::comments::insert_at_caret(text, &format!("{insertion} "), "composer-textarea");
                        }
                        open.set(false);
                    }><strong>{phrase.label}</strong><span>{phrase.text}</span></button> }
                }).collect_view()}
            </section>
        </div> }.into_any()
    } else { view! { <span></span> }.into_any() }} }.into_any()
}

pub(super) fn reply_unavailable(on_back: Callback<()>) -> AnyView {
    view! { <section class="comments-unavailable" role="status">
        <h2>"볼 수 없는 댓글이에요"</h2>
        <p>"삭제되었거나 신고·차단으로 숨겨진 댓글이에요"</p>
        <button type="button" on:click=move |_| on_back.run(())>"댓글 목록으로"</button>
    </section> }.into_any()
}

pub(super) fn posted_notice(open: RwSignal<bool>) -> AnyView {
    view! { <div class="feedback-banner" role="status"><span>"의견을 남겼어요"</span>
        <button type="button" class="feedback-dismiss" on:click=move |_| open.set(false)>"×"</button>
    </div> }.into_any()
}

#[cfg(test)]
mod tests {
    use super::sheet_chrome;

    const COMPONENTS_CSS: &str = include_str!("../../components.css");

    #[test]
    fn sheet_chrome_classes_are_defined_in_components_css() {
        let chrome = sheet_chrome();
        for class in [chrome.handle, chrome.header, chrome.close] {
            assert!(
                COMPONENTS_CSS.contains(class),
                "shared sheet class `{class}` is missing from components.css"
            );
        }
    }
}
