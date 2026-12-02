//! Booth screens outside the issue tabs: 스플래시, 닉네임, 동의, 미션 안내, 1분 설문.
use {
  super::{
    Ctx, Sheet, Step,
    content::{self, CONSENT_ITEMS, ConsentDetail},
    later,
    ui::{TextArea, chip, sheet_frame},
  },
  crate::{api, session, types::Screen},
  leptos::{prelude::*, task::spawn_local},
};

const BRAND: &str = "public/brand";

/// ① Brand splash with the booth pill; continues to the nickname after 1.8s or on tap.
#[component]
pub fn Splash() -> impl IntoView {
  let ctx = Ctx::get();
  let next = move || if ctx.step.get_untracked() == Step::Splash { ctx.go(Step::Nickname, false) };
  later(1800, next);
  view! {
      <section class="bt-splash" role="status" aria-label="Prism 시작 중" on:click=move |_| next()>
          <img class="splash-wordmark" src=format!("{BRAND}/prism-wordmark.png") alt="Prism"/>
          <p class="splash-slogan">{crate::screens::onboarding::TAGLINE}</p>
          <div class="bt-booth-pill">"PRISM: 시사 이슈도 노잼필패"</div>
      </section>
  }
}

/// ② The app's nickname screen as is; its hand-off to Terms moves the booth to consent.
#[component]
pub fn NicknameStep() -> impl IntoView {
  let ctx = Ctx::get();
  let screen = RwSignal::new(Screen::Nickname);
  Effect::new(move |_| {
    if screen.get() == Screen::Terms {
      ctx.go(Step::Consent, false);
    }
  });
  view! {
      <main class="container auth-container">
          <crate::screens::nickname::Nickname screen=screen token=ctx.token nickname_signal=ctx.nickname/>
      </main>
  }
}

/// ② 약관 동의 with the booth's five required rows. Policy rows open the app's
/// documents in place; the 체험 기록 row opens its consent text in a sheet.
#[component]
pub fn ConsentStep() -> impl IntoView {
  let ctx = Ctx::get();
  let checked = RwSignal::new([false; CONSENT_ITEMS.len()]);
  let all = move || checked.get().iter().all(|v| *v);
  let doc = RwSignal::new(None::<crate::types::DocKind>);
  let doc_screen = RwSignal::new(Screen::Terms);
  Effect::new(move |_| {
    if !matches!(doc_screen.get(), Screen::Document(_)) {
      doc.set(None);
    }
  });
  let accept = move |_| {
    if !all() {
      return;
    }
    if !session::store_consent() {
      leptos::logging::warn!("consent marker could not be persisted");
    }
    ctx.st.update(|s| s.consented = true);
    ctx.refresh_status();
    ctx.go(Step::Mission, false);
  };
  view! {
      {move || match doc.get() {
          Some(kind) => view! {
              <main class="container"><crate::screens::document::Document screen=doc_screen kind=kind/></main>
          }.into_any(),
          None => view! {
              <main class="container auth-container">
              <section class="auth-screen terms-screen" aria-labelledby="terms-title">
                  <crate::screens::interests::AuthTopBar on_back=move |_| ctx.go(Step::Nickname, false)/>
                  <main class="terms-body">
                  <h1 id="terms-title">"서비스 이용을 위해"<br/>"약관에 동의해 주세요"</h1>
                  <p class="terms-description">"필수 항목에 동의하면 Prism을 시작할 수 있어요"</p>
                  <label class=move || if all() { "agreement-all is-checked" } else { "agreement-all" }>
                      <input type="checkbox" prop:checked=all on:change=move |ev| checked.set([event_target_checked(&ev); CONSENT_ITEMS.len()])/>
                      <span class="agreement-check" aria-hidden="true"><img src="public/brand/icons/check.svg" alt=""/></span>
                      <span>"약관 전체 동의"</span>
                  </label>
                  <ul class="agreement-list">
                      {CONSENT_ITEMS.iter().enumerate().map(|(index, item)| view! {
                          <li><label class="agreement-row">
                              <input type="checkbox" prop:checked=move || checked.get()[index]
                                  on:change=move |ev| checked.update(|state| state[index] = event_target_checked(&ev))/>
                              <span class="agreement-check" aria-hidden="true"><img src="public/brand/icons/check.svg" alt=""/></span>
                              <span class="agreement-label">{item.label}</span>
                          </label>
                          {item.detail.as_ref().map(|detail| {
                              let open = match detail {
                                  ConsentDetail::Document(kind) => {
                                      let kind = *kind;
                                      Callback::new(move |()| { doc_screen.set(Screen::Document(kind)); doc.set(Some(kind)); })
                                  },
                                  ConsentDetail::Text { .. } => Callback::new(move |()| ctx.sheet.set(Some(Sheet::ConsentText(index)))),
                              };
                              view! {
                                  <button type="button" class="agreement-detail" aria-label="전문 보기" on:click=move |_| open.run(())>
                                      <img src="public/brand/icons/chevron-right.svg" alt=""/>
                                  </button>
                              }
                          })}
                          </li>
                      }).collect_view()}
                  </ul>
                  </main>
                  <footer class="terms-actions">
                      <button type="button" class="prism-button prism-button--primary" disabled=move || !all() on:click=accept>"동의하고 시작하기"</button>
                  </footer>
              </section>
              </main>
          }.into_any(),
      }}
  }
}

