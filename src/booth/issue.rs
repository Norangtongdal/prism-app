//! The booth's issue steps: 브리핑 (with the thought sheet on top), 댓글 and 의견 지도.
use {
  super::{
    Ctx, ReloadIssue, Sheet, Step,
    content,
    flow::{self, Bubble},
    poll,
    ui::{Coach, IssueHeader, StepBar, Tabs, TextArea, ago, chip, icon, now_secs, sheet_frame},
  },
  crate::{api, screens::summaries::safe_source, types::{Comment, CommentSort}},
  leptos::{html, prelude::*, task::spawn_local},
};

// ── ③ 브리핑 ─────────────────────────────────────────────────────

#[component]
pub fn Briefing() -> impl IntoView {
  let ctx = Ctx::get();
  let reload = expect_context::<ReloadIssue>().0;
  let saved = move || ctx.st.with(|s| s.th.saved.is_some());
  let body = move || match ctx.issue.get() {
    None => view! { <div class="bt-empty"><span class="bt-spinner"></span><p class="bt-t14">"브리핑을 불러오는 중이에요"</p></div> }.into_any(),
    Some(Err(message)) => view! {
        <div class="bt-empty"><p class="bt-t14">{message}</p>
            <button type="button" class="bt-link-btn" on:click=move |_| reload.run(())>"다시 시도"</button></div>
    }.into_any(),
    Some(Ok(issue)) => {
      let briefing = issue.briefing.clone();
      let question = briefing.as_ref().and_then(|b| b.question.clone()).filter(|q| !q.trim().is_empty());
      let facts = briefing.as_ref().and_then(|b| b.facts.clone()).unwrap_or_default();
      let impacts = briefing.as_ref().and_then(|b| b.impacts.clone()).unwrap_or_default();
      let related = briefing.as_ref().map(|b| b.related.clone()).unwrap_or_default();
      let titles = briefing.as_ref().map(|b| b.fact_titles.clone()).unwrap_or_default();
      let reasons = briefing.as_ref().map(|b| b.related_reasons.clone()).unwrap_or_default();
      let chip_count = impacts.len();
      let selected = Memo::new(move |_| ctx.st.with(|s| s.br_chip).min(chip_count.saturating_sub(1)));
      let detail_impacts = impacts.clone();
      // An issue whose briefing is not cached yet still shows its summary.
      let fallback = (question.is_none() && facts.is_empty() && impacts.is_empty())
        .then(|| issue.summary.clone().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "아직 브리핑을 준비하고 있어요.".to_owned()));
      view! {
          <div class="bt-br-body">
              {fallback.map(|text| view! { <div class="bt-facts"><p class="bt-t16b">"30초 상황 정리"</p><p class="bt-t15">{text}</p></div> })}
              {question.map(|q| view! { <div class="bt-today-q"><p class="bt-t12m bt-c-brand">"오늘의 질문"</p><p class="bt-t16b bt-pre">{q}</p></div> })}
              {(!facts.is_empty()).then(|| view! {
                  <div class="bt-facts"><p class="bt-t16b">"30초 상황 정리"</p>
                      <ol class="bt-facts-list">
                          {facts.into_iter().enumerate().map(|(i, f)| view! {
                              <li>
                                  {titles.get(i).cloned().map(|t| view! { <p class="bt-t15m">{t}</p> })}
                                  <p class="bt-t15">{f}</p>
                              </li>
                          }).collect_view()}
                      </ol></div>
              })}
              {(!impacts.is_empty()).then(|| view! {
                  <div class="bt-divider"></div>
                  <div class="bt-section">
                      <p class="bt-t16b">"나와는 어떤 관련이 있을까요?"</p>
                      <div class="bt-impact-card">
                          <div class="bt-col-4"><p class="bt-t15m">"누구에게 어떤 영향이 있을까요?"</p><p class="bt-t12 bt-c-sec">"궁금한 사람을 골라 보세요."</p></div>
                          <div class="bt-chips" role="group" aria-label="궁금한 사람">
                              {impacts.iter().enumerate().map(|(i, impact)| {
                                  let label = impact.situation.clone();
                                  let log_label = label.clone();
                                  chip(label, Signal::derive(move || selected.get() == i), false, move || {
                                      ctx.st.update(|s| s.br_chip = i);
                                      ctx.log("briefing", "chip", &log_label);
                                  })
                              }).collect_view()}
                          </div>
                          {move || (ctx.step.get() == Step::Briefing).then(|| view! {
                              <Coach tip="br_chip" text="다른 사람도 눌러서 비교해 보세요" style="left:56px;top:62px".to_owned()/>
                          })}
                          {move || detail_impacts.get(selected.get()).cloned().map(|impact| view! {
                              <div class="bt-impact-boxes">
                                  <div class="bt-ibox change"><p class="bt-t12m bt-lb">"달라질 수 있는 점"</p><p class="bt-t14">{impact.change}</p></div>
                                  <div class="bt-ibox worry"><p class="bt-t12m bt-lb">"걱정될 수 있는 점"</p><p class="bt-t14">{impact.worry}</p></div>
                                  <div class="bt-ibox unknown"><p class="bt-t12m bt-lb">"아직 모르는 점"</p><p class="bt-t14">{impact.unknown}</p></div>
                              </div>
                          })}
                          <div class="bt-divider"></div>
                          <div class="bt-note"><span class="bt-brand">{icon("circle-check")}</span>
                              <div class="bt-col-4 bt-flex1"><p class="bt-t14m">{content::NOTE_TITLE}</p><p class="bt-t14 bt-c-sec">{content::NOTE_BODY}</p></div></div>
                      </div>
                  </div>
              })}
              {(!related.is_empty()).then(|| view! {
                  <div class="bt-divider"></div>
                  <div class="bt-section"><p class="bt-t16b">"관련 기사·영상"</p>
                      {related.into_iter().map(|a| {
                          let reason = reasons.iter().find(|r| r.id == a.id).map(|r| r.reason.clone());
                          related_card(a.title, a.provider, a.url, reason)
                      }).collect_view()}</div>
              })}
          </div>
      }.into_any()
    },
  };
  view! {
      <section class="bt-screen">
          <div class="bt-sticky-top"><StepBar n=1/></div>
          <IssueHeader/>
          <Tabs active=Step::Briefing/>
          <div class="bt-grow">{body}</div>
          <div class="bt-bottom-cta">
              <p class="bt-t12 bt-c-ter bt-center">"이 이슈, 나는 어떻게 생각하나요?"</p>
              <button type="button" class="bt-btn bt-btn-primary" disabled=move || !matches!(ctx.issue.get(), Some(Ok(_)))
                  on:click=move |_| if saved() { ctx.go(Step::Comment, false) } else { ctx.go(Step::Thought, true) }>
                  {move || if saved() { "다음: 댓글 남기기" } else { "다음: 내 생각 정리하기" }}
              </button>
          </div>
      </section>
  }
}

