//! Opinion Map detail, reading-guide, and correction sheets.
use {
  crate::types::{Article, Comment, CommentSort, OpinionMapGroup},
  leptos::{html, prelude::IsDisposed, prelude::*, task::spawn_local},
  wasm_bindgen::{JsCast, JsValue},
};

/// `element.focus({ preventScroll: true })`: moving the keyboard into the freshly
/// rendered list must not scroll the sheet past the group header (booth keeps it in view).
fn focus_without_scroll(element: &web_sys::HtmlElement) {
  let options = js_sys::Object::new();
  let _ = js_sys::Reflect::set(&options, &JsValue::from_str("preventScroll"), &JsValue::TRUE);
  if let Some(focus) = js_sys::Reflect::get(element.as_ref(), &JsValue::from_str("focus"))
    .ok()
    .and_then(|value| value.dyn_into::<js_sys::Function>().ok())
  {
    let _ = focus.call1(element.as_ref(), &options);
  }
}

/// One read-only comment row inside the group sheet (booth `comment_card(c, false)`):
/// avatar, nickname, "내 댓글", relative time, then the same body presentation the
/// comments tab uses, including its tone banner and reveal toggle. No reactions, replies
/// or menus.
fn group_comment_row(comment: Comment) -> impl IntoView {
  let Comment {
    author,
    body,
    toned_body,
    toned,
    tone_flagged,
    mine,
    created_at,
    edited_at,
    ..
  } = comment;
  let meta = format!(
    "{}{}",
    crate::components::comments::format_time(created_at),
    if edited_at.is_some() { " · 수정됨" } else { "" }
  );
  let revealed = RwSignal::new(false);
  view! {
      <article class="map-group-comment">
          <header class="map-group-comment-head">
              <span class="comment-avatar" aria-hidden="true"></span>
              <strong>{author}</strong>
              {mine.then(|| view! { <span class="comment-mine">"내 댓글"</span> })}
              <time class="comment-time">{meta}</time>
          </header>
          {toned.then(|| view! {
              <div class="comment-toned-banner"><span>"다른 시각을 고려해 톤다운된 댓글이에요"</span></div>
          })}
          // Mirrors `CommentCard` (components/comments.rs:176-198) with the tone filter on:
          // the notice first, then the toned body once the reader opts in.
          <p class="map-group-comment-body">{move || if tone_flagged && !revealed.get() {
              "공격적인 표현이 포함되어 숨겨졌어요.".to_owned()
          } else if tone_flagged {
              toned_body.clone().unwrap_or_default()
          } else {
              body.clone()
          }}</p>
          {tone_flagged.then(|| view! {
              <div class="comment-tone-controls">
                  {move || if revealed.get() {
                      view! { <><span>"AI가 표현을 다듬어 보여주고 있어요"</span>
                          <button type="button" on:click=move |_| revealed.set(false)>"다시 숨기기"</button></> }.into_any()
                  } else {
                      view! { <button type="button" on:click=move |_| revealed.set(true)>"허용 범위 내 보기"</button> }.into_any()
                  }}
              </div>
          })}
      </article>
  }
}

