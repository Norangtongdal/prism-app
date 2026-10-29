//! Research-only terms mock screen; consent is local presentation state and is
//! not persisted.

use {
    super::{account_data::MOCK_TERMS, interests::AuthTopBar},
    crate::types::Screen,
    leptos::prelude::*,
};

#[component]
pub fn Terms(screen: RwSignal<Screen>) -> impl IntoView {
    let checked = RwSignal::new(debug_checked());
    let all_checked = move || checked.get().iter().all(|selected| *selected);
    let required_ok = move || required_agreements_checked(&checked.get());
    view! { <section class="auth-screen terms-screen" aria-labelledby="terms-title">
        <AuthTopBar on_back=move |_| screen.set(Screen::Login)/>
        <main class="terms-body">
        <h1 id="terms-title">"서비스 이용을 위해"<br/>"약관에 동의해 주세요"</h1>
        <p class="terms-description">"필수 항목에 동의하면 Prism을 시작할 수 있어요"</p>
        <p class="visually-hidden" role="note">"연구용 약관 MockUp입니다. 실제 이용약관·개인정보 처리방침이 아니며, 동의 여부는 저장되지 않습니다."</p>
        <label class=move || if all_checked() { "agreement-all is-checked" } else { "agreement-all" }>
            <input type="checkbox" prop:checked=all_checked
                on:change=move |ev| checked.set([event_target_checked(&ev); MOCK_TERMS.len()])/>
            <span class="agreement-check" aria-hidden="true"><img src="public/brand/icons/check.svg" alt=""/></span>
            <span>"약관 전체 동의"</span>
        </label>
        <ul class="agreement-list">
            {MOCK_TERMS.into_iter().enumerate().map(|(index, (label, _, show_detail))| view! {
                <li><label class="agreement-row">
                    <input type="checkbox" prop:checked=move || checked.get()[index]
                        on:change=move |ev| checked.update(|state| state[index] = event_target_checked(&ev))/>
                    <span class="agreement-check" aria-hidden="true"><img src="public/brand/icons/check.svg" alt=""/></span>
                    <span class="agreement-label">{label}</span>
                    {show_detail.then(|| view! { <img class="agreement-detail" src="public/brand/icons/chevron-right.svg" alt=""/> })}
                </label></li>
            }).collect_view()}
        </ul>
        </main>
        <footer class="terms-actions">
            <button type="button" class="prism-button prism-button--primary" disabled=move || !required_ok()
                on:click=move |_| screen.set(Screen::Interests)>"동의하고 시작하기"</button>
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
    fn optional_marketing_agreement_is_not_required() {
        assert!(required_agreements_checked(&[true, true, true, false]));
        assert!(!required_agreements_checked(&[true, false, true, false]));
    }
}