fn related_card(title: String, source: String, url: String, reason: Option<String>) -> impl IntoView {
  let ctx = Ctx::get();
  let log_title = title.clone();
  safe_source(&url).map(|href| view! {
      <a class="bt-related-card" href=href target="_blank" rel="noopener noreferrer" on:click=move |_| ctx.log("briefing", "related", &log_title)>
          <div class="bt-type-row"><p class="bt-t12m bt-c-brand">"기사"</p>{icon("external-link")}</div>
          <p class="bt-t14m">{title}</p>
          <p class="bt-t12 bt-c-sec">{source}</p>
          {reason.map(|r| view! { <p class="bt-t12 bt-c-sec">{r}</p> })}
      </a>
  })
}

pub fn sources_sheet() -> AnyView {
  let ctx = Ctx::get();
  let articles = ctx.issue.with_untracked(|i| i.as_ref().and_then(|r| r.as_ref().ok()).map(|i| i.articles.clone()).unwrap_or_default());
  let body = view! { <div class="bt-section">{articles.into_iter().map(|a| related_card(a.title, a.provider, a.url, None)).collect_view()}</div> }.into_any();
  sheet_frame("출처".into(), None, false, Callback::new(move |()| ctx.sheet.set(None)), body)
}

// ── ⑤ 댓글 ──────────────────────────────────────────────────────

