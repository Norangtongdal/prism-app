//! Section 05 (Figma 4091:13932): issue comments and composer states.
use {
    super::states::{ConfirmDialog, ErrorState, LoadingState},
    crate::types::Screen,
    leptos::prelude::*,
};

#[component]
pub fn Comments(screen: RwSignal<Screen>) -> impl IntoView {
    let fixture = move || {
        #[cfg(debug_assertions)]
        { crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::comments_fixture) }
        #[cfg(not(debug_assertions))]
        { None }
    };

    view! { <section class="page comments">
        <header class="comments-bar">
            <button class="back" on:click=move |_| screen.set(Screen::Home)>"← 목록"</button>
            <h1>"댓글"</h1>
        </header>
        <nav class="briefing-tabs" aria-label="브리핑 메뉴">
            <button class="tab" on:click=move |_| screen.set(Screen::Briefing)>"브리핑"</button>
            <button class="tab active" aria-current="page">"댓글"</button>
            <button class="tab">"의견 지도"</button>
        </nav>
        <div class="comments-issue-header">
            <p class="eyebrow">"사회 · 환경 · 사회 · 환경"</p>
            <h2>"주말 도심 차량 통행 제한 검토"</h2>
            <button class="sources-updates">"출처 4 · 최종 업데이트 2026-10-27T10:00:00Z"</button>
        </div>

        {move || match fixture() {
            Some(crate::debug::CommentsFixture::Empty) => view! {
                <div class="comments-empty">
                    <img src="public/brand/character-surprised.png" alt=""/>
                    <p>"아직 남겨진 의견이 없어요"</p>
                    <p>"첫 의견을 남겨 대화를 시작해 보세요"</p>
                </div>
            }.into_any(),
            Some(crate::debug::CommentsFixture::Loading) => view! { <LoadingState label="댓글을 불러오는 중…"/> }.into_any(),
            Some(crate::debug::CommentsFixture::Error) => view! {
                <ErrorState title="의견을 불러오지 못했어요" message="연결 상태를 확인하고 다시 시도해 주세요".to_string()
                    retry_label="다시 시도" on_retry=move |()| {} />
            }.into_any(),
            Some(crate::debug::CommentsFixture::Guest) => view! {
                <p class="state">"게스트 댓글 목록 (로그인 필요 시 '로그인이 필요해요' 다이얼로그)"</p>
                <div class="comment-list">
                    <article class="comment-card">
                        <p class="comment-author">"도심출근러" <span class="badge">"내 댓글"</span></p>
                        <p class="comment-body">"대기질 개선은 꼭 필요하다고 생각해요."</p>
                    </article>
                </div>
            }.into_any(),
            _ => view! {
                <div class="comment-list">
                    <article class="comment-card">
                        <p class="comment-author">"도심출근러" <span class="badge">"내 댓글"</span></p>
                        <p class="comment-meta">"2시간 전"</p>
                        <p class="comment-body">"대기질 개선은 꼭 필요하다고 생각해요. 다만 주변 도로로 차량이 몰리는 건 아닌지, 비슷한 제도를 먼저 운영한 도시 사례가 궁금해요."</p>
                        <div class="comment-actions">
                            <button class="reaction">"💡 2"</button>
                            <button>"답글 3"</button>
                        </div>
                        <div class="reply-list">
                            <p class="reply">@{"둘기"} " 1시간 전: @도심출근러 저도 다른 도시 사례가 궁금해요."</p>
                            <p class="reply">@{"산책하는시민"} " 40분 전: @둘기 시범 운영 기간에 버스 배차도 같이 늘린다면 찬성이에요."</p>
                            <button class="more-replies">"답글 1개 더 보기"</button>
                        </div>
                    </article>
                    <article class="comment-card">
                        <p class="comment-author">"골목가게"</p>
                        <p class="comment-meta">"3시간 전"</p>
                        <p class="comment-body hidden">"공격적인 표현이 포함되어 숨겨졌어요."</p>
                        <button class="reveal">"허용 범위 내 보기"</button>
                    </article>
                    <article class="comment-card">
                        <p class="comment-author">"버스타는사람"</p>
                        <p class="comment-meta">"5시간 전"</p>
                        <p class="comment-body">"버스 배차가 늘어난다면 찬성이에요."</p>
                        <div class="comment-actions"><button class="reaction">"💡 1"</button><button>"답글"</button></div>
                    </article>
                    <article class="comment-card deleted">
                        <p class="comment-body">"삭제된 댓글이에요"</p>
                    </article>
                </div>
                <div class="composer">
                    <input placeholder="내 생각과 의견을 남겨 보세요"/>
                    <button class="send">"전송"</button>
                </div>
            }.into_any(),
        }}
        <ConfirmDialog open=RwSignal::new(false) id="c" title="x" message="x" confirm_label="x" cancel_label="x" on_confirm=move |_| {} on_cancel=move |_| {} />
    </section> }
}