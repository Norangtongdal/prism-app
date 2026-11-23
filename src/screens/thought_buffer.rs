//! Three-step private M01 thought capture; side effects are limited to typed
//! API calls.
use {
  crate::types::{Article, Screen, ThoughtAnswer, ThoughtPayload},
  leptos::{prelude::*, task::spawn_local},
};

#[derive(Clone, Debug)]
enum BufferState {
  Loading,
  Missing,
  Failed(String),
  Ready {
    issue_id: i64,
    keywords: Vec<String>,
    concerns: Vec<String>,
  },
}

fn sample_answer(value: &str) -> ThoughtAnswer {
  ThoughtAnswer {
    kind:  "choice".into(),
    value: value.into(),
  }
}

#[component]
pub fn ThoughtBuffer(
  open: RwSignal<bool>,
  token: RwSignal<Option<String>>,
  selected: RwSignal<Option<Article>>,
  screen: RwSignal<Screen>,
  comment_draft: RwSignal<Option<String>>,
  saved_notice: RwSignal<bool>,
  /// Raised when the AI draft fails; the shell shows the error toast (spec 4-10 · QA D-12).
  draft_failed: RwSignal<bool>,
) -> impl IntoView {
  let state = RwSignal::new(BufferState::Loading);
  let step = RwSignal::new(1_u8);
  let q1 = RwSignal::new(None::<ThoughtAnswer>);
  let q1_custom_mode = RwSignal::new(false);
  let q1_custom = RwSignal::new(String::new());
  let q2 = RwSignal::new(String::new());
  let q3 = RwSignal::new(None::<ThoughtAnswer>);
  let q3_custom_mode = RwSignal::new(false);
  let q3_custom = RwSignal::new(String::new());
  let pending = RwSignal::new(false);
  let error = RwSignal::new(String::new());
  let retry = RwSignal::new(0_u32);
  let generation = RwSignal::new(0_u64);

  #[cfg(debug_assertions)]
  let fixture = crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::thought_buffer_fixture);
  #[cfg(debug_assertions)]
  let has_fixture = fixture.is_some();
  #[cfg(not(debug_assertions))]
  let has_fixture = false;

  #[cfg(debug_assertions)]
  if let Some(fixture) = fixture {
    state.set(BufferState::Ready {
      issue_id: 1,
      keywords: vec!["이동 편의".into(), "대기질 개선".into(), "지역 상권".into()],
      concerns: vec!["상권 위축".into(), "주변 도로 혼잡".into()],
    });
    match fixture {
      crate::debug::ThoughtBufferFixture::Step1 | crate::debug::ThoughtBufferFixture::FromComment => {
        if fixture == crate::debug::ThoughtBufferFixture::Step1 {
          q1.set(Some(sample_answer("이동 편의")));
        }
      },
      crate::debug::ThoughtBufferFixture::Step2 => {
        step.set(2);
        q1.set(Some(sample_answer("이동 편의")));
        q2.set("대체 이동 수단을 먼저 살펴봐야 해요.".into());
      },
      crate::debug::ThoughtBufferFixture::Step3 | crate::debug::ThoughtBufferFixture::Saved => {
        step.set(3);
        q1.set(Some(sample_answer("이동 편의")));
        q2.set("대체 이동 수단을 먼저 살펴봐야 해요.".into());
        // Figma 8010:436 shows 아직 모르겠어요 selected for the 3/3 question.
        q3.set(Some(sample_answer("아직 모르겠어요")));
        if fixture == crate::debug::ThoughtBufferFixture::Saved {
          open.set(false);
          saved_notice.set(true);
        }
      },
    }
  }
  if !has_fixture {
    Effect::new(move |_| {
      if !open.get() {
        return;
      }
      let _ = retry.get();
      generation.update(|value| *value = value.wrapping_add(1));
      let run = generation.get_untracked();
      step.set(1);
      q1.set(None);
      q1_custom_mode.set(false);
      q1_custom.set(String::new());
      q2.set(String::new());
      q3.set(None);
      q3_custom_mode.set(false);
      q3_custom.set(String::new());
      pending.set(false);
      error.set(String::new());
      state.set(BufferState::Loading);
      let article_id = selected.get().map(|article| article.id);
      let auth = token.get();
      let Some(article_id) = article_id else {
        state.set(BufferState::Missing);
        return;
      };
      spawn_local(async move {
        match crate::api::fetch_issues(auth.as_deref(), 0).await {
          Ok(issues) => {
            let issue = issues.items.into_iter().find(|issue| {
              issue
                .articles
                .iter()
                .any(|article| article.id == article_id)
            });
            if generation.get_untracked() == run {
              state.set(
                issue
                  .map(|issue| {
                    let (keywords, concerns): (Vec<String>, Vec<String>) = issue
                      .briefing
                      .map(|data| {
                        (
                          data
                            .perspectives
                            .into_iter()
                            .map(|item| item.keyword)
                            .collect(),
                          data.concerns,
                        )
                      })
                      .unwrap_or_default();
                    BufferState::Ready {
                      issue_id: issue.id,
                      keywords,
                      concerns,
                    }
                  })
                  .unwrap_or(BufferState::Missing),
              );
            }
          },
          Err(message) if generation.get_untracked() == run => state.set(BufferState::Failed(message)),
          _ => {},
        }
      });
    });
  }

  // Spec 4-9: 건너뛰기 at 1/3 records nothing and goes straight to the comment input.
  let skip_to_comments = move || {
    q1.set(None);
    q1_custom_mode.set(false);
    open.set(false);
    screen.set(Screen::Comments);
  };
  // Spec 4-8 / 9-3: closing with an answer asks before discarding it; an empty
  // sheet closes at once.
  let leave_confirm = RwSignal::new(false);
  let request_close = Callback::new(move |()| {
    let answered = q1.get_untracked().is_some()
      || !q2.get_untracked().trim().is_empty()
      || q3.get_untracked().is_some();
    if answered {
      leave_confirm.set(true);
    } else {
      open.set(false);
    }
  });

  let save_private = move || {
    let BufferState::Ready { issue_id, .. } = state.get_untracked() else {
      return;
    };
    let Some(auth) = token.get_untracked() else {
      error.set("지금은 기록을 저장할 수 없어요. 잠시 뒤 다시 시도해 주세요.".into());
      return;
    };
    let payload = ThoughtPayload {
      issue_id,
      q1: q1.get_untracked(),
      q2_text: q2.get_untracked(),
      q3: q3
        .get_untracked()
        .unwrap_or_else(|| sample_answer("아직 모르겠어요")),
    };
    pending.set(true);
    error.set(String::new());
    spawn_local(async move {
      match crate::api::create_thought(&payload, &auth).await {
        Ok(_) => {
          pending.set(false);
          open.set(false);
          saved_notice.set(true);
        },
        Err(message) => {
          pending.set(false);
          error.set(message);
        },
      }
    });
  };
  // Builds the private buffer text and asks the API for a public comment
  // draft (MVP D9). The draft is applied only when the API returns one: a
  // failure or an empty result opens the composer with no draft at all, and no
  // local fallback text is ever substituted.
  let write_comment_draft = move || {
    let BufferState::Ready { issue_id, .. } = state.get_untracked() else {
      return;
    };
    let Some(auth) = token.get_untracked() else {
      error.set("지금은 초안을 만들 수 없어요. 잠시 뒤 다시 시도해 주세요.".into());
      return;
    };
    let mut parts = Vec::new();
    if let Some(answer) = q1.get_untracked() {
      parts.push(format!("가장 중요하게 보는 점: {}", answer.value));
    }
    if !q2.get_untracked().trim().is_empty() {
      parts.push(format!("이유: {}", q2.get_untracked().trim()));
    }
    if let Some(answer) = q3.get_untracked() {
      parts.push(format!("다른 입장에서 우려하는 점: {}", answer.value));
    }
    let buffer = parts.join("\n");
    pending.set(true);
    error.set(String::new());
    spawn_local(async move {
      let draft = crate::api::comment_draft(issue_id, &buffer, &auth)
        .await
        .ok()
        .flatten();
      pending.set(false);
      if draft.is_none() {
        draft_failed.set(true);
      }
      comment_draft.set(draft);
      open.set(false);
      screen.set(Screen::Comments);
    });
  };

  view! {
      {move || if open.get() {
          view! { <div class="thought-buffer-overlay" role="presentation" on:click=move |_| request_close.run(())>
              <section class="thought-buffer-sheet" role="dialog" aria-modal="true" aria-label="내 생각 정리" on:click=|event| event.stop_propagation()>
                  <div class="thought-buffer-handle" aria-hidden="true"></div>
                  <header class="thought-buffer-header">
                      <h2><img class="thought-buffer-mark" src="public/brand/icons/lightbulb.svg" alt=""/>"내 생각 정리"</h2>
                      <button type="button" aria-label="닫기" on:click=move |_| request_close.run(())>"×"</button>
                  </header>
                  {move || match state.get() {
                      BufferState::Loading => view! { <p role="status">"이슈를 불러오는 중…"</p> }.into_any(),
                      BufferState::Missing => view! { <div role="alert"><p>"연결된 이슈를 찾을 수 없어요."</p><button type="button" on:click=move |_| open.set(false)>"닫기"</button></div> }.into_any(),
                      BufferState::Failed(message) => view! { <div role="alert"><p>{message}</p><button type="button" on:click=move |_| retry.update(|value| *value = value.wrapping_add(1))>"다시 시도"</button><button type="button" on:click=move |_| open.set(false)>"닫기"</button></div> }.into_any(),
                      BufferState::Ready { keywords, concerns, .. } => {
                          let q1_values = keywords.clone();
                          let q3_values = concerns.clone();
                          view! { <>
                              <div class="thought-buffer-pager">
                                  <div>
                                      <span class:active=move || { step.get() >= 1 }></span>
                                      <span class:active=move || { step.get() >= 2 }></span>
                                      <span class:active=move || { step.get() >= 3 }></span>
                                  </div>
                                  <span class="thought-buffer-count">{format!("{}/3", step.get())}</span>
                              </div>
                              {move || match step.get() {
                                  1 => view! { <section class="thought-buffer-step"><h3>"이 이슈에서 가장 중요하게 보는 점은 무엇인가요?"</h3>
                                      <p>"정답은 없어요. 지금 떠오르는 것을 골라 주세요."</p>
                                      <div class="thought-buffer-chips">{q1_values.clone().into_iter().map(|value| {
                                          let answer=value.clone(); let selected=value.clone(); let label=value.clone(); let check=value.clone(); view! { <button type="button" class=move || if q1.get().as_ref().is_some_and(|picked| picked.value==answer) { "thought-chip is-selected" } else { "thought-chip" }
                                              on:click=move |_| { q1.set(Some(sample_answer(&selected))); q1_custom_mode.set(false); }>
                                              {move || q1.get().as_ref().is_some_and(|picked| picked.value==check).then(|| view! { <img class="thought-chip-check" src="public/brand/icons/check.svg" alt=""/> })}
                                              {label}</button> }
                                      }).collect_view()}
                                          <button type="button" class=move || if q1.get().as_ref().is_some_and(|picked| picked.value=="아직 모르겠어요") { "thought-chip is-selected" } else { "thought-chip" }
                                              on:click=move |_| { q1.set(Some(sample_answer("아직 모르겠어요"))); q1_custom_mode.set(false); } >"아직 모르겠어요"</button>
                                          <button type="button" class=move || if q1_custom_mode.get() { "thought-chip is-selected is-custom" } else { "thought-chip is-custom" }
                                              on:click=move |_| { q1_custom_mode.set(true); q1.set(None); } >
                                              <img class="thought-chip-plus" src="public/brand/icons/plus.svg" alt=""/>"직접 입력"</button>
                                      </div>
                                      {move || if q1_custom_mode.get() { view! { <input type="text" maxlength="80" placeholder="중요하게 보는 점을 적어 주세요"
                                          prop:value=move || q1_custom.get() on:input=move |event| { let value=event_target_value(&event); q1.set(Some(ThoughtAnswer { kind:"custom".into(), value:value.clone() })); q1_custom.set(value); }/> }.into_any() } else { view! { <span></span> }.into_any() }}
                                      <p class="thought-buffer-private"><img src="public/brand/icons/lock-keyhole.svg" alt=""/>"답변은 나만 볼 수 있어요"</p>
                                      <footer><button type="button" class="text-button" on:click=move |_| skip_to_comments() >"건너뛰기"</button>
                                          <button type="button" class="prism-button prism-button--primary" disabled=move || q1.get().is_none_or(|answer| answer.value.trim().is_empty()) on:click=move |_| step.set(2)>"다음"</button></footer>
                                  </section> }.into_any(),
                                  2 => view! { <section class="thought-buffer-step"><h3>"그렇게 생각하는 이유는 무엇인가요?"</h3><p>"짧게 적어도 괜찮아요."</p>
                                      <textarea maxlength="500" prop:value=move || q2.get() on:input=move |event| q2.set(event_target_value(&event))></textarea>
                                      <small>{move || format!("{} / 500", q2.get().chars().count())}</small>
                                      <p class="thought-buffer-private"><img src="public/brand/icons/lock-keyhole.svg" alt=""/>"답변은 나만 볼 수 있어요"</p>
                                      <footer><button type="button" class="text-button" on:click=move |_| step.set(1)>"이전"</button><button type="button" class="prism-button prism-button--primary" on:click=move |_| step.set(3)>"다음"</button></footer>
                                  </section> }.into_any(),
                                  _ => view! { <section class="thought-buffer-step"><h3>"다른 입장에서는 어떤 점을 우려할까요?"</h3><p>"나와 다른 생각을 한 번 떠올려 봐요."</p>
                                      <div class="thought-buffer-chips">{q3_values.clone().into_iter().map(|value| {
                                          let answer=value.clone(); let selected=value.clone(); let label=value.clone(); let check=value.clone(); view! { <button type="button" class=move || if q3.get().as_ref().is_some_and(|picked| picked.value==answer) { "thought-chip is-selected" } else { "thought-chip" }
                                              on:click=move |_| { q3.set(Some(sample_answer(&selected))); q3_custom_mode.set(false); }>
                                              {move || q3.get().as_ref().is_some_and(|picked| picked.value==check).then(|| view! { <img class="thought-chip-check" src="public/brand/icons/check.svg" alt=""/> })}
                                              {label}</button> }
                                      }).collect_view()}
                                          <button type="button" class=move || if q3.get().as_ref().is_some_and(|picked| picked.value=="아직 모르겠어요") { "thought-chip is-selected" } else { "thought-chip" }
                                              on:click=move |_| { q3.set(Some(sample_answer("아직 모르겠어요"))); q3_custom_mode.set(false); } >"아직 모르겠어요"</button>
                                          <button type="button" class=move || if q3_custom_mode.get() { "thought-chip is-selected" } else { "thought-chip" }
                                              on:click=move |_| { q3_custom_mode.set(true); q3.set(None); } >"직접 입력"</button>
                                      </div>
                                      {move || if q3_custom_mode.get() { view! { <input type="text" maxlength="80" placeholder="다른 입장에서 우려하는 점을 적어 주세요"
                                          prop:value=move || q3_custom.get() on:input=move |event| { let value=event_target_value(&event); q3.set(Some(ThoughtAnswer { kind:"custom".into(), value:value.clone() })); q3_custom.set(value); }/> }.into_any() } else { view! { <span></span> }.into_any() }}
                                      <p class="thought-buffer-private"><img src="public/brand/icons/lock-keyhole.svg" alt=""/>"답변은 나만 볼 수 있어요"</p>
                                      <footer><button type="button" class="prism-button prism-button--primary" disabled=move || pending.get() || q3.get().is_none_or(|answer| answer.value.trim().is_empty()) on:click=move |_| write_comment_draft()>{move || if pending.get() { "초안 만드는 중…" } else { "이 생각으로 댓글 초안 쓰기" }}</button>
                                          // MVP tier 3 (4-11): 기록만 저장하고 생각 버퍼를 닫아 현재 탭에 머문다(기록 보기 화면 없음).
                                          <button type="button" class="prism-button prism-button--secondary" disabled=move || pending.get() || q3.get().is_none_or(|answer| answer.value.trim().is_empty()) on:click=move |_| save_private()>{move || if pending.get() { "처리 중" } else { "비공개로 기록하기" }}</button></footer>
                                  </section> }.into_any(),
                              }}
                              <p class="form-error" role="alert">{move || error.get()}</p>
                          </> }.into_any()
                      }
                  }}
              </section>
          </div> }.into_any()
      } else { view! { <span></span> }.into_any() }}
      // The sheet is z-index 60; the leave prompt needs its own layer above it (spec 4-8 · QA D-08).
      <div class="thought-leave-layer">
      <super::states::ConfirmDialog open=Signal::derive(move || leave_confirm.get()) id="thought-leave"
          title="작성 중인 내용이 있어요" message="이 화면을 나가면 작성 중인 내용이 사라져요."
          confirm_label="그만두기" cancel_label="계속 쓰기"
          on_confirm=Callback::new(move |()| { leave_confirm.set(false); open.set(false); })
          on_cancel=Callback::new(move |()| leave_confirm.set(false))/>
      </div>
      <crate::components::toast::Toast open=saved_notice message="생각 기록에 저장했어요".to_owned()/>
  }
}
