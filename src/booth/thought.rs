//! ④ 내 생각 정리 bottom sheet on the fixed booth tree: 1단계 쟁점 → 2단계 생각
//! 확장 → 3단계 입장 구체화 → 정리 초안. The draft asks the API's v2 AI draft
//! and falls back to the booth sentence frame after 3 seconds; finishing saves a
//! private v2 thought record.
use {
  super::{
    Ctx, Step,
    content::{self, CLUE_TITLE},
    flow::{self, Answers},
    later,
    ui::{TextArea, chip, privacy, sheet_frame},
  },
  crate::{
    api,
    types::{BoothDraftRequest, ThoughtFlowV2, ThoughtV2Payload},
  },
  leptos::{prelude::*, task::spawn_local},
};

const DRAFT_TIMEOUT_MS: i32 = 3000;

fn bars(n: u8, label: &'static str) -> impl IntoView {
  view! {
      <div class="bt-sprog">
          <div class="bt-bars" aria-hidden="true">{(1..=3).map(|i| view! { <i class:on=i <= n></i> }).collect_view()}</div>
          <p class="bt-t12m bt-c-sec">{label}</p>
      </div>
  }
}

fn clue_box(sub: &'static str, labels: Vec<&'static str>, selected: Signal<Option<usize>>, on_pick: Callback<usize>) -> impl IntoView {
  view! {
      <div class="bt-clue-box">
          <p class="bt-t15m">{CLUE_TITLE}</p>
          <p class="bt-t12 bt-c-sec">{sub}</p>
          <div class="bt-chips">
              {labels.into_iter().enumerate().map(|(i, label)| chip(label.to_owned(), Signal::derive(move || selected.get() == Some(i)), false, move || on_pick.run(i))).collect_view()}
          </div>
      </div>
  }
}

fn kw_label(title: &'static str, hint: &'static str) -> impl IntoView {
  view! { <div class="bt-label-row"><p class="bt-t12m bt-c-sec">{title}</p><p class="bt-t12 bt-c-ter">{hint}</p></div> }
}

fn context_box(label: &'static str, value: String, desc: Option<&'static str>) -> impl IntoView {
  view! {
      <div class="bt-context">
          <p class="bt-t12 bt-c-brand">{label}</p>
          <p class="bt-v">{value}</p>
          {desc.map(|d| view! { <p class="bt-desc">{d}</p> })}
      </div>
  }
}

