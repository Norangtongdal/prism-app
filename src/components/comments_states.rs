//! Shared visual states for live and debug Comments screens.
use leptos::prelude::*;

#[component]
pub fn CommentsEmptyState() -> impl IntoView {
  view! { <div class="comments-empty" role="status">
      <img class="empty-character" src="public/brand/character-thinking.png" alt=""/>
      <p>"아직 남겨진 의견이 없어요"</p>
      <span>"첫 의견을 남겨 대화를 시작해 보세요"</span>
  </div> }
}

#[component]
pub fn CommentsLoadingState() -> impl IntoView {
  view! { <div class="comments-loading" role="status" aria-busy="true">
      {(0..4).map(|_| view! { <article class="comment-skeleton"><div class="comment-skeleton-head"><i/><b/><em/></div><span/><span/><span/></article> }).collect_view()}
  </div> }
}

#[component]
pub fn CommentsErrorState(on_retry: Callback<()>) -> impl IntoView {
  view! { <div class="comments-error" role="alert">
      <img class="empty-character" src="public/brand/character-pout.png" alt=""/>
      <p>"의견을 불러오지 못했어요"</p>
      <p>"연결 상태를 확인하고 다시 시도해 주세요"</p>
      <button class="prism-button" on:click=move |_| on_retry.run(())>"다시 시도"</button>
  </div> }
}