pub fn consent_sheet(index: usize) -> AnyView {
  let ctx = Ctx::get();
  let item = &CONSENT_ITEMS[index];
  let Some(ConsentDetail::Text { title, intro, bullets }) = item.detail.as_ref() else {
    return ().into_any();
  };
  let body = view! {
      <div class="bt-consent-doc">
          <p class="bt-t15m">{*title}</p>
          <p class="bt-t14">{*intro}</p>
          <ul>{bullets.iter().map(|(k, v)| view! { <li class="bt-t14">{k.map(|k| view! { <b>{format!("{k}: ")}</b> })}{*v}</li> }).collect_view()}</ul>
      </div>
  }
  .into_any();
  sheet_frame(item.label.replace("[필수] ", ""), None, false, Callback::new(move |()| ctx.sheet.set(None)), body)
}

pub fn mission_item(i: usize, title: &'static str, sub: String, done: bool) -> impl IntoView {
  view! {
      <div class="bt-mission-item">
          <div class="bt-badge" class:done=done>{if done { "✓".to_owned() } else { (i + 1).to_string() }}</div>
          <div class="bt-txt"><p class="bt-t15m">{title}</p><p class="bt-t12 bt-c-sec">{sub}</p></div>
      </div>
  }
}

/// ② 미션 안내: five steps, about three minutes.
#[component]
pub fn Mission() -> impl IntoView {
  let ctx = Ctx::get();
  view! {
      <section class="bt-screen">
          <div class="bt-mission-body">
              <img class="bt-char" src=format!("{BRAND}/character-confident.png") alt="" style="width:112px;height:112px"/>
              <div class="bt-col-6">
                  <p class="bt-t22b bt-center">"이슈 하나로 Prism을"<br/>"끝까지 체험해 보세요"</p>
                  <p class="bt-t14 bt-c-sec bt-center">"약 3분 · 5단계예요"</p>
              </div>
              <div class="bt-mission-list">
                  {content::MISSIONS.iter().enumerate().map(|(i, (title, sub))| mission_item(i, title, (*sub).to_owned(), false)).collect_view()}
              </div>
          </div>
          <div class="bt-grow"></div>
          <div class="bt-bottom-actions">
              <button type="button" class="bt-btn bt-btn-primary" on:click=move |_| ctx.go(Step::Briefing, false)>"시작하기"</button>
          </div>
      </section>
  }
}

fn likert_row(id: &'static str, text: &'static str, missing: RwSignal<Vec<&'static str>>) -> impl IntoView {
  let ctx = Ctx::get();
  let is_missing = move || missing.with(|m| m.contains(&id));
  view! {
      <div class="bt-likert" id=format!("q-{id}")>
          <p class="bt-t15m bt-q-title" class:missing=is_missing>{format!("{text} *")}</p>
          <div class="bt-opts" role="radiogroup" aria-label=text>
              {(1_u8..=5).map(|n| view! {
                  <button type="button" class="bt-opt" class:sel=move || ctx.st.with(|s| s.sv.likert.get(id) == Some(&n))
                      aria-label=format!("{n}점")
                      on:click=move |_| {
                          ctx.st.update(|s| { s.sv.likert.insert(id.to_owned(), n); });
                          missing.update(|m| m.retain(|x| *x != id));
                      }>{n.to_string()}</button>
              }).collect_view()}
          </div>
          <Show when=is_missing><p class="bt-t12 bt-c-danger">"답을 골라 주세요"</p></Show>
          <div class="bt-ends"><p class="bt-t12 bt-c-ter">"전혀 아니다"</p><p class="bt-t12 bt-c-ter">"매우 그렇다"</p></div>
      </div>
  }
}

