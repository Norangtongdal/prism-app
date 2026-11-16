//! Debug-only overlays for the 38 Comments frame states.
use {crate::debug::CommentsFixture as F, leptos::prelude::*};

pub(super) fn overlay(frame: F) -> Option<AnyView> {
  let view = match frame {
        F::SortMenu => view! { <div class="comments-sort-menu fixture-menu"><button>"최신순"</button><button>"반응순"</button><button>"다양한 의견 보기"</button></div> }.into_any(),
        F::SortDiverse => view! { <div class="fixture-groups"><h3>"대기질·건강"</h3><h3>"대중교통 대안"</h3><h3>"기타"</h3></div> }.into_any(),
        F::FilterSheet => view! { <section class="comments-sheet fixture-sheet"><h2>"댓글 필터"</h2><p>"공격적인 표현 숨기기"</p><p>"욕설·혐오·인신공격이 담긴 댓글을 가려요. 가려진 댓글은 '허용 범위 내 보기'로 다듬어진 문장을 볼 수 있어요."</p><button>"차단한 사용자 관리　1명"</button><div class="prism-sheet-safe-area" aria-hidden="true"></div></section> }.into_any(),
        F::Profile => view! { <section class="comments-sheet fixture-sheet"><h2>"프로필"</h2><strong>"도심출근러"</strong><p>"최근 활동 2시간 전"</p><p>"남긴 의견　23"</p><p>"받은 전구　41"</p><p>"이 이슈 의견　1"</p><button>"이 사용자 차단하기"</button><div class="prism-sheet-safe-area" aria-hidden="true"></div></section> }.into_any(),
        F::ComposeToneSuggestion => view! { <section class="comments-sheet fixture-sheet tone-suggestion"><h2>"이렇게 바꿔 볼까요?"</h2><p>"뜻은 그대로 두고, 공격적으로 읽힐 수 있는 표현만 다듬었어요."</p><h3>"내가 쓴 문장"</h3><p>"찬성하는 사람들은 현장 상황을 하나도 모르는 것 같아요."</p><h3>"제안"</h3><p>"찬성하시는 분들이 현장 상황도 함께 고려해 주셨으면 해요."</p><p>"그대로 올리면 AI 톤 필터를 켠 사람에게는 가려질 수 있어요."</p><button>"내 문장 유지"</button><button>"제안 적용"</button><div class="prism-sheet-safe-area" aria-hidden="true"></div></section> }.into_any(),
        F::ComposeSuggestionApplied => view! { <div class="feedback-banner">"제안한 문장으로 바꿨어요. 확인하고 보내 주세요"</div> }.into_any(),
        F::ComposePhraseApplied => view! { <div class="feedback-banner">"문구를 입력했어요. 내용을 확인하고 보내 주세요"</div> }.into_any(),
        F::ComposePosting => view! { <div class="composer-posting" role="status">"게시 중…"</div> }.into_any(),
        F::ComposeFailed => view! { <div class="comments-error" role="alert"><p>"게시하지 못했어요. 작성한 내용은 그대로 있어요"</p><button>"다시 시도"</button></div> }.into_any(),
        F::ComposePosted | F::UrlPosted | F::EditDone | F::DeleteDone | F::BlockDone => {
            let message = match frame { F::EditDone => "댓글을 수정했어요", F::DeleteDone => "댓글을 삭제했어요", F::BlockDone => "도심출근러 님을 차단했어요", _ => "의견을 남겼어요" };
            view! { <crate::components::toast::Toast open=RwSignal::new(true) message=message.to_owned()/> }.into_any()
        },
        F::ComposeM01Draft => view! { <div class="feedback-banner">"생각 정리로 초안을 만들었어요. 자유롭게 고쳐 주세요"</div> }.into_any(),
        F::ComposeLeave => view! { <crate::components::comments::ActionConfirm title="댓글 작성을 그만둘까요?".into() message="쓰던 내용은 저장되지 않아요.".into() confirm_label="그만두기".into() cancel_label="계속 쓰기".into() tone="danger" on_confirm=Callback::new(|()| {}) on_cancel=Callback::new(|()| {})/> }.into_any(),
        F::M07Phrases => view! { <section class="comments-sheet fixture-sheet"><h2>"추천 문구"</h2><p>"누르면 입력창에 들어가요. 자유롭게 고쳐 쓸 수 있어요."</p><p>"생각 말하기　저는 이 부분이 중요하다고 생각해요."</p><p>"이유 설명하기　그렇게 생각한 이유는…"</p><p>"다른 의견 묻기　이 부분을 조금 더 설명해주실 수 있나요?"</p><p>"공통점 찾기　말씀하신 내용 중 이 부분에는 공감해요."</p><p>"다른 입장 표현하기　저는 이 점에서는 다르게 생각해요."</p><p>"판단 유보하기　아직 판단하기 어려워서 더 알아보고 싶어요."</p><div class="prism-sheet-safe-area" aria-hidden="true"></div></section> }.into_any(),
        F::ReplyEmpty | F::ReplyPhraseApplied => view! { <div class="reply-composer-wrapper"><span class="reply-mention">"@도심출근러 "</span><div class="suggest-bar">"주변 도로 혼잡 우려, 어떻게 생각하세요?"</div></div> }.into_any(),
        F::MenuOthers => view! { <div class="comment-menu"><button>"답글 달기"</button><button>"신고하기"</button><button>"이 사용자 차단"</button></div> }.into_any(),
        F::MenuMine => view! { <div class="comment-menu"><button>"수정하기"</button><button class="danger-text">"삭제하기"</button></div> }.into_any(),
        F::EditActive => view! { <div class="edit-inline-wrapper"><textarea>"주말에만 시행하면 괜찮을 것 같아요. 왜냐하면 버스 배차가 함께 늘어나기 때문이에요."</textarea><button aria-label="수정한 댓글 게시">"✓"</button></div> }.into_any(),
        F::DeleteConfirm => view! { <crate::components::comments::ActionConfirm title="댓글을 삭제할까요?".into() message="삭제한 댓글은 되돌릴 수 없어요. 달린 답글이 있으면 '삭제된 댓글이에요'로 남아요.".into() confirm_label="삭제".into() cancel_label="취소".into() tone="danger" on_confirm=Callback::new(|()| {}) on_cancel=Callback::new(|()| {})/> }.into_any(),
        F::ReportReasons => report_fixture(),
        F::ReportDone => view! { <div class="comments-reported-hidden"><p>"신고한 댓글이라 내 화면에서 숨겼어요."</p><button>"그래도 보기"</button></div> }.into_any(),
        F::BlockConfirm => view! { <div class="confirm-overlay"><section class="confirm-dialog fixture-dialog"><h2>"도심출근러 님을 차단할까요?"</h2><p>"이 사용자의 댓글과 답글이 더 이상 보이지 않아요. 설정의 차단 목록에서 언제든 해제할 수 있어요."</p><button>"차단하기"</button><button>"취소"</button></section></div> }.into_any(),
        _ => return None,
    };
  Some(view)
}

