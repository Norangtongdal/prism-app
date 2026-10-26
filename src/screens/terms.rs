//! Research-only terms mock screen; consent is local presentation state and is
//! not persisted.

use {super::account_data::MOCK_TERMS, crate::types::Screen, leptos::prelude::*};

#[component]
pub fn Terms(screen: RwSignal<Screen>) -> impl IntoView {
    let checked = RwSignal::new([false; MOCK_TERMS.len()]);
    let all_checked = move || checked.get().iter().all(|selected| *selected);
    let required_ok = move || {
        MOCK_TERMS
            .iter()
            .zip(checked.get())
            .all(|((_, required), selected)| !required || selected)
    };
    view! { <section class="page terms" aria-labelledby="terms-title">
        <h1 id="terms-title">"서비스 이용을 위해 약관에 동의해 주세요"</h1>
        <p class="description">"필수 항목에 동의하면 Prism을 시작할 수 있어요."</p>
        <p class="state" role="note">"연구용 약관 MockUp입니다. 실제 이용약관·개인정보 처리방침이 아니며, 동의 여부는 저장되지 않습니다."</p>
        <label class="check all">
            <input type="checkbox" prop:checked=all_checked
                on:change=move |ev| checked.set([event_target_checked(&ev); MOCK_TERMS.len()])/>
            "약관 전체 동의"
        </label>
        <ul class="agreement-list">
            {MOCK_TERMS.into_iter().enumerate().map(|(index, (label, _))| view! {
                <li><label class="check">
                    <input type="checkbox" prop:checked=move || checked.get()[index]
                        on:change=move |ev| checked.update(|state| state[index] = event_target_checked(&ev))/>
                    {label}
                </label></li>
            }).collect_view()}
        </ul>
        <p class="description">"약관 전문은 연구용 MockUp 범위에서 제공되지 않습니다."</p>
        <button disabled=move || !required_ok() on:click=move |_| screen.set(Screen::Interests)>"동의하고 시작하기"</button>
        <button class="text-button" on:click=move |_| screen.set(Screen::Home)>"나중에 하고 둘러보기"</button>
    </section> }
}
