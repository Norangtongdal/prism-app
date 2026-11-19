//! Login, profile, and tone suggestion overlays for the Comments screen.
use {
  crate::{components::comments::ActionConfirm, types::Screen},
  leptos::prelude::*,
};

pub(super) struct OverlayState {
  pub leave_to:          Option<RwSignal<Option<Screen>>>,
  pub login_prompt:      RwSignal<bool>,
  pub profile_data:      RwSignal<Option<serde_json::Value>>,
  pub profile_author_id: RwSignal<Option<i64>>,
  pub tone_suggestion:   RwSignal<Option<(String, String)>>,
  pub tone_bypass:       RwSignal<bool>,
  pub composer_text:     RwSignal<String>,
  pub composer_error:    RwSignal<String>,
}
pub(super) struct OverlayActions {
  pub submit_comment: Callback<()>,
  pub block_profile:  Callback<i64>,
  pub discard_leave:  Callback<()>,
}

pub(super) fn render(state: OverlayState, actions: OverlayActions) -> AnyView {
  let OverlayState {
    login_prompt,
    leave_to,
    profile_data,
    profile_author_id,
    tone_suggestion,
    tone_bypass,
    composer_text,
    composer_error,
  } = state;
  let OverlayActions {
    submit_comment: on_submit_comment,
    block_profile: on_block_profile,
    discard_leave,
  } = actions;
  view! { <>
            {move || profile_data.get().map(|data| view! {
                <super::sheets::SheetShell open=Signal::derive(|| true)
                    on_close=Callback::new(move |()| profile_data.set(None))
                    title="프로필" overlay_class="comments-sheet-overlay" section_class="comments-sheet">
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
                </super::sheets::SheetShell>
            }.into_any()).unwrap_or_else(|| view! { <span></span> }.into_any())}

            {move || tone_suggestion.get().map(|(original, suggestion)| view! {
                <super::sheets::SheetShell open=Signal::derive(|| true)
                    on_close=Callback::new(move |()| tone_suggestion.set(None))
                    title="이렇게 바꿔 볼까요?" overlay_class="comments-sheet-overlay" section_class="comments-sheet tone-suggestion">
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
                </super::sheets::SheetShell>
            }.into_any()).unwrap_or_else(|| view! { <span></span> }.into_any())}

            // ── Leave confirm ──────────────────────────────────────
            // MVP G: one shared confirm dialog backs both 작성 중 나가기 and
            // 삭제 확인. An empty draft never reaches here (the shell's guard
            // only fires while the draft is dirty), so leaving is immediate.
            {move || leave_to.and_then(|target| target.get().map(|_| view! {
                <ActionConfirm
                    title="댓글 작성을 그만둘까요?".into()
                    message="쓰던 내용은 저장되지 않아요.".into()
                    confirm_label="그만두기".into()
                    cancel_label="계속 쓰기".into()
                    tone="danger"
                    on_confirm=Callback::new(move |()| discard_leave.run(()))
                    on_cancel=Callback::new(move |()| target.set(None))/>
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
                                    on:click=move |_| login_prompt.set(false)>
                                    "로그인하기"
                                </button>
                            </div>
                        </div>
                    </div>
                }.into_any()
            } else { view! { <span></span> }.into_any() }}
    </> }.into_any()
}

pub(super) fn phrase_sheet(
  open: RwSignal<bool>,
  phrases: RwSignal<Vec<crate::types::SuggestionPhrase>>,
  text: RwSignal<String>,
  reply_text: RwSignal<String>,
  reply_parent: RwSignal<Option<i64>>,
) -> AnyView {
  // No M07 items means no sheet content: the sheet never renders a bare heading.
  view! { <Show when=move || open.get() && phrases.with(|items| !items.is_empty())>
        <super::sheets::SheetShell open=Signal::derive(move || open.get())
            on_close=Callback::new(move |()| open.set(false))
            title="추천 문구" overlay_class="comments-sheet-overlay" section_class="comments-sheet">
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
        </super::sheets::SheetShell>
    </Show> }.into_any()
}

pub(super) fn reply_unavailable(on_back: Callback<()>) -> AnyView {
  // Figma 8010:5393: centred empty-state character, title, message and an outlined action.
  view! { <section class="comments-unavailable" role="status">
      <crate::screens::states::EmptyState title="볼 수 없는 댓글이에요"
          message="삭제되었거나 신고·차단으로 숨겨진 댓글이에요"
          action_label="댓글 목록으로" on_action=on_back/>
  </section> }
  .into_any()
}