#[component]
pub fn GroupDetailSheet(
  group: OpinionMapGroup,
  article: RwSignal<Option<Article>>,
  token: RwSignal<Option<String>>,
  common: RwSignal<bool>,
  on_common_toggle: Callback<()>,
  on_correct: Callback<()>,
  on_close: Callback<()>,
) -> impl IntoView {
  let expanded = RwSignal::new(false);
  let comments = RwSignal::new(None::<Result<Vec<Comment>, ()>>);
  let loading = RwSignal::new(false);
  let list_ref = NodeRef::<html::Div>::new();
  let empty_ref = NodeRef::<html::P>::new();
  let group_name = group.name.clone();
  let group_count = group.count;
  // Booth parity: the button loads this group's comments into the same sheet instead of
  // navigating. The query matches what the comments tab showed for the group before
  // (diverse sort, AI tone filter on, cluster == group name).
  let load = Callback::new(move |()| {
    if loading.get_untracked() {
      return;
    }
    let Some(article_id) = article.get_untracked().map(|item| item.id) else {
      comments.set(Some(Err(())));
      return;
    };
    let token = token.get_untracked();
    let name = group_name.clone();
    loading.set(true);
    spawn_local(async move {
      let result = crate::api::fetch_comments(article_id, token.as_deref(), &CommentSort::Diverse, true).await;
      // ×, the dim, the 6-4 switch or a tab behind it can unmount this sheet while the
      // request is in flight; touching a disposed signal panics (home.rs pins the trap).
      if loading.is_disposed() {
        return;
      }
      loading.set(false);
      match result {
        Ok(items) => {
          comments.set(Some(Ok(
            items
              .items
              .into_iter()
              .filter(|item| !item.deleted && item.cluster.as_deref() == Some(name.as_str()))
              .collect(),
          )));
          expanded.set(true);
          // The list (or the empty notice) takes the keyboard the button had. The sheet can
          // still close in the tick before this runs, so guard the refs again.
          crate::components::toast::after(0, move || {
            if comments.is_disposed() {
              return;
            }
            let target = list_ref
              .get_untracked()
              .map(|list| list.unchecked_into::<web_sys::HtmlElement>())
              .or_else(|| empty_ref.get_untracked().map(|empty| empty.unchecked_into::<web_sys::HtmlElement>()));
            if let Some(target) = target {
              focus_without_scroll(&target);
            }
          });
        },
        Err(_) => comments.set(Some(Err(()))),
      }
    });
  });
  view! {
      // Booth parity: the whole screen dims under the group sheet, and a tap on the
      // dim closes the sheet exactly like ×.
      <div class="map-detail-dim" role="presentation" on:click=move |_| on_close.run(())></div>
      <section class=move || if expanded.get() { "map-detail-sheet is-expanded" } else { "map-detail-sheet" } role="dialog" aria-label="의견 묶음"
          on:touchstart=move |_| expanded.set(true)>
          <button class="map-sheet-handle" type="button" aria-label="시트 전체 화면" on:click=move |_| expanded.update(|value| *value = !*value)>{move || if expanded.get() { "⌄" } else { "⌃" }}</button>
          <button class="map-sheet-close" type="button" aria-label="닫기" on:click=move |_| on_close.run(())>"×"</button>
          // Spec 6-3: the sheet names the cluster; the × above closes it.
          <h2 class="map-sheet-name">{group.name.clone()}</h2>
          <p class="map-sheet-count">{format!("댓글 {}개 · 이 이슈 댓글의 {}%", group.count, group.percent)}</p>
          // 6-4 compare switch, moved here from the map top row (Figma 8010:977 shows it in
          // the group sheet). Turning it on closes this sheet so two bubbles can be picked.
          <div class="map-common-toggle-row map-sheet-common"><span>"공통 교차점 보기"</span>
              <button type="button" role="switch" aria-checked=move || common.get().to_string() class="map-switch"
                  on:click=move |_| on_common_toggle.run(())>{move || if common.get() { "켜짐" } else { "꺼짐" }}</button>
          </div>
          {group.mine.then(|| view! { <div class="map-own-comment"><strong>"내 댓글도 이 묶음에 들어 있어요"</strong>
              {group.my_comment.clone().map(|comment| view! { <p>{comment.body}</p> })}
              <button type="button" class="map-link-button" on:click=move |_| on_correct.run(())>"분류 수정 요청"</button>
          </div> })}
          <h3>"핵심 주장"</h3><p>{group.core_claim}</p>
          <h3>"주요 이유"</h3><ul>{group.reasons.into_iter().map(|reason| view! { <li>{reason}</li> }).collect_view()}</ul>
          // One stable button node: only the label reacts, so a focused button survives
          // loading, failure and the empty result instead of dropping the keyboard to <body>.
          // `aria-disabled` (not `disabled`) keeps that focus; `load` guards re-entry.
          <button type="button"
              class=move || if matches!(comments.get(), Some(Ok(_))) { "map-primary map-group-load is-hidden" } else { "map-primary map-group-load" }
              aria-disabled=move || loading.get().to_string() on:click=move |_| load.run(())>
              {move || if loading.get() {
                  "불러오는 중…".to_owned()
              } else if matches!(comments.get(), Some(Err(()))) {
                  "다시 불러오기".to_owned()
              } else {
                  format!("이 묶음의 댓글 {group_count}개 보기")
              }}
          </button>
          {move || match comments.get() {
              Some(Ok(list)) if list.is_empty() => view! {
                  <p class="map-group-empty" role="status" tabindex="-1" node_ref=empty_ref>"이 묶음의 댓글을 찾지 못했어요."</p>
              }.into_any(),
              Some(Ok(list)) => view! {
                  // Focusable region so the replaced button never drops the keyboard to <body>.
                  <div class="map-group-comments" role="region" aria-label="묶음 댓글" tabindex="-1" node_ref=list_ref>
                      {list.into_iter().map(group_comment_row).collect_view()}
                  </div>
              }.into_any(),
              _ => ().into_any(),
          }}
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