fn scroll_to(id: &str) {
  if let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(&format!("q-{id}"))) {
    el.scroll_into_view();
  }
}

fn choice_question(q: &'static content::ChoiceQuestion, missing: RwSignal<Vec<&'static str>>) -> impl IntoView {
  let ctx = Ctx::get();
  let id = q.id;
  let current = move || ctx.st.with(|s| s.sv.choice.get(id).cloned());
  let pick = move |value: &'static str| {
    ctx.st.update(|s| {
      if s.sv.choice.get(id).map(String::as_str) == Some(value) {
        s.sv.choice.remove(id);
      } else {
        s.sv.choice.insert(id.to_owned(), value.to_owned());
      }
    });
    missing.update(|m| m.retain(|x| *x != id));
  };
  let is_missing = move || missing.with(|m| m.contains(&id));
  let other_on = Memo::new(move |_| q.other.is_some_and(|o| current().as_deref() == Some(o)));
  view! {
      <div class="bt-survey-q" id=format!("q-{id}")>
          <p class="bt-t15m bt-q-title" class:missing=is_missing>{format!("{} *", q.text)}</p>
          <div class="bt-chips">
              {q.options.iter().map(|o| {
                  let o: &'static str = o;
                  chip(o.to_owned(), Signal::derive(move || current().as_deref() == Some(o)), false, move || pick(o))
              }).collect_view()}
              {q.other.map(|other| chip(other.to_owned(), other_on.into(), true, move || pick(other)))}
          </div>
          <Show when=move || other_on.get()>
              <input class="bt-input" maxlength="100" placeholder="고치면 좋을 점을 적어 주세요" aria-label="기타 의견"
                  prop:value=ctx.st.with_untracked(|s| s.sv.q10_other.clone())
                  on:input=move |ev| { let v = event_target_value(&ev); ctx.st.update(|s| s.sv.q10_other = v); missing.update(|m| m.retain(|x| *x != id)); }/>
          </Show>
          <Show when=is_missing><p class="bt-t12 bt-c-danger">"답을 골라 주세요"</p></Show>
      </div>
  }
}

fn survey_answers(sv: &super::SurveyState) -> serde_json::Value {
  let mut map = serde_json::Map::new();
  for (k, v) in &sv.likert {
    map.insert(k.clone(), serde_json::json!(v));
  }
  for (k, v) in &sv.choice {
    map.insert(k.clone(), serde_json::json!(v));
  }
  map.insert("q10_other".into(), serde_json::json!(sv.q10_other.trim()));
  map.insert("q11".into(), serde_json::json!(sv.q11.trim()));
  serde_json::Value::Object(map)
}