fn comment_card(c: Comment, menu: bool) -> impl IntoView {
  let ctx = Ctx::get();
  let mine = c.mine;
  let meta = format!("{}{}", ago(c.created_at, now_secs()), if c.edited_at.is_some() { " · 수정됨" } else { "" });
  let target = c.clone();
  view! {
      <div class="bt-comment">
          <div class="bt-head">
              <div class="bt-avatar">{icon("user-round")}</div>
              <div class="bt-meta">
                  <p class="bt-t14m bt-c-strong">{c.author.clone()}</p>
                  {mine.then(|| view! { <span class="bt-mine-badge">"내 댓글"</span> })}
                  <p class="bt-t12 bt-c-ter">{meta}</p>
              </div>
              {(mine && menu).then(|| view! {
                  <button type="button" class="bt-more-btn" aria-label="댓글 더보기"
                      on:click=move |_| ctx.sheet.set(Some(Sheet::CommentMenu(target.clone())))>{icon("ellipsis")}</button>
              })}
          </div>
          <p class="bt-t15 bt-body">{c.body}</p>
      </div>
  }
}

#[component]
pub fn Comments() -> impl IntoView {
  let ctx = Ctx::get();
  ctx.refresh_comments();
  let typing = RwSignal::new(false);
  poll(ctx, 10_000, move || {
    if !typing.get_untracked() {
      ctx.refresh_comments();
    }
    Some(10_000)
  });
  let sending = RwSignal::new(false);
  let send_error = RwSignal::new(String::new());
  let text = RwSignal::new(ctx.st.with_untracked(|s| s.composer.text.clone()));
  let input_ref = NodeRef::<html::Textarea>::new();
  let grow = move || {
    if let Some(el) = input_ref.get_untracked() {
      let _ = el.style(("height", "20px"));
      let h = el.scroll_height().min(100);
      let _ = el.style(("height", format!("{h}px")));
    }
  };
  Effect::new(move |_| { if input_ref.get().is_some() { super::later(0, grow); } });
  let send = move || {
    let body = text.get_untracked().trim().to_owned();
    let (Some(anchor), Some(token)) = (ctx.anchor(), ctx.token()) else { return };
    if body.is_empty() || sending.get_untracked() {
      return;
    }
    if body.encode_utf16().count() > 500 {
      send_error.set("댓글은 500자까지 남길 수 있어요.".into());
      return;
    }
    let composer = ctx.st.with_untracked(|s| s.composer.clone());
    sending.set(true);
    send_error.set(String::new());
    spawn_local(async move {
      match api::post_comment(anchor, &body, None, false, false, &token).await {
        Ok(_) => {
          let edited = composer.from_draft && body != composer.draft_text.trim();
          ctx.log("comment", "post", if composer.from_draft { if edited { "draft_edited" } else { "draft" } } else { "own" });
          ctx.st.update(|s| s.composer = super::Composer::default());
          text.set(String::new());
          if let Some(el) = input_ref.get_untracked() { el.set_value(""); }
          grow();
          sending.set(false);
          ctx.map.set(None);
          ctx.refresh_comments();
          ctx.show_toast("댓글을 남겼어요", 2200);
          ctx.next_card.set(true);
          super::scroll_top();
        },
        Err(message) => {
          sending.set(false);
          send_error.set(if message.contains("횟수") { message } else { "보내지 못했어요. 입력한 내용은 그대로 있어요. 다시 보내 주세요.".to_owned() });
        },
      }
    });
  };
  let commented = move || ctx.comments.with(|c| c.as_ref().is_some_and(|list| list.iter().any(|c| c.mine)));
  let from_draft = Memo::new(move |_| ctx.st.with(|s| s.composer.from_draft && s.composer.banner));
  view! {
      <section class="bt-screen">
          <div class="bt-sticky-top"><StepBar n=3/><Tabs active=Step::Comment/></div>
          <IssueHeader/>
          <div class="bt-grow">
              <div class="bt-comments">
                  {move || match ctx.comments.get() {
                      None => view! { <div class="bt-empty bt-t14">"댓글을 불러오는 중이에요"</div> }.into_any(),
                      Some(list) if list.is_empty() => view! { <div class="bt-empty bt-t14">"아직 댓글이 없어요. 첫 댓글을 남겨 보세요"</div> }.into_any(),
                      Some(list) => list.into_iter().map(|c| comment_card(c, true)).collect_view().into_any(),
                  }}
              </div>
          </div>
          <div class="bt-composer-area">
              <div class="bt-composer-links">
                  <button type="button" class="bt-link-btn" on:click=move |_| ctx.go(Step::Map, false)>
                      {move || if commented() { "다음: 의견 지도 보러 가기" } else { "댓글 없이 의견 지도 보기" }}{icon("chevron-right")}
                  </button>
              </div>
              <Show when=move || !send_error.get().is_empty()>
                  <div class="bt-send-error"><p class="bt-t13 bt-c-danger">{move || send_error.get()}</p></div>
              </Show>
              <Show when=move || from_draft.get()>
                  <div class="bt-draft-banner">
                      <p class="bt-t12m bt-c-brand">"생각 정리로 초안을 만들었어요. 자유롭게 고쳐 주세요"</p>
                      <button type="button" aria-label="닫기" class="bt-brand" on:click=move |_| ctx.st.update(|s| s.composer.banner = false)>{icon("x")}</button>
                  </div>
              </Show>
              <div class="bt-composer">
                  <div class="bt-field-wrap" class:filled=move || !text.get().is_empty()>
                      <textarea node_ref=input_ref rows="1" maxlength="500" placeholder="내 생각을 댓글로 남겨 보세요" aria-label="댓글 입력"
                          prop:value=text.get_untracked()
                          on:focus=move |_| typing.set(true) on:blur=move |_| typing.set(false)
                          on:input=move |ev| {
                              let v = event_target_value(&ev);
                              ctx.st.update(|s| s.composer.text = v.clone());
                              text.set(v);
                              grow();
                          }></textarea>
                  </div>
                  <button type="button" class="bt-round-btn thought" aria-label="내 생각 정리"
                      on:click=move |_| {
                          ctx.st.update(|s| if s.th.stage >= 4 { s.th.saved = None; });
                          ctx.go(Step::Thought, true);
                      }>{icon("lightbulb")}</button>
                  <button type="button" class="bt-round-btn send" aria-label="보내기"
                      disabled=move || text.get().trim().is_empty() || sending.get()
                      on:click=move |_| send()>
                      {move || if sending.get() { view! { <span class="bt-spinner white"></span> }.into_any() } else { icon("send").into_any() }}
                  </button>
              </div>
              {move || (from_draft.get() && !text.get_untracked().is_empty()).then(|| view! {
                  <Coach tip="composer" text="초안을 고친 뒤 보내기를 눌러요" style="left:40px;bottom:54px".to_owned()/>
              })}
          </div>
      </section>
  }
}

