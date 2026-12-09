//! v2-only view and editor for saved thought records (`thought_v2`).
//!
//! A record with `thought_v2` is read and edited here. The edit always sends the
//! complete v2 payload to `PATCH /v1/me/thoughts/:id`; a legacy payload is never
//! sent for a v2 record (prism-api rejects it with `400 invalid_input`). Legacy
//! v1 records keep the editor in `activity_thoughts.rs`.
//!
//! Keywords and clue stay as the user first chose them: the step-2 and step-3
//! keyword options were generated for that flow and are not stored, so the editor
//! can change the step-1 choice, the free text, and the draft, but not add keywords.
use {
  super::thought_buffer::{UNSURE_STEP1, build_answers_with_clues},
  crate::types::{ThoughtAnswer, ThoughtFlowV2, ThoughtV2Payload},
  leptos::prelude::*,
};

/// prism-api `MAX_CHOICE_CHARS` / `MAX_CUSTOM_CHARS` / `MAX_ANSWER_CHARS` / `MAX_DRAFT_CHARS`.
const MAX_CHOICE_CHARS: usize = 32;
const MAX_CUSTOM_CHARS: usize = 80;
const MAX_TEXT_CHARS: usize = 500;
const MAX_DRAFT_CHARS: usize = 500;

const MSG_STEP1: &str = "쟁점을 고르거나 1~80자로 입력해 주세요.";
const MSG_STEP1_CHOICE_LEN: &str = "선택지는 32자 이내여야 해요.";
const MSG_TEXT_LEN: &str = "글은 500자 이내로 입력해 주세요.";
const MSG_KEYWORDS: &str = "2단계나 3단계에 키워드나 글을 하나 이상 남겨 주세요.";
const MSG_DRAFT_EMPTY: &str = "정리 초안을 입력해 주세요.";
const MSG_DRAFT_LEN: &str = "정리 초안은 500자 이내로 입력해 주세요.";

/// Step-1 heading when the briefing carries no AI question: loading, a failed
/// fetch, no token, or a legacy briefing with `thought_start` = null. Same label
/// as the completion trail's first step (`read_view`); the v1 question is never used.
const STEP1_FALLBACK_HEADING: &str = "1 쟁점";
/// Step-1 guidance under the question (Figma frame 01). `thought_buffer.rs` renders
/// the same sentence for the sheet's step 1.
const STEP1_GUIDANCE: &str = "기사에서 눈에 띈 쟁점 하나를 골라 주세요. 정답은 없어요.";

/// The issue's pre-generated step-1 question and choices (`briefing.thought_start`),
/// fetched when the editor opens; `None` until the fetch succeeds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Step1Source {
  pub question: String,
  pub options:  Vec<String>,
}

/// The step-1 heading: the AI question when it is available, otherwise the trail
/// label. Never the v1 question.
fn step1_heading(source: Option<&Step1Source>) -> String {
  source
    .map(|source| source.question.trim())
    .filter(|question| !question.is_empty())
    .unwrap_or(STEP1_FALLBACK_HEADING)
    .to_owned()
}

/// Step-1 chips: the issue's current options, plus the saved choice when the
/// issue no longer lists it, so the current answer stays visible and re-saves.
pub(super) fn step1_chip_options(issues: &[String], saved: &ThoughtAnswer) -> Vec<String> {
  let mut options = issues.to_vec();
  if saved.kind == "choice" && saved.value != UNSURE_STEP1 && !options.contains(&saved.value) {
    options.push(saved.value.clone());
  }
  options
}

/// The v2 answers and draft for `PATCH`, built on the saved record: step 2 and 3
/// keywords and the clue come from `saved`; the step-1 answer, the free texts,
/// and the draft come from the form. Same rules as create.
pub(super) fn payload_for(
  saved: &ThoughtFlowV2,
  step1: Option<ThoughtAnswer>,
  step2_text: &str,
  step3_text: &str,
  draft: &str,
) -> Result<ThoughtFlowV2, &'static str> {
  let step1 = step1
    .map(|answer| ThoughtAnswer {
      kind:  answer.kind,
      value: answer.value.trim().to_owned(),
    })
    .filter(|answer| !answer.value.is_empty())
    .ok_or(MSG_STEP1)?;
  let limit = if step1.kind == "custom" { MAX_CUSTOM_CHARS } else { MAX_CHOICE_CHARS };
  if step1.value.chars().count() > limit {
    return Err(if step1.kind == "custom" { MSG_STEP1 } else { MSG_STEP1_CHOICE_LEN });
  }
  if step2_text.trim().chars().count() > MAX_TEXT_CHARS || step3_text.trim().chars().count() > MAX_TEXT_CHARS {
    return Err(MSG_TEXT_LEN);
  }
  let answers = build_answers_with_clues(
    &step1,
    &saved.answers.step2.keywords,
    step2_text,
    saved.answers.step2.clue.as_deref(),
    &saved.answers.step3.keywords,
    step3_text,
    saved.answers.step3.clue.as_deref(),
  )
  .ok_or(MSG_KEYWORDS)?;
  let draft = draft.trim();
  if draft.is_empty() {
    return Err(MSG_DRAFT_EMPTY);
  }
  if draft.chars().count() > MAX_DRAFT_CHARS {
    return Err(MSG_DRAFT_LEN);
  }
  Ok(ThoughtFlowV2 {
    answers,
    draft: draft.to_owned(),
  })
}