/// ⑦ 1분 설문 (two pages). Submitting saves the answers and opens the app's Home.
#[component]
pub fn Survey() -> impl IntoView {
  let ctx = Ctx::get();
  let missing = RwSignal::new(Vec::<&'static str>::new());
  let sending = RwSignal::new(false);
  let failed = RwSignal::new(false);
  let page = Memo::new(move |_| ctx.st.with(|s| s.sv.page.max(1)));
  let next = move |_| {
    let miss: Vec<&'static str> = ctx.st.with_untracked(|s| content::LIKERT.iter().map(|(id, _)| *id).filter(|id| !s.sv.likert.contains_key(*id)).collect());
    if let Some(first) = miss.first().copied() {
      missing.set(miss);
      scroll_to(first);
      return;
    }
    ctx.st.update(|s| s.sv.page = 2);
    super::scroll_top();
  };
  let submit = move |_| {
    if sending.get_untracked() {
      return;
    }
    let (miss_likert, miss_choice) = ctx.st.with_untracked(|s| {
      let likert: Vec<&'static str> = content::LIKERT.iter().map(|(id, _)| *id).filter(|id| !s.sv.likert.contains_key(*id)).collect();
      let choice: Vec<&'static str> = content::CHOICES
        .iter()
        .filter(|q| match s.sv.choice.get(q.id) {
          None => true,
          Some(v) => q.other == Some(v.as_str()) && s.sv.q10_other.trim().is_empty(),
        })
        .map(|q| q.id)
        .collect();
      (likert, choice)
    });
    if !miss_likert.is_empty() {
      missing.set(miss_likert);
      ctx.st.update(|s| s.sv.page = 1);
      return;
    }
    if let Some(first) = miss_choice.first().copied() {
      missing.set(miss_choice);
      scroll_to(first);
      return;
    }
    let Some(token) = ctx.token() else {
      failed.set(true);
      return;
    };
    let answers = ctx.st.with_untracked(|s| survey_answers(&s.sv));
    sending.set(true);
    failed.set(false);
    spawn_local(async move {
      match api::booth_survey(ctx.issue_id, &answers, &token).await {
        Ok(at) => {
          ctx.status.update(|s| s.survey_at = Some(at));
          ctx.log("survey", "submit", "");
          ctx.flush();
          ctx.show_toast("설문을 제출했어요. 고마워요!", 1500);
          later(1200, super::leave_to_home);
        },
        Err(_) => {
          sending.set(false);
          failed.set(true);
        },
      }
    });
  };
  view! {
      <section class="bt-screen">
          <div class="bt-sticky-top"><super::ui::StepBar n=5/></div>
          {move || if page.get() == 1 {
              view! {
                  <div class="bt-survey-body bt-grow">
                      <div class="bt-col-4"><p class="bt-t20b">"Prism이 나에게 도움이 됐나요?"</p><p class="bt-t13 bt-c-sec">"1장 / 2장 · 1 = 전혀 아니다, 5 = 매우 그렇다"</p></div>
                      <p class="bt-t12m bt-c-brand">{content::SURVEY_SECTION_A}</p>
                      {content::LIKERT.iter().map(|(id, text)| likert_row(id, text, missing)).collect_view()}
                  </div>
                  <div class="bt-bottom-cta"><button type="button" class="bt-btn bt-btn-primary" on:click=next>"다음"</button></div>
              }.into_any()
          } else {
              view! {
                  <div class="bt-survey-body bt-grow">
                      <div class="bt-col-4"><p class="bt-t20b">"사용 경험을 알려 주세요"</p><p class="bt-t13 bt-c-sec">"2장 / 2장 · * 표시 문항에 답하면 제출할 수 있어요"</p></div>
                      <p class="bt-t12m bt-c-brand">{content::SURVEY_SECTION_B}</p>
                      {content::CHOICES.iter().filter(|q| q.section == 'B').map(|q| choice_question(q, missing)).collect_view()}
                      <p class="bt-t12m bt-c-brand">{content::SURVEY_SECTION_C}</p>
                      {content::CHOICES.iter().filter(|q| q.section == 'C').map(|q| choice_question(q, missing)).collect_view()}
                      <div class="bt-survey-q">
                          <p class="bt-t15m">{content::FREE_TEXT}</p>
                          <TextArea value=ctx.st.with_untracked(|s| s.sv.q11.clone()) placeholder=content::FREE_PLACEHOLDER
                              on_input=Callback::new(move |v: String| ctx.st.update(|s| s.sv.q11 = v))/>
                      </div>
                  </div>
                  <div class="bt-bottom-cta">
                      <Show when=move || failed.get()>
                          <div class="bt-err-banner" role="alert"><span class="bt-err-ic">"!"</span><p class="bt-t13">"제출하지 못했어요. 답변은 그대로 있어요. 다시 눌러 주세요."</p></div>
                      </Show>
                      <button type="button" class="bt-btn bt-btn-primary" disabled=move || sending.get() on:click=submit>
                          {move || if sending.get() { view! { <span class="bt-spinner white"></span> }.into_any() }
                              else if failed.get() { "다시 제출하기".into_any() } else { "제출하기".into_any() }}
                      </button>
                  </div>
              }.into_any()
          }}
      </section>
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn survey_payload_uses_question_ids() {
    let mut sv = super::super::SurveyState::default();
    sv.likert.insert("q1".into(), 4);
    sv.choice.insert("q6".into(), "고쳐서 썼다".into());
    sv.q11 = " 좋아요 ".into();
    let value = survey_answers(&sv);
    assert_eq!(value["q1"], 4);
    assert_eq!(value["q6"], "고쳐서 썼다");
    assert_eq!(value["q11"], "좋아요");
    assert_eq!(value["q10_other"], "");
  }
}