#[component]
pub fn NextCard() -> impl IntoView {
  let ctx = Ctx::get();
  view! {
      <div class="bt-dim" on:click=move |_| ctx.next_card.set(false)></div>
      <div class="bt-next-card" role="dialog" aria-modal="true" aria-label="의견을 남겼어요">
          <div class="bt-col-8"><p class="bt-t18b">"의견을 남겼어요!"</p>
              <p class="bt-t14 bt-c-sec">"다른 사람들은 어떻게 생각할까요?"<br/>"내 의견이 의견 지도 어디쯤인지 확인해 보세요."</p></div>
          <button type="button" class="bt-btn bt-btn-primary" on:click=move |_| ctx.go(Step::Map, false)>"다음: 의견 지도 보러 가기"</button>
      </div>
  }
}

pub fn comment_menu(c: Comment) -> AnyView {
  let ctx = Ctx::get();
  let (edit, delete) = (c.clone(), c);
  let body = view! {
      <div class="bt-menu-list">
          <button type="button" class="bt-menu-item" on:click=move |_| ctx.sheet.set(Some(Sheet::CommentEdit(edit.clone())))>"수정하기"</button>
          <button type="button" class="bt-menu-item danger" on:click=move |_| ctx.sheet.set(Some(Sheet::CommentDelete(delete.clone())))>"삭제하기"</button>
      </div>
  }
  .into_any();
  sheet_frame("내 댓글".into(), None, false, Callback::new(move |()| ctx.sheet.set(None)), body)
}