/// The editable fields of a v2 record. All signals are `Copy`, so the view and
/// the save handler share them.
#[derive(Clone, Copy)]
pub(super) struct V2Form {
  pub step1:             RwSignal<Option<ThoughtAnswer>>,
  pub step1_custom_mode: RwSignal<bool>,
  pub step1_custom:      RwSignal<String>,
  pub step2_text:        RwSignal<String>,
  pub step3_text:        RwSignal<String>,
  pub draft:             RwSignal<String>,
  pub error:             RwSignal<String>,
  pub saving:            RwSignal<bool>,
}

impl V2Form {
  pub(super) fn new() -> Self {
    Self {
      step1:             RwSignal::new(None),
      step1_custom_mode: RwSignal::new(false),
      step1_custom:      RwSignal::new(String::new()),
      step2_text:        RwSignal::new(String::new()),
      step3_text:        RwSignal::new(String::new()),
      draft:             RwSignal::new(String::new()),
      error:             RwSignal::new(String::new()),
      saving:            RwSignal::new(false),
    }
  }

  /// Copies a saved record into the form.
  pub(super) fn load(self, saved: &ThoughtFlowV2) {
    let step1 = saved.answers.step1.clone();
    self.step1_custom_mode.set(step1.kind == "custom");
    self.step1_custom.set(if step1.kind == "custom" { step1.value.clone() } else { String::new() });
    self.step1.set(Some(step1));
    self.step2_text.set(saved.answers.step2.text.clone());
    self.step3_text.set(saved.answers.step3.text.clone());
    self.draft.set(saved.draft.clone());
    self.error.set(String::new());
  }

  /// True when any editable field differs from the saved record.
  pub(super) fn changed_from(self, saved: &ThoughtFlowV2) -> bool {
    self.step1.with(|current| current.as_ref() != Some(&saved.answers.step1))
      || self.step2_text.with(|text| text.trim() != saved.answers.step2.text)
      || self.step3_text.with(|text| text.trim() != saved.answers.step3.text)
      || self.draft.with(|text| text.trim() != saved.draft)
  }
}

/// Read-only v2 answers: the trail from the completion step, then the draft.
pub(super) fn read_view(flow: &ThoughtFlowV2) -> AnyView {
  let answers = &flow.answers;
  let step2 = answer_summary(&answers.step2.keywords, answers.step2.clue.as_deref(), &answers.step2.text);
  let step3 = answer_summary(&answers.step3.keywords, answers.step3.clue.as_deref(), &answers.step3.text);
  let step1 = answers.step1.value.clone();
  let draft = flow.draft.clone();
  view! { <>
      <section class="thought-answer"><h3>"1 쟁점"</h3><p>{step1}</p></section>
      <section class="thought-answer"><h3>"2 생각 확장"</h3><p>{step2}</p></section>
      <section class="thought-answer"><h3>"3 입장 구체화"</h3><p>{step3}</p></section>
      <section class="thought-answer"><h3>"정리 초안"</h3><p>{draft}</p></section>
  </> }
  .into_any()
}

/// Keywords, clue, and text joined for display (same order as the completion trail).
fn answer_summary(keywords: &[String], clue: Option<&str>, text: &str) -> String {
  let mut parts: Vec<String> = keywords.to_vec();
  if let Some(clue) = clue.filter(|clue| !clue.trim().is_empty()) {
    parts.push(clue.to_owned());
  }
  let text = text.trim();
  if !text.is_empty() {
    parts.push(text.to_owned());
  }
  parts.join(" · ")
}

