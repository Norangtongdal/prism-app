//! Opinion Map detail, reading-guide, and correction sheets.
use {crate::types::OpinionMapGroup, leptos::prelude::*};

#[component]
pub fn GroupDetailSheet(
  group: OpinionMapGroup,
  on_comments: Callback<()>,
  on_correct: Callback<()>,
  on_close: Callback<()>,
) -> impl IntoView {
  let expanded = RwSignal::new(false);
  view! {
      // Booth parity: the whole screen dims under the group sheet, and a tap on the
      // dim closes the sheet exactly like ×. The common-toggle row stays above this
      // dim by its own stacking (opinion-map.css `.map-common-toggle-row`).
      <div class="map-detail-dim" role="presentation" on:click=move |_| on_close.run(())></div>
      <section class=move || if expanded.get() { "map-detail-sheet is-expanded" } else { "map-detail-sheet" } role="dialog" aria-label="의견 묶음"
          on:touchstart=move |_| expanded.set(true)>
          <button class="map-sheet-handle" type="button" aria-label="시트 전체 화면" on:click=move |_| expanded.update(|value| *value = !*value)>{move || if expanded.get() { "⌄" } else { "⌃" }}</button>
          <button class="map-sheet-close" type="button" aria-label="닫기" on:click=move |_| on_close.run(())>"×"</button>
          // Spec 6-3: the sheet names the cluster; the × above closes it.
          <h2 class="map-sheet-name">{group.name.clone()}</h2>
          <p class="map-sheet-count">{format!("댓글 {}개 · 이 이슈 댓글의 {}%", group.count, group.percent)}</p>
          {group.mine.then(|| view! { <div class="map-own-comment"><strong>"내 댓글도 이 묶음에 들어 있어요"</strong>
              {group.my_comment.clone().map(|comment| view! { <p>{comment.body}</p> })}
              <button type="button" class="map-link-button" on:click=move |_| on_correct.run(())>"분류 수정 요청"</button>
          </div> })}
          <h3>"핵심 주장"</h3><p>{group.core_claim}</p>
          <h3>"주요 이유"</h3><ul>{group.reasons.into_iter().map(|reason| view! { <li>{reason}</li> }).collect_view()}</ul>
          <button type="button" class="map-primary" on:click=move |_| on_comments.run(())>{format!("이 묶음의 댓글 {}개 보기", group.count)}</button>
      </section>
  }
}

#[component]
pub fn CorrectionSheet(
  group: OpinionMapGroup,
  groups: Vec<OpinionMapGroup>,
  requested: RwSignal<String>,
  pending: RwSignal<bool>,
  on_submit: Callback<Option<String>>,
  on_close: Callback<()>,
) -> impl IntoView {
  view! {
      <div class="map-sheet-overlay" role="presentation" on:click=move |_| on_close.run(())>
          <super::sheets::SheetDialog section_class="map-correction-sheet" title="분류 수정 요청" open=Signal::derive(|| true) on_close=on_close>
              <button type="button" class="map-sheet-close" aria-label="닫기" on:click=move |_| on_close.run(())>"×"</button>
              <h2>"분류 수정 요청"</h2>
              <h3>"내 댓글"</h3><p>{group.my_comment.map(|comment| comment.body).unwrap_or_default()}</p>
              <h3>"지금 분류"</h3><p>{group.name}</p>
              <h3>"어느 묶음이 더 맞나요?"</h3>
              <div class="map-correction-options">
                  {groups.into_iter().filter(|item| item.id != group.id).map(|item| {
                      let name = item.name.clone();
                      let class_name = name.clone();
                      let pressed_name = name.clone();
                      view! { <button type="button" class=move || if requested.get() == class_name { "map-correction-option is-selected" } else { "map-correction-option" }
                          aria-pressed=move || (requested.get() == pressed_name).to_string()
                          on:click=move |_| requested.set(name.clone())>{item.name}</button> }
                  }).collect_view()}
                  <button type="button" class=move || if requested.get() == "__none" { "map-correction-option is-selected" } else { "map-correction-option" }
                      aria-pressed=move || (requested.get() == "__none").to_string()
                      on:click=move |_| requested.set("__none".into())>"맞는 묶음이 없어요"</button>
              </div>
              <p>"요청은 검토 후 반영돼요. 바로 바뀌지 않을 수 있어요."</p>
              <button type="button" class="map-primary" disabled=move || requested.get().is_empty() || pending.get()
                  on:click=move |_| { let value = requested.get_untracked(); on_submit.run((value != "__none").then_some(value)); }>"요청 보내기"</button>
          </super::sheets::SheetDialog>
      </div>
  }
}

#[component]
pub fn HowToReadSheet(on_close: Callback<()>, response: crate::types::OpinionMapResponse) -> impl IntoView {
  view! {
      <div class="map-sheet-overlay" role="presentation" on:click=move |_| on_close.run(())>
          <super::sheets::SheetDialog section_class="map-correction-sheet map-guide-sheet" title="지도 읽는 법" open=Signal::derive(|| true) on_close=on_close>
              <button type="button" class="map-sheet-close" aria-label="닫기" on:click=move |_| on_close.run(())>"×"</button>
              <h2>"지도 읽는 법"</h2>
              <h3>"버블 = 비슷한 이유로 묶인 댓글"</h3><p>"AI가 댓글의 주장과 이유를 읽고 비슷한 것끼리 묶었어요."</p>
              <p class="map-ai-disclaimer">"AI 분류이며 사실 판정이 아니에요."</p>
              <h3>"크기와 퍼센트 = 이 이슈 댓글 중 비중"</h3><p>"이 이슈에 달린 댓글만 센 거예요. 전체 여론을 뜻하지 않아요."</p>
              <h3>"공통 교차점 = 두 묶음 비교"</h3><p>"두 버블을 고르면 함께 중요하게 보는 점과 의견이 갈리는 지점을 보여줘요."</p>
              <h3>"분류가 틀릴 수도 있어요"</h3><p>"내 댓글이 맞지 않는 묶음에 있으면 분류 수정을 요청할 수 있어요."</p>
              <p class="map-guide-footer">{format!("참여 범위: 이 이슈의 공개 댓글 {}개 (숨김·차단 댓글 제외) · {} 업데이트", response.public_comment_count, crate::components::issue_header::issue_update_label(response.header.updated_at))}</p>
          </super::sheets::SheetDialog>
      </div>
  }
}