pub fn comment_edit(c: Comment) -> AnyView {
  let ctx = Ctx::get();
  let text = RwSignal::new(c.body.clone());
  let saving = RwSignal::new(false);
  let error = RwSignal::new(String::new());
  let id = c.id;
  let save = move |_| {
    let body = text.get_untracked().trim().to_owned();
    if body.chars().count() < 2 {
      error.set("댓글을 입력해 주세요.".into());
      return;
    }
    if body.encode_utf16().count() > 500 {
      error.set("댓글은 500자까지 남길 수 있어요.".into());
      return;
    }
    let Some(token) = ctx.token() else { return };
    saving.set(true);
    spawn_local(async move {
      match api::edit_comment(id, &body, &token).await {
        Ok(_) => {
          ctx.log("comment", "edit", &id.to_string());
          ctx.sheet.set(None);
          ctx.map.set(None);
          ctx.refresh_comments();
          ctx.show_toast("댓글을 고쳤어요", 2000);
        },
        Err(_) => {
          saving.set(false);
          error.set("저장하지 못했어요. 고친 내용은 그대로 있어요. 다시 눌러 주세요.".into());
        },
      }
    });
  };
  let body = view! {
      <TextArea value=c.body placeholder="댓글을 입력해 주세요" max=500 brand=true rows=5
          on_input=Callback::new(move |v: String| { text.set(v); error.set(String::new()); })/>
      <p class="bt-t12 bt-c-ter">"고친 댓글은 의견 지도에도 다시 반영돼요."</p>
      <Show when=move || !error.get().is_empty()><p class="bt-t13 bt-c-danger">{move || error.get()}</p></Show>
      <button type="button" class="bt-btn bt-btn-primary" disabled=move || saving.get() on:click=save>
          {move || if saving.get() { view! { <span class="bt-spinner white"></span> }.into_any() } else { "저장하기".into_any() }}
      </button>
  }
  .into_any();
  sheet_frame("댓글 수정".into(), None, false, Callback::new(move |()| ctx.sheet.set(None)), body)
}