/// The v2 editor: the step-1 choice (issue options), the step-2 and step-3 texts,
/// and the draft. The saved keywords are shown but cannot be changed here.
pub(super) fn edit_view(saved: ThoughtFlowV2, form: V2Form, source: RwSignal<Option<Step1Source>>, on_save: Callback<()>) -> AnyView {
  let saved_step1 = saved.answers.step1.clone();
  let step1_options = move || source.get().map(|source| source.options).unwrap_or_default();
  let kept_keywords = |items: &[String]| {
    items
      .iter()
      .map(|item| view! { <span class="thought-chip is-selected thought-chip-static">{item.clone()}</span> })
      .collect_view()
  };
  let step2_keywords = kept_keywords(&saved.answers.step2.keywords);
  let step3_keywords = kept_keywords(&saved.answers.step3.keywords);
  let clue = saved.answers.step2.clue.clone();
  let step3_clue = saved.answers.step3.clue.clone();
  view! { <div class="thought-edit-form thought-edit-v2">
        <section><h3>{move || step1_heading(source.get().as_ref())}</h3>
            <p class="thought-buffer-hint">{STEP1_GUIDANCE}</p>
            <div class="thought-buffer-chips">
                {move || step1_chip_options(&step1_options(), &saved_step1).into_iter().map(|value| {
                    let check = value.clone();
                    let pick = value.clone();
                    view! { <button type="button"
                        class=move || if !form.step1_custom_mode.get() && form.step1.with(|answer| answer.as_ref().is_some_and(|picked| picked.value == check)) { "thought-chip is-selected" } else { "thought-chip" }
                        on:click=move |_| { form.step1.set(Some(ThoughtAnswer { kind: "choice".into(), value: pick.clone() })); form.step1_custom_mode.set(false); }>
                        {value}</button> }
                }).collect_view()}
                <button type="button"
                    class=move || if !form.step1_custom_mode.get() && form.step1.with(|answer| answer.as_ref().is_some_and(|picked| picked.value == UNSURE_STEP1)) { "thought-chip is-selected" } else { "thought-chip" }
                    on:click=move |_| { form.step1.set(Some(ThoughtAnswer { kind: "choice".into(), value: UNSURE_STEP1.into() })); form.step1_custom_mode.set(false); }>
                    {UNSURE_STEP1}</button>
                <button type="button" class=move || if form.step1_custom_mode.get() { "thought-chip is-custom is-selected" } else { "thought-chip is-custom" }
                    on:click=move |_| { form.step1_custom_mode.set(true); form.step1.set((!form.step1_custom.get_untracked().trim().is_empty()).then(|| ThoughtAnswer { kind: "custom".into(), value: form.step1_custom.get_untracked() })); }>
                    "직접 입력"</button>
            </div>
            {move || form.step1_custom_mode.get().then(|| view! { <input maxlength="80" placeholder="눈에 띈 쟁점을 적어 주세요"
                prop:value=move || form.step1_custom.get()
                on:input=move |event| {
                    let value = event_target_value(&event);
                    form.step1_custom.set(value.clone());
                    form.step1.set(Some(ThoughtAnswer { kind: "custom".into(), value }));
                }/> })}
        </section>
        <section><h3>"2 생각 확장"</h3>
            <div class="thought-buffer-chips">{step2_keywords}{clue.map(|clue| view! { <span class="thought-chip is-selected thought-chip-static">{clue}</span> })}</div>
            <textarea maxlength="500" prop:value=move || form.step2_text.get() on:input=move |event| form.step2_text.set(event_target_value(&event))></textarea>
            <small>{move || format!("{} / 500", form.step2_text.get().chars().count())}</small>
        </section>
        <section><h3>"3 입장 구체화"</h3>
            <div class="thought-buffer-chips">{step3_keywords}{step3_clue.map(|clue| view! { <span class="thought-chip is-selected thought-chip-static">{clue}</span> })}</div>
            <textarea maxlength="500" prop:value=move || form.step3_text.get() on:input=move |event| form.step3_text.set(event_target_value(&event))></textarea>
            <small>{move || format!("{} / 500", form.step3_text.get().chars().count())}</small>
        </section>
        <section><h3>"정리 초안"</h3>
            <textarea maxlength="500" prop:value=move || form.draft.get() on:input=move |event| form.draft.set(event_target_value(&event))></textarea>
            <small>{move || format!("{} / 500", form.draft.get().chars().count())}</small>
        </section>
        <p class="form-error" role="alert">{move || form.error.get()}</p>
        <button type="button" class="prism-button prism-button--primary" disabled=move || form.saving.get() on:click=move |_| on_save.run(())>{move || if form.saving.get() { "처리 중" } else { "저장" }}</button>
    </div> }.into_any()
}