#[component]
pub fn ThoughtSheet() -> impl IntoView {
  let ctx = Ctx::get();
  let st = ctx.st;
  if st.with_untracked(|s| !(1..=4).contains(&s.th.stage)) {
    st.update(|s| s.th.stage = 1);
  }
  let stage = Memo::new(move |_| st.with(|s| s.th.stage));
  let answers = Memo::new(move |_| st.with(|s| s.th.answers.clone()));
  let upd = move |f: &dyn Fn(&mut Answers)| st.update(|s| f(&mut s.th.answers));
  let reset3 = |a: &mut Answers| {
    a.s3_keywords.clear();
    a.s3_unknown = false;
    a.s3_clue = None;
  };
  let drafting = RwSignal::new(false);
  let saving = RwSignal::new(false);
  let error = RwSignal::new(String::new());
  let draft_epoch = StoredValue::new(0_u32);

  let make_draft = move || {
    let a = st.with_untracked(|s| s.th.answers.clone());
    draft_epoch.update_value(|e| *e += 1);
    let epoch = draft_epoch.get_value();
    drafting.set(true);
    let settle = move |text: String, source: &'static str| {
      if draft_epoch.get_value() != epoch || !drafting.get_untracked() {
        return;
      }
      st.update(|s| {
        s.th.draft = text.clone();
        s.th.draft_initial = text.clone();
        s.th.draft_source = source.to_owned();
      });
      drafting.set(false);
      ctx.log("thought", "draft_source", source);
    };
    let fallback = flow::template_draft(&a);
    let late = fallback.clone();
    later(DRAFT_TIMEOUT_MS, move || settle(late, "template"));
    let issue_title = ctx.issue.with_untracked(|i| i.as_ref().and_then(|r| r.as_ref().ok()).map(|i| i.title.clone()));
    match (flow::api_answers(&a), flow::resolve(&a), ctx.token()) {
      (Some(answers), Some(r), Some(token)) => spawn_local(async move {
        let request = BoothDraftRequest { answers, issue_id: ctx.issue_id, issue_title, lines: flow::draft_lines(&r), form: None };
        match api::thought_draft(&request, &token).await {
          Ok(r) if !r.fallback && !r.draft.trim().is_empty() => settle(r.draft, "ai"),
          _ => settle(fallback, "template"),
        }
      }),
      _ => settle(fallback, "template"),
    }
  };

  let finish = move |mode: &'static str| {
    let (a, draft) = st.with_untracked(|s| (s.th.answers.clone(), s.th.draft.trim().to_owned()));
    let (Some(answers), Some(token)) = (flow::api_answers(&a), ctx.token()) else {
      error.set("저장하지 못했어요. 다시 눌러 주세요.".into());
      return;
    };
    let draft: String = draft.chars().take(500).collect();
    saving.set(true);
    error.set(String::new());
    let payload = ThoughtV2Payload { issue_id: ctx.issue_id, thought_v2: ThoughtFlowV2 { answers, draft: draft.clone() },
      mode: None, draft_initial: None, draft_final: None, draft_source: None, draft_form: None };
    spawn_local(async move {
      match api::create_thought_v2(&payload, &token).await {
        Ok(_) => {
          saving.set(false);
          ctx.log("thought", "mode", mode);
          st.update(|s| s.th.saved = Some(mode.to_owned()));
          if mode == "comment_draft" {
            st.update(|s| s.composer = super::Composer { text: draft.clone(), from_draft: true, draft_text: draft.clone(), banner: true });
            ctx.go(Step::Comment, false);
          } else {
            ctx.go(Step::Map, false);
          }
        },
        Err(_) => {
          saving.set(false);
          error.set("저장하지 못했어요. 다시 눌러 주세요.".into());
        },
      }
    });
  };

  let skip = move || {
    st.update(|s| {
      s.th.saved = Some("skipped".into());
      if !s.composer.from_draft { s.composer.banner = false; }
      s.composer.from_draft = false;
    });
    ctx.log("thought", "skip", "");
    ctx.go(Step::Comment, false);
  };

  let body = move || -> AnyView {
    let r = flow::resolve(&answers.get_untracked());
    match (stage.get(), r) {
      (1, _) => {
        let can_next = move || answers.with(|a| a.s1_key.is_some() || !a.s1_text.trim().is_empty());
        let show_text = Memo::new(move |_| st.with(|s| s.th.other_open || !s.th.answers.s1_text.is_empty()));
        let show_clues = Memo::new(move |_| answers.with(|a| a.s1_key == Some('E')));
        view! {
            {bars(1, "1/3")}
            <div class="bt-qblock"><p class="bt-t18b">{content::STAGE1_QUESTION}</p><p class="bt-t12 bt-c-sec">{content::STAGE1_SUB}</p></div>
            <div class="bt-chips">
                {content::STAGE1_OPTIONS.iter().map(|o| {
                    let key = o.key;
                    chip(o.label.to_owned(), Signal::derive(move || answers.with(|a| a.s1_key == Some(key))), false, move || upd(&|a| {
                        a.s1_key = if a.s1_key == Some(key) { None } else { Some(key) };
                        a.s1_clue = None;
                        a.s2_index = None;
                        a.s2_clue = None;
                        reset3(a);
                    }))
                }).collect_view()}
                {chip(content::STAGE1_OTHER.to_owned(), Signal::derive(move || answers.with(|a| !a.s1_text.trim().is_empty())), true,
                    move || st.update(|s| s.th.other_open = !s.th.other_open))}
            </div>
            <Show when=move || show_clues.get()>
                {clue_box(content::CLUE_SUB, content::STAGE1_CLUES.iter().map(|c| c.label).collect(),
                    Signal::derive(move || answers.with(|a| a.s1_clue)),
                    Callback::new(move |i| upd(&|a| { a.s1_clue = if a.s1_clue == Some(i) { None } else { Some(i) }; a.s2_index = None; a.s2_clue = None; reset3(a); })))}
            </Show>
            <Show when=move || show_text.get()>
                <TextArea value=st.with_untracked(|s| s.th.answers.s1_text.clone()) placeholder="떠오른 생각을 자유롭게 적어 주세요."
                    on_input=Callback::new(move |v: String| upd(&|a| a.s1_text = v.clone()))/>
            </Show>
            {privacy("답변은 나만 볼 수 있어요")}
            <div class="bt-sheet-actions">
                <button type="button" class="bt-btn bt-btn-ghost side" on:click=move |_| skip()>"건너뛰기"</button>
                <button type="button" class="bt-btn bt-btn-primary" disabled=move || !can_next()
                    on:click=move |_| {
                        let value = answers.with_untracked(|a| format!("{}{}", a.s1_key.map_or("직접입력".to_owned(), |k| k.to_string()), a.s1_clue.map_or(String::new(), |c| format!(":단서{c}"))));
                        ctx.log("thought", "s1", &value);
                        st.update(|s| s.th.stage = 2);
                    }>"다음"</button>
            </div>
        }.into_any()
      },
      (2, Some(r)) => {
        let p = r.p;
        let s1 = flow::s1_display(Some(&r), &r.s1_text);
        let can_next = move || answers.with(|a| a.s2_index.is_some() || !a.s2_text.trim().is_empty());
        let option_clues = Memo::new(move |_| answers.with(|a| a.s2_index.map(|i| p.options[i].clues).filter(|c| !c.is_empty())));
        view! {
            {bars(2, "2/3")}
            {context_box("내가 고른 쟁점", s1, r.s1_clue_desc)}
            <div class="bt-qblock"><p class="bt-t18b">{p.question}</p><p class="bt-t12 bt-c-sec">{content::STAGE2_SUB}</p></div>
            <div class="bt-kw-block">
                {kw_label("키워드", "선택")}
                <div class="bt-chips">
                    {p.options.iter().enumerate().map(|(i, o)| chip(o.label.to_owned(), Signal::derive(move || answers.with(|a| a.s2_index == Some(i))), false,
                        move || upd(&|a| { a.s2_index = if a.s2_index == Some(i) { None } else { Some(i) }; a.s2_clue = None; reset3(a); }))).collect_view()}
                </div>
                {move || option_clues.get().map(|clues| clue_box(content::CLUE_SUB, clues.iter().map(|c| c.label).collect(),
                    Signal::derive(move || answers.with(|a| a.s2_clue)),
                    Callback::new(move |i| upd(&|a| { a.s2_clue = if a.s2_clue == Some(i) { None } else { Some(i) }; reset3(a); }))))}
            </div>
            <div class="bt-kw-block">
                {kw_label("내 생각", "자유 입력")}
                <TextArea value=st.with_untracked(|s| s.th.answers.s2_text.clone()) placeholder=content::TEXT_PLACEHOLDER
                    on_input=Callback::new(move |v: String| upd(&|a| a.s2_text = v.clone()))/>
            </div>
            {privacy("답변은 나만 볼 수 있어요")}
            <div class="bt-sheet-actions">
                <button type="button" class="bt-btn bt-btn-secondary side" on:click=move |_| st.update(|s| s.th.stage = 1)>"이전"</button>
                <button type="button" class="bt-btn bt-btn-primary" disabled=move || !can_next()
                    on:click=move |_| {
                        let value = answers.with_untracked(|a| format!("{}{}", a.s2_index.map_or("직접입력".to_owned(), |i| i.to_string()), a.s2_clue.map_or(String::new(), |c| format!(":단서{c}"))));
                        ctx.log("thought", "s2", &value);
                        st.update(|s| s.th.stage = 3);
                    }>"다음"</button>
            </div>
        }.into_any()
      },
      (3, Some(r)) if r.s3_question.is_some() => {
        let options = r.s3_options;
        let trail = format!("{} → {}", flow::s1_display(Some(&r), &r.s1_text), flow::s2_display(&r));
        let can_next = move || answers.with(|a| !a.s3_keywords.is_empty() || a.s3_unknown || !a.s3_text.trim().is_empty());
        let unknown = Memo::new(move |_| answers.with(|a| a.s3_unknown));
        view! {
            {bars(3, "3/3")}
            {context_box("앞선 답변", trail, r.clue_desc)}
            <div class="bt-qblock"><p class="bt-t18b">{r.s3_question.unwrap_or_default()}</p><p class="bt-t12 bt-c-sec">{content::STAGE3_SUB}</p></div>
            <div class="bt-kw-block">
                {kw_label("키워드", "선택")}
                <div class="bt-chips">
                    {options.iter().map(|k| {
                        let k: &'static str = k;
                        chip(k.to_owned(), Signal::derive(move || answers.with(|a| a.s3_keywords.iter().any(|x| x == k))), false, move || upd(&|a| {
                            if let Some(pos) = a.s3_keywords.iter().position(|x| x == k) { a.s3_keywords.remove(pos); } else { a.s3_keywords.push(k.to_owned()); }
                            a.s3_unknown = false;
                            a.s3_clue = None;
                        }))
                    }).collect_view()}
                    {chip(content::STAGE3_UNKNOWN.to_owned(), unknown.into(), false, move || upd(&|a| { a.s3_unknown = !a.s3_unknown; a.s3_keywords.clear(); a.s3_clue = None; }))}
                </div>
                <Show when=move || unknown.get()>
                    {clue_box(content::CLUE_SUB3, content::STAGE3_CLUES.to_vec(), Signal::derive(move || answers.with(|a| a.s3_clue)),
                        Callback::new(move |i| upd(&|a| a.s3_clue = if a.s3_clue == Some(i) { None } else { Some(i) })))}
                </Show>
            </div>
            <div class="bt-kw-block">
                {kw_label("내 생각", "자유 입력")}
                <TextArea value=st.with_untracked(|s| s.th.answers.s3_text.clone()) placeholder=content::TEXT_PLACEHOLDER
                    on_input=Callback::new(move |v: String| upd(&|a| a.s3_text = v.clone()))/>
            </div>
            {privacy("답변은 나만 볼 수 있어요")}
            <div class="bt-sheet-actions">
                <button type="button" class="bt-btn bt-btn-secondary side" on:click=move |_| st.update(|s| s.th.stage = 2)>"이전"</button>
                <button type="button" class="bt-btn bt-btn-primary" disabled=move || !can_next()
                    on:click=move |_| {
                        let value = answers.with_untracked(|a| if a.s3_unknown { format!("모르겠어요{}", a.s3_clue.map_or(String::new(), |c| format!(":단서{c}"))) } else { a.s3_keywords.join(",") });
                        ctx.log("thought", "s3", &value);
                        st.update(|s| { s.th.stage = 4; s.th.draft.clear(); s.th.draft_initial.clear(); s.th.draft_source.clear(); });
                    }>"정리 보기"</button>
            </div>
        }.into_any()
      },
      (4, Some(r)) => {
        if st.with_untracked(|s| s.th.draft.is_empty()) && !drafting.get_untracked() {
          later(0, make_draft);
          drafting.set(true);
        }
        let s1 = flow::s1_display(Some(&r), &r.s1_text);
        let (s2, s3) = (flow::s2_display(&r), flow::s3_display(&r));
        let empty = move || st.with(|s| s.th.draft.trim().is_empty());
        let blocked = move || drafting.get() || saving.get() || empty();
        view! {
            {bars(3, "완료")}
            <div class="bt-qblock"><p class="bt-t18b">"내 생각 정리 초안"</p><p class="bt-t12 bt-c-sec">"내가 답한 내용만 이어 붙였어요. 자유롭게 고친 뒤 쓸 곳을 골라 주세요."</p></div>
            <div class="bt-trail bt-t12">
                <div class="bt-row"><p class="bt-k">"1 쟁점"</p><p class="bt-c-sec">{s1}</p></div>
                <div class="bt-row"><p class="bt-k">"2 생각 확장"</p><p class="bt-c-sec">{s2}</p></div>
                <div class="bt-row"><p class="bt-k">"3 입장 구체화"</p><p class="bt-c-sec">{s3}</p></div>
            </div>
            <div class="bt-kw-block">
                {kw_label("정리 초안", "눌러서 수정")}
                {move || if drafting.get() {
                    view! { <div class="bt-loading-draft"><span class="bt-spinner"></span><p class="bt-t14">"정리 초안을 만들고 있어요"</p></div> }.into_any()
                } else {
                    view! { <TextArea value=st.with_untracked(|s| s.th.draft.clone()) placeholder="정리 초안" brand=true rows=5
                        on_input=Callback::new(move |v: String| st.update(|s| s.th.draft = v))/> }.into_any()
                }}
            </div>
            <Show when=move || !error.get().is_empty()><p class="bt-t13 bt-c-danger">{move || error.get()}</p></Show>
            {privacy("게시 여부는 내가 직접 정해요")}
            <div class="bt-sheet-actions col">
                <button type="button" class="bt-btn bt-btn-primary" disabled=blocked on:click=move |_| finish("comment_draft")>"이 정리로 댓글 초안 쓰기"</button>
                <button type="button" class="bt-btn bt-btn-secondary" disabled=blocked on:click=move |_| finish("private")>"비공개로 저장하고 다음으로"</button>
            </div>
        }.into_any()
      },
      _ => {
        later(0, move || st.update(|s| s.th.stage = 1));
        ().into_any()
      },
    }
  };
  sheet_frame("내 생각 정리".into(), Some("lightbulb"), false, Callback::new(move |()| ctx.go(Step::Briefing, true)), view! { {body} }.into_any())
}