pub fn comment_delete(c: Comment) -> AnyView {
  let ctx = Ctx::get();
  let deleting = RwSignal::new(false);
  let error = RwSignal::new(String::new());
  let id = c.id;
  let delete = move |_| {
    let Some(token) = ctx.token() else { return };
    deleting.set(true);
    spawn_local(async move {
      match api::delete_comment(id, &token).await {
        Ok(()) => {
          ctx.log("comment", "delete", &id.to_string());
          ctx.comments.update(|list| if let Some(list) = list { list.retain(|c| c.id != id); });
          ctx.map.set(None);
          ctx.sheet.set(None);
          ctx.show_toast("댓글을 삭제했어요", 2000);
        },
        Err(_) => {
          deleting.set(false);
          error.set("삭제하지 못했어요. 다시 눌러 주세요.".into());
        },
      }
    });
  };
  let close = Callback::new(move |()| ctx.sheet.set(None));
  let body = view! {
      <p class="bt-t14 bt-c-sec">"삭제하면 댓글 목록과 의견 지도에서 빠져요. 되돌릴 수 없어요."</p>
      <div class="bt-quote bt-t14">{c.body}</div>
      <Show when=move || !error.get().is_empty()><p class="bt-t13 bt-c-danger">{move || error.get()}</p></Show>
      <div class="bt-sheet-actions">
          <button type="button" class="bt-btn bt-btn-secondary side" on:click=move |_| close.run(())>"취소"</button>
          <button type="button" class="bt-btn bt-btn-danger" disabled=move || deleting.get() on:click=delete>
              {move || if deleting.get() { view! { <span class="bt-spinner white"></span> }.into_any() } else { "삭제하기".into_any() }}
          </button>
      </div>
  }
  .into_any();
  sheet_frame("댓글을 삭제할까요?".into(), None, false, close, body)
}

// ── ⑥ 의견 지도 ──────────────────────────────────────────────────

const MAP_H: f64 = 380.0;

fn load_map(ctx: Ctx, done: impl FnOnce() + 'static) {
  let (Some(anchor), token) = (ctx.anchor(), ctx.token()) else { done(); return };
  spawn_local(async move {
    if let Ok(map) = api::fetch_opinion_map(anchor, token.as_deref(), 0).await {
      ctx.map.set(Some(map));
    }
    done();
  });
}

/// My comments exist but no group is mine yet: the map has not caught up.
fn my_pending(ctx: Ctx) -> bool {
  let commented = ctx.comments.with_untracked(|c| c.as_ref().is_some_and(|list| list.iter().any(|c| c.mine)));
  commented && !ctx.map.with_untracked(|m| m.as_ref().is_some_and(|m| m.groups.iter().any(|g| g.mine)))
}

