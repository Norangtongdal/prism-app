//! Onboarding consent screen (MVP A / D5). The required agreements gate the
//! "동의하고 시작하기" action; acceptance is remembered once on the device and has
//! no server record. Each document row opens the matching static policy
//! document from Settings.
use {
  super::{account_data::MOCK_TERMS, interests::AuthTopBar},
  crate::{session, types::DocKind, types::Screen},
  leptos::prelude::*,
};

/// Static document opened by each consent row, when the row has one.
fn document_for(index: usize) -> Option<DocKind> {
  match index {
    0 => Some(DocKind::Terms),
    1 => Some(DocKind::Privacy),
    // 베타 테스터 댓글 수집·활용 is covered by the privacy policy.
    3 => Some(DocKind::Privacy),
    _ => None,
  }
}

/// The consent checkboxes live in the shell so a trip to a policy document and
/// back keeps them (spec 1-7 · QA A-15).
pub fn consent_state() -> RwSignal<[bool; MOCK_TERMS.len()]> {
  RwSignal::new(debug_checked())
}

#[component]
pub fn Terms(screen: RwSignal<Screen>, checked: RwSignal<[bool; MOCK_TERMS.len()]>) -> impl IntoView {
  let all_checked = move || checked.get().iter().all(|selected| *selected);
  let required_ok = move || required_agreements_checked(&checked.get());
  let accept = move |_| {
    if !required_ok() {
      return;
    }
    if !session::store_consent() {
      leptos::logging::warn!("consent marker could not be persisted");
    }
    screen.set(Screen::Home);
  };
  view! { <section class="auth-screen terms-screen" aria-labelledby="terms-title">
      <AuthTopBar on_back=move |_| screen.set(Screen::Nickname)/>
      <main class="terms-body">
      <h1 id="terms-title">"서비스 이용을 위해"<br/>"약관에 동의해 주세요"</h1>
      <p class="terms-description">"필수 항목에 동의하면 Prism을 시작할 수 있어요"</p>
      <label class=move || if all_checked() { "agreement-all is-checked" } else { "agreement-all" }>
          <input type="checkbox" prop:checked=all_checked
              on:change=move |ev| checked.set([event_target_checked(&ev); MOCK_TERMS.len()])/>
          <span class="agreement-check" aria-hidden="true"><img src="public/brand/icons/check.svg" alt=""/></span>
          <span>"약관 전체 동의"</span>
      </label>
      <ul class="agreement-list">
          {MOCK_TERMS.into_iter().enumerate().map(|(index, (label, _, _show_detail))| {
              let detail_label = if index == 3 { "베타 댓글 수집·활용 상세 보기".to_owned() } else { format!("{} 보기", document_for(index).map_or("내용", DocKind::title)) };
              view! {
              <li><label class="agreement-row">
                   <input type="checkbox" aria-describedby=(index == 3).then_some("beta-help") prop:checked=move || checked.get()[index]
                      on:change=move |ev| checked.update(|state| state[index] = event_target_checked(&ev))/>
                  <span class="agreement-check" aria-hidden="true"><img src="public/brand/icons/check.svg" alt=""/></span>
                  <span class="agreement-label">{label}</span>
              </label>
               {document_for(index).map(|kind| view! {
                   <button type="button" class="agreement-detail" aria-label=detail_label
                       on:click=move |_| screen.set(Screen::Document(kind))>
                      <img src="public/brand/icons/chevron-right.svg" alt=""/>
                  </button>
               })}
               { (index == 3).then(|| view! {
                   <p class="agreement-help" id="beta-help">"게시한 댓글은 공개되며, 서비스 개선과 의견 지도 분석에 쓰일 수 있어요. 비공개 생각 기록은 공개 댓글이 아니에요. 자세한 내용은 개인정보 처리방침 5항을 확인해 주세요."</p>
               })}
               </li>
              }.into_any()
          }).collect_view()}
      </ul>
      </main>
      <footer class="terms-actions">
          <button type="button" class="prism-button prism-button--primary" disabled=move || !required_ok()
              on:click=accept>"동의하고 시작하기"</button>
      </footer>
  </section> }
}

fn debug_checked() -> [bool; MOCK_TERMS.len()] {
  #[cfg(debug_assertions)]
  if matches!(
    crate::debug::frame_from_query(),
    Some(crate::debug::DebugFrame::TermsAll)
  ) {
    return [true; MOCK_TERMS.len()];
  }
  [false; MOCK_TERMS.len()]
}

fn required_agreements_checked(checked: &[bool]) -> bool {
  MOCK_TERMS
    .iter()
    .zip(checked.iter().copied())
    .all(|((_, required, _), value)| !required || value)
}

#[cfg(test)]
mod tests {
  use super::required_agreements_checked;

  #[test]
  fn every_listed_agreement_is_required_after_mvp_consent_change() {
    assert!(required_agreements_checked(&[true, true, true, true]));
    // Marketing consent was removed; the beta comment agreement is required.
    assert!(!required_agreements_checked(&[true, true, true, false]));
    assert!(!required_agreements_checked(&[true, false, true, true]));
    assert!(!required_agreements_checked(&[false, true, true, true]));
  }
}