/// The payload a v2 save sends, from the form and the saved record.
pub(super) fn save_payload(issue_id: i64, saved: &ThoughtFlowV2, form: V2Form) -> Result<ThoughtV2Payload, &'static str> {
  let thought_v2 = payload_for(
    saved,
    form.step1.get_untracked(),
    &form.step2_text.get_untracked(),
    &form.step3_text.get_untracked(),
    &form.draft.get_untracked(),
  )?;
  Ok(ThoughtV2Payload { issue_id, thought_v2,
    mode: None, draft_initial: None, draft_final: None, draft_source: None, draft_form: None })
}

#[cfg(test)]
mod tests {
  use {
    super::{MSG_DRAFT_EMPTY, MSG_KEYWORDS, MSG_STEP1, Step1Source, payload_for, step1_chip_options, step1_heading},
    crate::types::{ThoughtAnswer, ThoughtFlowAnswers, ThoughtFlowV2, ThoughtStep2Answer, ThoughtStep3Answer},
  };

  fn choice(value: &str) -> ThoughtAnswer {
    ThoughtAnswer { kind: "choice".into(), value: value.into() }
  }

  fn saved() -> ThoughtFlowV2 {
    ThoughtFlowV2 {
      answers: ThoughtFlowAnswers {
        step1: choice("생활 방식 변화"),
        step2: ThoughtStep2Answer { keywords: vec!["기준".into()], text: "이유".into(), clue: None },
        step3: ThoughtStep3Answer { keywords: vec!["아직 모르겠어요".into()], text: "근거".into(), clue: Some("생각할 단서".into()) },
      },
      draft: "처음 초안이에요.".into(),
    }
  }

  #[test]
  fn step1_heading_shows_the_ai_question_and_falls_back_without_it() {
    let source = Step1Source {
      question: "AI 안경을 이용한 부정행위 문제에서 가장 신경 쓰이는 부분은 무엇인가요?".into(),
      options:  vec!["시험의 공정성".into()],
    };
    assert_eq!(
      step1_heading(Some(&source)),
      "AI 안경을 이용한 부정행위 문제에서 가장 신경 쓰이는 부분은 무엇인가요?"
    );
    assert_eq!(step1_heading(None), "1 쟁점", "no fetched question yet");
    let blank = Step1Source { question: "   ".into(), options: Vec::new() };
    assert_eq!(step1_heading(Some(&blank)), "1 쟁점", "an empty question is unavailable");
  }

  #[test]
  fn step1_options_keep_the_saved_choice_when_the_issue_no_longer_lists_it() {
    let issues = vec!["비용 부담".to_owned(), "일정 변화".to_owned()];
    assert_eq!(
      step1_chip_options(&issues, &choice("생활 방식 변화")),
      vec!["비용 부담".to_owned(), "일정 변화".to_owned(), "생활 방식 변화".to_owned()]
    );
    let custom = ThoughtAnswer { kind: "custom".into(), value: "주차 공간".into() };
    assert_eq!(step1_chip_options(&issues, &custom), issues, "custom answers have no chip");
  }

  #[test]
  fn payload_keeps_saved_keywords_and_clue_and_takes_the_edited_fields() {
    let payload = payload_for(&saved(), Some(choice("비용 부담")), " 수정한 이유 ", "근거", " 새 초안 ").unwrap();
    assert_eq!(payload.answers.step1.value, "비용 부담");
    assert_eq!(payload.answers.step2.keywords, vec!["기준".to_owned()]);
    assert_eq!(payload.answers.step2.text, "수정한 이유");
    assert_eq!(payload.answers.step3.keywords, vec!["아직 모르겠어요".to_owned()]);
    assert_eq!(payload.answers.step3.clue.as_deref(), Some("생각할 단서"));
    assert_eq!(payload.draft, "새 초안");
  }

  #[test]
  fn payload_rejects_an_empty_step1_or_draft_and_a_step_without_input() {
    assert_eq!(payload_for(&saved(), None, "이유", "근거", "초안"), Err(MSG_STEP1));
    assert_eq!(payload_for(&saved(), Some(choice("  ")), "이유", "근거", "초안"), Err(MSG_STEP1));
    assert_eq!(payload_for(&saved(), Some(choice("비용 부담")), "이유", "근거", "  "), Err(MSG_DRAFT_EMPTY));
    let mut without_input = saved();
    without_input.answers.step2.keywords.clear();
    assert_eq!(payload_for(&without_input, Some(choice("비용 부담")), "", "근거", "초안"), Err(MSG_KEYWORDS));
  }
}