#[component]
pub fn Map() -> impl IntoView {
  let ctx = Ctx::get();
  let width = RwSignal::new(353.0_f64);
  let canvas = NodeRef::<html::Div>::new();
  Effect::new(move |_| {
    if let Some(el) = canvas.get() {
      let w = f64::from(el.client_width());
      if w > 0.0 { width.set(w); }
    }
  });
  let first_tip = RwSignal::new(true);
  // Fast while the map is being built or my comment is not placed yet; an
  // issue under the 15-comment threshold only changes when comments arrive.
  let next_delay = move || {
    let state = ctx.map.with_untracked(|m| m.as_ref().map(|m| m.state.clone()));
    match state.as_deref() {
      Some("insufficient") => 15_000,
      Some("ready") if !my_pending(ctx) => 15_000,
      _ => 3000,
    }
  };
  load_map(ctx, move || {
    poll(ctx, next_delay(), move || {
      load_map(ctx, || {});
      Some(next_delay())
    });
  });
  let summary = move || {
    ctx.comments.track();
    let pending = my_pending(ctx);
    ctx.map.with(|m| match m {
      None => "의견 지도를 불러오는 중이에요".to_owned(),
      Some(m) if m.state == "insufficient" => "아직 의견이 모이는 중이에요".to_owned(),
      Some(m) if m.state != "ready" => if pending { "내 의견을 지도에 넣는 중이에요".to_owned() } else { "의견 지도를 만드는 중이에요".to_owned() },
      Some(m) => match m.groups.iter().find(|g| g.mine) {
        Some(g) => format!("내 의견은 ‘{}’ 묶음에 들어갔어요", g.name),
        None if pending => "내 의견을 지도에 넣는 중이에요".to_owned(),
        None => format!("이 이슈 댓글 {}개를 이유별로 묶었어요", m.public_comment_count),
      },
    })
  };
  let bubbles = move || {
    let w = width.get();
    ctx.map.with(|m| match m {
      None => view! { <div class="bt-map-loading"><span class="bt-spinner"></span><p class="bt-t14">"의견 지도를 불러오는 중이에요"</p></div> }.into_any(),
      Some(m) if m.state == "insufficient" => view! {
          <div class="bt-map-loading"><p class="bt-t14">"댓글이 15개 모이면 이유별로 묶어서 보여드릴게요"</p></div>
      }.into_any(),
      Some(m) if m.state != "ready" || m.groups.is_empty() => view! {
          <div class="bt-map-loading"><span class="bt-spinner"></span><p class="bt-t14">"댓글을 이유별로 묶고 있어요"</p></div>
      }.into_any(),
      Some(m) => {
        let shares: Vec<f64> = m.groups.iter().map(|g| f64::from(g.percent)).collect();
        let nodes = flow::layout_bubbles(&shares, w, MAP_H);
        let center = view! {
            <div class="bt-issue-bubble" style=format!("left:{}px;top:{}px", w / 2.0 - 42.0, MAP_H / 2.0 - 42.0)>
                <p class="bt-t12m bt-c-sec bt-pre">{content::MAP_CENTER_LABEL}</p>
            </div>
        };
        let groups = m.groups.iter().zip(nodes.iter().copied()).map(|(g, Bubble { d, x, y })| {
          let id = g.id.clone();
          let sel_id = g.id.clone();
          let dim_id = g.id.clone();
          let mine = g.mine;
          view! {
              <button type="button" class="bt-mbubble"
                  class:sel=move || ctx.map_sel.with(|s| s.as_deref() == Some(sel_id.as_str()))
                  class:dim=move || ctx.map_sel.with(|s| s.as_ref().is_some_and(|s| *s != dim_id))
                  style=format!("width:{d}px;height:{d}px;left:{}px;top:{}px", x - d / 2.0, y - d / 2.0)
                  aria-label=format!("{} {}%", g.name, g.percent)
                  on:click=move |_| open_group(id.clone())>
                  <p class="bt-n">{g.name.clone()}</p><p class="bt-pct">{format!("{}%", g.percent)}</p>
              </button>
              {mine.then(|| {
                  let rd = d + 10.0;
                  view! {
                      <div class="bt-my-ring" style=format!("width:{rd}px;height:{rd}px;left:{}px;top:{}px", x - rd / 2.0, y - rd / 2.0)></div>
                      <div class="bt-my-tag" style=format!("left:{x}px;top:{}px", y + d / 2.0)>"내 의견"</div>
                  }
              })}
          }
        }).collect_view();
        let tip = first_tip.get_untracked().then(|| {
          first_tip.set(false);
          let n = nodes[1.min(nodes.len() - 1)];
          let left = (n.x - 30.0).clamp(8.0, (w - 200.0).max(8.0));
          let top = (n.y + n.d / 2.0 + 2.0).min(MAP_H - 20.0);
          view! { <Coach tip="map_bubble" text="버블을 눌러 이유를 살펴보세요" style=format!("left:{left}px;top:{top}px") up=true/> }
        });
        view! { {center}{groups}{tip} }.into_any()
      },
    })
  };
  let foot = move || ctx.map.with(|m| m.as_ref().filter(|m| m.state == "ready").map(|m| format!("댓글 {}개 기준 · 전체 여론이 아니에요", m.public_comment_count)));
  view! {
      <section class="bt-screen">
          <div class="bt-sticky-top"><StepBar n=4/><Tabs active=Step::Map/></div>
          <IssueHeader/>
          <div class="bt-grow">
              <div class="bt-map-wrap">
                  <p class="bt-t14m bt-c-strong">{summary}</p>
                  <div class="bt-bubble-canvas" node_ref=canvas>{bubbles}</div>
                  <p class="bt-t12 bt-c-sec">"버블 크기는 댓글 비중이에요. 눌러서 왜 그렇게 생각하는지 살펴보세요."</p>
                  <p class="bt-t11 bt-c-ter">{foot}</p>
              </div>
          </div>
          <div class="bt-bottom-cta">
              <button type="button" class="bt-btn bt-btn-primary" on:click=move |_| ctx.go(Step::Survey, false)>"마지막 미션: 1분 설문하기"</button>
          </div>
      </section>
  }
}