fn report_fixture() -> AnyView {
  let selected = RwSignal::new(None::<crate::types::ReportReason>);
  let note = RwSignal::new(String::new());
  let block = RwSignal::new(false);
  let reasons = [
    (crate::types::ReportReason::Insult, "욕설·비하"),
    (crate::types::ReportReason::HateSpeech, "혐오 표현"),
    (crate::types::ReportReason::Harassment, "인신공격·괴롭힘"),
    (crate::types::ReportReason::Misinformation, "허위 정보"),
    (crate::types::ReportReason::Spam, "스팸·광고"),
    (
      crate::types::ReportReason::PersonalInformation,
      "개인정보 노출",
    ),
    (crate::types::ReportReason::Other, "기타"),
  ];
  view! { <section class="comments-sheet fixture-sheet"><h2>"⚑ 신고하기"</h2>
      <p>"도심출근러 님의 댓글을 신고하는 이유를 골라 주세요."</p>
      {reasons.into_iter().map(|(reason, label)| view! {
          <button type="button" aria-pressed=move || selected.get() == Some(reason)
              on:click=move |_| selected.set(Some(reason))>{label}</button>
      }).collect_view()}
      <textarea maxlength="500" placeholder="추가로 알려줄 내용 (선택)" prop:value=move || note.get()
          on:input=move |ev| note.set(event_target_value(&ev))/>
      <label><input type="checkbox" prop:checked=move || block.get()
          on:change=move |ev| block.set(event_target_checked(&ev))/>"이 사용자도 차단하기"</label>
      <button disabled=move || selected.get().is_none()>"신고하기"</button>
      <div class="prism-sheet-safe-area" aria-hidden="true"></div>
  </section> }
  .into_any()
}