fn open_group(id: String) {
  let ctx = Ctx::get();
  let name = ctx.map.with_untracked(|m| m.as_ref().and_then(|m| m.groups.iter().find(|g| g.id == id).map(|g| g.name.clone()))).unwrap_or_default();
  ctx.log("map", "group", &name);
  ctx.map_sel.set(Some(id.clone()));
  ctx.sheet.set(Some(Sheet::Group(id)));
}

/// Loads the group's comments from the issue's comment list (a ready map
/// carries only the ids), newest first.
fn load_group_comments(ctx: Ctx, ids: Vec<i64>, out: RwSignal<Option<Result<Vec<Comment>, ()>>>) {
  let (Some(anchor), token) = (ctx.anchor(), ctx.token()) else { out.set(Some(Err(()))); return };
  spawn_local(async move {
    match api::fetch_comments(anchor, token.as_deref(), &CommentSort::Newest, false).await {
      Ok(list) => out.set(Some(Ok(list.items.into_iter().filter(|c| !c.deleted && ids.contains(&c.id)).collect()))),
      Err(_) => out.set(Some(Err(()))),
    }
  });
}

pub fn group_sheet(id: String) -> AnyView {
  let ctx = Ctx::get();
  let Some(group) = ctx.map.with_untracked(|m| m.as_ref().and_then(|m| m.groups.iter().find(|g| g.id == id).cloned())) else {
    return ().into_any();
  };
  let comments = RwSignal::new(None::<Result<Vec<Comment>, ()>>);
  let loading = RwSignal::new(false);
  let ids = group.comment_ids.clone();
  let body = view! {
      <p class="bt-t12 bt-c-sec">{format!("댓글 {}개 · 이 이슈 댓글의 {}%", group.count, group.percent)}</p>
      <div class="bt-group-block"><p class="bt-t12m bt-c-brand">"핵심 주장"</p><p class="bt-t14">{group.core_claim.clone()}</p></div>
      {(!group.reasons.is_empty()).then(|| view! {
          <div class="bt-group-block"><p class="bt-t12m bt-c-brand">"주요 이유"</p>
              {group.reasons.iter().map(|r| view! { <p class="bt-t14">{format!("· {r}")}</p> }).collect_view()}</div>
      })}
      {move || match comments.get() {
          Some(Ok(list)) => view! {
              <div class="bt-group-comments">{list.into_iter().map(|c| comment_card(c, false)).collect_view()}</div>
          }.into_any(),
          other => {
              let ids = ids.clone();
              let label = if matches!(other, Some(Err(()))) { "다시 불러오기".to_owned() } else { format!("이 묶음의 댓글 {}개 보기", group.count) };
              view! {
                  <button type="button" class="bt-link-btn" on:click=move |_| { loading.set(true); load_group_comments(ctx, ids.clone(), comments); }>
                      {move || if loading.get() && comments.get().is_none() { view! { <span class="bt-spinner"></span> }.into_any() } else { view! { {label.clone()}{icon("chevron-right")} }.into_any() }}
                  </button>
              }.into_any()
          },
      }}
  }
  .into_any();
  sheet_frame(group.name, None, true, Callback::new(move |()| { ctx.map_sel.set(None); ctx.sheet.set(None); }), body)
}
