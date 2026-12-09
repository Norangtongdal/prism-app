//! 내 생각 정리 v2 (Figma `M01 내 생각 정리 v2`): a three-step private thought
//! sheet plus a completion step.
//!
//! Step 1 options come from the briefing's `thought_start`, so they need no
//! request. Steps 2 and 3 ask `thought-next` as the user advances. The AI writes
//! the completion draft from the answers (`thought-draft`), the user edits it,
//! and 다듬기 rewrites it at once (DEC-261208-ai-draft-refine). Every AI call has
//! a local fallback, so the sheet never blocks on the network or the provider:
//! when the draft fails, the completion step keeps the skeleton tree and the
//! user's own "왜냐하면" line.
use {
  crate::{
    api,
    types::{
      Article, BoothDraftRequest, BriefingThoughtStartClue, DraftAnswerLine, Issue, Screen, ThoughtAnswer,
      ThoughtAnswerWithClue, ThoughtDraftResponse, ThoughtFlowAnswers, ThoughtFlowV2, ThoughtNextAnswers,
      ThoughtNextRequest, ThoughtNextResponse, ThoughtStep2Answer, ThoughtStep3Answer, ThoughtV2Payload,
    },
  },
  leptos::{prelude::*, task::spawn_local},
  std::sync::Arc,
};

/// Step-2 keyword that means "not sure yet"; it opens the clue choices.
const UNSURE: &str = "아직 모르겠어요";
/// Step-1 choice that means "not sure yet" (prism-api `THOUGHT_STEP1_UNSURE`).
pub(crate) const UNSURE_STEP1: &str = "아직 잘 모르겠어요";
const MAX_KEYWORDS: usize = 3;
const MAX_TEXT: usize = 500;
/// Shown when the first draft could not be written; the skeleton form stays.
#[allow(dead_code)]
const DRAFT_FALLBACK_NOTE: &str =
  "지금은 AI가 초안을 쓰지 못했어요. 고른 답으로 뼈대를 만들었으니 왜냐하면 뒤를 한 줄만 써 주세요.";
/// Shown when 다듬기 could not rewrite the draft; the user's own text stays.
#[allow(dead_code)]
const REFINE_FALLBACK_NOTE: &str = "지금은 AI가 초안을 다시 쓰지 못했어요. 지금 글 그대로 써도 괜찮아요.";
/// Step-1 extra chip and its input, copied from the showcase screen wording.
const STEP1_OTHER_LABEL: &str = crate::booth::content::STAGE1_OTHER;
const STEP1_OTHER_PLACEHOLDER: &str = "떠오른 생각을 자유롭게 적어 주세요.";

/// Step-1 question for cached briefings without `thought_start` (the v1 copy).
const LEGACY_STEP1_QUESTION: &str = "이 이슈에서 가장 중요하게 보는 점은 무엇인가요?";

/// A random 0-based index into the five comment sentence frames, so consecutive
/// hand-offs do not open the comment draft the same way.
#[allow(dead_code)]
fn random_frame_index() -> usize { (js_sys::Math::random() * 5.0) as usize % 5 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IssueLookupTarget {
  Issue(i64),
  Article(i64),
}

fn issue_lookup_target(issue_id: Option<i64>, article_id: Option<i64>) -> Option<IssueLookupTarget> {
  issue_id
    .map(IssueLookupTarget::Issue)
    .or_else(|| article_id.map(IssueLookupTarget::Article))
}

/// Client fallback questions and options, matching the prism-api fallbacks.
fn fallback_step2() -> Options {
  Options {
    question: "선택한 쟁점에서 무엇을 더 생각해 보고 싶나요?".into(),
    keywords: vec!["중요한 영향".into(), "기대되는 점".into(), "걱정되는 점".into()],
    clues: vec!["관련 기술 살펴보기".into(), "현재 기준 알아보기".into(), "다른 사례 찾아보기".into()],
    description: None,
    clue_description: None,
  }
}

fn fallback_step3() -> Options {
  Options {
    // Distinct from the step-2 defaults so step 3 never repeats them (prism-api fallbackThoughtNext).
    question: "그 점을 판단하려면 무엇이 더 필요할까요?".into(),
    keywords: vec!["판단할 기준".into(), "확인하고 싶은 자료".into(), "더 들어볼 목소리".into()],
    clues: vec!["실제 사례와 통계".into(), "당사자들의 이야기".into(), "다른 나라의 사례".into()],
    description: None,
    clue_description: None,
  }
}

/// A step-2 or step-3 question with its three keyword choices (and clues for step 2).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Options {
  question: String,
  keywords: Vec<String>,
  clues:    Vec<String>,
  description:      Option<String>,
  clue_description: Option<String>,
}

impl Options {
  /// `None` when the response does not carry exactly three keywords and clues.
  fn from_response(response: ThoughtNextResponse) -> Option<Self> {
    if response.keywords.len() != MAX_KEYWORDS || response.clues.len() != MAX_KEYWORDS {
      return None;
    }
    Some(Self {
      question: response.question,
      keywords: response.keywords,
      clues:    response.clues,
      description: response.description,
      clue_description: response.clue_description,
    })
  }
}

/// The issue-specific step-1 question and choices, read from the briefing.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Setup {
  issue_id: i64,
  question: String,
  options:  Vec<String>,
  /// Step-1 clues shown under "아직 잘 모르겠어요" (authored flows).
  clues:    Vec<BriefingThoughtStartClue>,
  /// Cached briefing without `thought_start`: the choices are briefing keywords sent as `custom` answers.
  legacy:   bool,
}

fn setup_from(issue: &Issue) -> Setup {
  match issue.briefing.as_ref().and_then(|briefing| briefing.thought_start.clone()) {
    Some(start) => Setup {
      issue_id: issue.id,
      question: start.question,
      options:  start.issues,
      clues:    start.clues,
      legacy:   false,
    },
    None => {
      let briefing = issue.briefing.as_ref();
      Setup {
      issue_id: issue.id,
      question: LEGACY_STEP1_QUESTION.into(),
      options:  briefing
        .map(|data| {
          let mut keywords: Vec<String> = data
            .perspectives
            .iter()
            .map(|item| item.keyword.trim().to_owned())
            .filter(|keyword| !keyword.is_empty())
            .collect();
          keywords.dedup();
          keywords.truncate(4);
          keywords
        })
        .unwrap_or_default(),
      clues:    Vec::new(),
      legacy:   true,
      }
    },
  }
}

/// Keyword toggle for step 3: at most three choices, and "아직 모르겠어요"
/// is exclusive (it clears the other keywords).
fn toggle_keyword(current: &[String], value: &str) -> Vec<String> {
  if value == UNSURE {
    return vec![UNSURE.to_owned()];
  }
  let mut next: Vec<String> = current.iter().filter(|item| item.as_str() != UNSURE).cloned().collect();
  if let Some(index) = next.iter().position(|item| item == value) {
    next.remove(index);
  } else if next.len() < MAX_KEYWORDS {
    next.push(value.to_owned());
  }
  next
}

/// Step-2 keyword pick: one choice at most, like the booth stage-2 card. Tapping
/// the picked keyword clears it and picking another replaces it, so two step-2
/// keywords can never be on at once (DEC-261208-step2-single-keyword). The step-2
/// keyword only selects which step-3 question to ask — prism-api `authoredNext`
/// reads the first match — so a second one would change nothing.
fn pick_one(current: &[String], value: &str) -> Vec<String> {
  match current.iter().position(|item| item == value) {
    Some(_) => Vec::new(),
    None => vec![value.to_owned()],
  }
}

/// Builds the v2 answers. `None` until step 2 and step 3 each hold something
/// (a keyword or text), which is the same rule prism-api enforces. A clue is
/// kept only with the "아직 모르겠어요" keyword.
pub(crate) fn build_answers_with_clues(
  step1: &ThoughtAnswer,
  step2_keywords: &[String],
  step2_text: &str,
  step2_clue: Option<&str>,
  step3_keywords: &[String],
  step3_text: &str,
  step3_clue: Option<&str>,
) -> Option<ThoughtFlowAnswers> {
  let step2_text = step2_text.trim();
  let step3_text = step3_text.trim();
  if step2_keywords.is_empty() && step2_text.is_empty() {
    return None;
  }
  if step3_keywords.is_empty() && step3_text.is_empty() {
    return None;
  }
  let unsure = step2_keywords.iter().any(|item| item == UNSURE);
  Some(ThoughtFlowAnswers {
    step1: step1.clone(),
    step2: ThoughtStep2Answer {
      keywords: step2_keywords.to_vec(),
      text:     step2_text.to_owned(),
      clue:     if unsure { step2_clue.map(str::to_owned) } else { None },
    },
    step3: ThoughtStep3Answer {
      keywords: step3_keywords.to_vec(),
      text:     step3_text.to_owned(),
      clue:     if step3_keywords.iter().any(|item| item == UNSURE) { step3_clue.map(str::to_owned) } else { None },
    },
  })
}

/// The frame sentence built from the chosen answers only (no AI,
/// DEC-261202-own-words-draft). The user's own reason follows "왜냐하면".
#[allow(dead_code)]
pub(crate) fn skeleton(answers: &ThoughtFlowAnswers) -> String {
  let quote = |items: &[&str]| items.iter().map(|item| format!("「{item}」")).collect::<Vec<_>>().join(", ");
  let mut out: Vec<String> = Vec::new();
  let first = answers.step1.value.trim();
  if answers.step1.kind == "choice" && first == UNSURE_STEP1 {
    out.push("저는 아직 무엇이 가장 신경 쓰이는지 정하지 못했어요.".into());
  } else if !first.is_empty() {
    out.push(format!("저는 「{first}」 부분이 가장 신경 쓰였어요."));
  }
  let picked2: Vec<&str> = answers.step2.keywords.iter().map(String::as_str).filter(|item| *item != UNSURE).collect();
  if !picked2.is_empty() {
    out.push(format!("{}부터 생각해 봐야 한다고 봐요.", quote(&picked2)));
  } else if answers.step2.keywords.iter().any(|item| item == UNSURE) {
    match answers.step2.clue.as_deref().filter(|clue| !clue.trim().is_empty()) {
      Some(clue) => out.push(format!("「{clue}」에 대해 더 알고 싶어요.")),
      None => out.push("어떤 쪽이 먼저인지는 아직 모르겠어요.".into()),
    }
  }
  let picked3: Vec<&str> = answers.step3.keywords.iter().map(String::as_str).filter(|item| *item != UNSURE).collect();
  if !picked3.is_empty() {
    out.push(format!("특히 {} 쪽을 중요하게 봐요.", quote(&picked3)));
  } else if answers.step3.keywords.iter().any(|item| item == UNSURE) {
    match answers.step3.clue.as_deref().filter(|clue| !clue.trim().is_empty()) {
      Some(clue) => out.push(format!("판단하려면 「{clue}」부터 살펴보고 싶어요.")),
      None => out.push("어떤 점을 중요하게 볼지는 아직 모르겠어요.".into()),
    }
  }
  out.join(" ")
}

/// Skeleton plus the user's own reason; an empty reason posts the skeleton alone.
#[allow(dead_code)]
pub(crate) fn compose(skeleton: &str, because: &str) -> String {
  let because = because.trim();
  let text = if because.is_empty() {
    skeleton.to_owned()
  } else {
    let ended = if because.ends_with(['.', '!', '?', '…', '요', '다']) { because.to_owned() } else { format!("{because}.") };
    format!("{skeleton}{BECAUSE_JOIN}{ended}").trim().to_owned()
  };
  text.chars().take(MAX_TEXT).collect()
}

#[allow(dead_code)]
const BECAUSE_JOIN: &str = " 왜냐하면 ";

/// Characters left for the user's own line so skeleton + " 왜냐하면 " + line
/// (+ a closing period) fits the 500-character draft without silent cutting.
#[allow(dead_code)]
pub(crate) fn line_budget(skeleton: &str) -> usize {
  MAX_TEXT.saturating_sub(skeleton.chars().count() + BECAUSE_JOIN.chars().count() + 1)
}

#[allow(dead_code)]
pub(crate) fn fit_line(line: &str, budget: usize) -> String { line.chars().take(budget).collect() }

/// Free text the user already typed in steps 2–3 seeds the "왜냐하면" blank.
#[allow(dead_code)]
pub(crate) fn because_prefill(step2_text: &str, step3_text: &str) -> String {
  [step2_text.trim(), step3_text.trim()].into_iter().filter(|text| !text.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The answer lines the draft endpoint reads (`lines`, at most four), plus the
/// user's current draft when 다듬기 rewrites it. Sending the answers as lines
/// keeps every keyword, clue and free-text answer the user gave.
#[allow(dead_code)]
pub(crate) fn draft_lines(answers: &ThoughtFlowAnswers, edited: Option<&str>) -> Vec<DraftAnswerLine> {
  let mut lines = vec![
    DraftAnswerLine { q: "1단계 쟁점".into(), a: answers.step1.value.trim().to_owned() },
    DraftAnswerLine {
      q: "2단계 생각".into(),
      a: step2_summary(&answers.step2.keywords, answers.step2.clue.as_deref(), &answers.step2.text),
    },
    DraftAnswerLine {
      q: "3단계 입장".into(),
      a: step2_summary(&answers.step3.keywords, answers.step3.clue.as_deref(), &answers.step3.text),
    },
  ];
  lines.retain(|line| !line.a.is_empty());
  if let Some(edited) = edited.map(str::trim).filter(|text| !text.is_empty()) {
    lines.push(DraftAnswerLine { q: "지난 초안(내가 고친 글)".into(), a: edited.to_owned() });
  }
  lines
}

/// The draft to show, or `None` when the endpoint answered with its own
/// fallback (budget cap, provider failure, rejected output) and the sheet must
/// keep the text it already has.
#[allow(dead_code)]
pub(crate) fn ai_draft(response: &ThoughtDraftResponse) -> Option<String> {
  let text = response.draft.trim();
  (!response.fallback && !text.is_empty()).then(|| text.chars().take(MAX_TEXT).collect())
}

/// Step-2 answer as sent to the API and as used for the step-3 summary.
fn step2_summary(keywords: &[String], clue: Option<&str>, text: &str) -> String {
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

/// Next-step options, or the local fallback when signed out or the call fails.
async fn next_options(request: ThoughtNextRequest, token: Option<String>, fallback: Options) -> Options {
  let Some(token) = token else { return fallback };
  match api::thought_next(&request, &token).await {
    Ok(response) => Options::from_response(response).unwrap_or(fallback),
    Err(_) => fallback,
  }
}

/// The AI draft for these answers, or `None` when signed out, the call fails,
/// or the server answers with its fallback. `edited` is the user's current
/// draft, sent along so 다듬기 rewrites their own words instead of ignoring them.
#[allow(dead_code)]
async fn request_draft(
  answers: &ThoughtFlowAnswers,
  issue_id: i64,
  edited: Option<&str>,
  token: Option<String>,
) -> Option<String> {
  let token = token?;
  let request = BoothDraftRequest {
    answers: answers.clone(),
    issue_id,
    issue_title: None,
    lines: draft_lines(answers, edited),
    form: None,
  };
  match api::thought_draft(&request, &token).await {
    Ok(response) => ai_draft(&response),
    Err(_) => None,
  }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BufferState {
  Loading,
  Missing,
  Failed(String),
  Ready,
}

/// Which completion step is shown: the AI draft, or the skeleton form used
/// when the draft could not be written (signed out, provider, budget, fallback).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
enum DraftMode {
  Ai,
  Skeleton,
}

/// Every signal the sheet reads or writes. `Copy`, so closures capture it freely.
#[derive(Clone, Copy)]
struct Flow {
  state:             RwSignal<BufferState>,
  setup:             RwSignal<Option<Setup>>,
  /// 1–3 are the question steps; 4 is the completion step.
  step:              RwSignal<u8>,
  step1:             RwSignal<Option<ThoughtAnswer>>,
  step1_custom_mode: RwSignal<bool>,
  step1_custom:      RwSignal<String>,
  step1_clue:        RwSignal<Option<u8>>,
  step1_desc:        RwSignal<Option<String>>,
  step2_clue_desc:   RwSignal<Option<String>>,
  step2_keywords:    RwSignal<Vec<String>>,
  step2_text:        RwSignal<String>,
  step2_clue:        RwSignal<Option<String>>,
  step2_options:     RwSignal<Option<Options>>,
  step3_keywords:    RwSignal<Vec<String>>,
  step3_text:        RwSignal<String>,
  step3_clue:        RwSignal<Option<String>>,
  step3_options:     RwSignal<Option<Options>>,
  /// The completion text: the AI draft the user edits, or the "왜냐하면" line
  /// in the fallback form (the skeleton is derived from the answers).
  draft:             RwSignal<String>,
  draft_initial:     RwSignal<String>,
  draft_source:      RwSignal<Option<String>>,
  draft_form:        RwSignal<Option<u8>>,
  /// True while the form's AI draft is in flight (the 6-second window).
  drafting:          RwSignal<bool>,
  /// The 다듬기 or fallback message under the draft.
  note:              RwSignal<String>,
  /// True while a question or the draft is being prepared; disables the advance buttons.
  loading:           RwSignal<bool>,
  error:             RwSignal<String>,
  /// Bumped on every reset so late responses from a closed sheet are ignored.
  generation:        RwSignal<u64>,
}

impl Flow {
  fn new() -> Self {
    Self {
      state:             RwSignal::new(BufferState::Loading),
      setup:             RwSignal::new(None),
      step:              RwSignal::new(1),
      step1:             RwSignal::new(None),
      step1_custom_mode: RwSignal::new(false),
      step1_custom:      RwSignal::new(String::new()),
      step1_clue:        RwSignal::new(None),
      step1_desc:        RwSignal::new(None),
      step2_clue_desc:   RwSignal::new(None),
      step2_keywords:    RwSignal::new(Vec::new()),
      step2_text:        RwSignal::new(String::new()),
      step2_clue:        RwSignal::new(None),
      step2_options:     RwSignal::new(None),
      step3_keywords:    RwSignal::new(Vec::new()),
      step3_text:        RwSignal::new(String::new()),
      step3_clue:        RwSignal::new(None),
      step3_options:     RwSignal::new(None),
      draft:             RwSignal::new(String::new()),
      draft_initial:     RwSignal::new(String::new()),
      draft_source:      RwSignal::new(None),
      draft_form:        RwSignal::new(None),
      drafting:          RwSignal::new(false),
      note:              RwSignal::new(String::new()),
      loading:           RwSignal::new(false),
      error:             RwSignal::new(String::new()),
      generation:        RwSignal::new(0),
    }
  }

  /// Clears every answer and bumps the generation.
  fn reset(self) {
    self.generation.update(|value| *value = value.wrapping_add(1));
    self.state.set(BufferState::Loading);
    self.setup.set(None);
    self.step.set(1);
    self.step1.set(None);
    self.step1_custom_mode.set(false);
    self.step1_custom.set(String::new());
    self.step1_clue.set(None);
    self.step1_desc.set(None);
    self.step2_clue_desc.set(None);
    self.step2_keywords.set(Vec::new());
    self.step2_text.set(String::new());
    self.step2_clue.set(None);
    self.step2_options.set(None);
    self.step3_keywords.set(Vec::new());
    self.step3_text.set(String::new());
    self.step3_clue.set(None);
    self.step3_options.set(None);
    self.draft.set(String::new());
    self.draft_initial.set(String::new());
    self.draft_source.set(None);
    self.draft_form.set(None);
    self.drafting.set(false);
    self.note.set(String::new());
    self.loading.set(false);
    self.error.set(String::new());
  }

  fn step2_answer(self) -> ThoughtStep2Answer {
    let keywords = self.step2_keywords.get_untracked();
    let unsure = keywords.iter().any(|item| item == UNSURE);
    ThoughtStep2Answer {
      keywords,
      text: self.step2_text.get_untracked().trim().to_owned(),
      clue: if unsure { self.step2_clue.get_untracked() } else { None },
    }
  }

  fn answers(self) -> Option<ThoughtFlowAnswers> {
    let step1 = self.step1.get_untracked()?;
    let step3_keywords = self.step3_keywords.get_untracked();
    let step3_clue = self.step3_clue.get_untracked();
    build_answers_with_clues(
      &step1,
      &self.step2_keywords.get_untracked(),
      &self.step2_text.get_untracked(),
      self.step2_clue.get_untracked().as_deref(),
      &step3_keywords,
      &self.step3_text.get_untracked(),
      step3_clue.as_deref(),
    )
  }

  /// The draft as the user edited it (template or AI); posted as-is.
  fn composed(self) -> Option<String> {
    self.answers()?;
    let text = self.draft.get_untracked().trim().chars().take(MAX_TEXT).collect::<String>();
    (!text.is_empty()).then_some(text)
  }

  fn has_step1_answer(self) -> bool {
    self.step1.with(|answer| answer.as_ref().is_some_and(|answer| !answer.value.trim().is_empty()))
  }

  fn has_step2_input(self) -> bool {
    self.step2_keywords.with(|items| !items.is_empty()) || self.step2_text.with(|text| !text.trim().is_empty())
  }

  fn has_step3_input(self) -> bool {
    self.step3_keywords.with(|items| !items.is_empty()) || self.step3_text.with(|text| !text.trim().is_empty())
  }

  fn answered(self) -> bool {
    self.step1.with(Option::is_some)
      || self.step2_keywords.with(|items| !items.is_empty())
      || self.step2_text.with(|text| !text.trim().is_empty())
      || self.step3_keywords.with(|items| !items.is_empty())
      || self.step3_text.with(|text| !text.trim().is_empty())
  }
}

#[component]
pub fn ThoughtBuffer(
  open: RwSignal<bool>,
  token: RwSignal<Option<String>>,
  selected: RwSignal<Option<Article>>,
  selected_issue: RwSignal<Option<i64>>,
  screen: RwSignal<Screen>,
  comment_draft: RwSignal<Option<String>>,
  saved_notice: RwSignal<bool>,
  thought_saved: RwSignal<Option<i64>>,
) -> impl IntoView {
  let flow = Flow::new();
  let retry = RwSignal::new(0_u32);

  #[cfg(debug_assertions)]
  let fixture = crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::thought_buffer_fixture);
  #[cfg(debug_assertions)]
  let has_fixture = fixture.is_some();
  #[cfg(not(debug_assertions))]
  let has_fixture = false;

  #[cfg(debug_assertions)]
  if let Some(fixture) = fixture {
    apply_fixture(flow, fixture, open, saved_notice);
  }

  if !has_fixture {
    let shared_issues = super::issue_share::SharedIssueFeed::from_context();
    Effect::new(move |_| {
      if !open.get() {
        return;
      }
      let _ = retry.get();
      flow.reset();
      let run = flow.generation.get_untracked();
      let issue_id = selected_issue.get();
      let article_id = selected.get().map(|article| article.id);
      let Some(target) = issue_lookup_target(issue_id, article_id) else {
        flow.state.set(BufferState::Missing);
        return;
      };
      let auth = token.get_untracked();
      spawn_local(async move {
        let result = match target {
          IssueLookupTarget::Issue(issue_id) => api::fetch_issue(issue_id, auth.as_deref())
            .await
            .map(|issue| (issue.id == issue_id).then_some(issue)),
          IssueLookupTarget::Article(article_id) => {
            super::issue_share::issues_for_article(shared_issues, article_id, auth.as_deref())
              .await
              .map(|issues| {
                issues
                  .into_iter()
                  .find(|issue| issue.articles.iter().any(|article| article.id == article_id))
              })
          },
        };
        match result {
          Ok(Some(issue)) => {
            if flow.generation.get_untracked() != run {
              return;
            }
            flow.setup.set(Some(setup_from(&issue)));
            flow.state.set(BufferState::Ready);
          },
          Ok(None) => {
            if flow.generation.get_untracked() == run {
              flow.state.set(BufferState::Missing);
            }
          },
          Err(message) if flow.generation.get_untracked() == run => flow.state.set(BufferState::Failed(message)),
          _ => {},
        }
      });
    });
  }

  // 건너뛰기: save mode=skipped (the operator funnel counts it) and go to the
  // comment input without reopening the sheet.
  let skip = Callback::new(move |()| {
    if let (Some(setup), Some(auth)) = (flow.setup.get_untracked(), token.get_untracked()) {
      spawn_local(async move {
        if api::skip_thought(setup.issue_id, &auth).await.is_err() {
          leptos::logging::warn!("skipped thought was not stored");
        }
      });
    }
    crate::events::log(Screen::Briefing, "skip", "");
    flow.step1.set(None);
    flow.step1_custom_mode.set(false);
    open.set(false);
    screen.set(Screen::Comments);
  });

  // Advance to step 2: the step-1 answer is known, so the question is asked live.
  let go_two = Callback::new(move |()| {
    let Some(setup) = flow.setup.get_untracked() else { return };
    let Some(step1) = flow.step1.get_untracked() else { return };
    flow.step.set(2);
    flow.step2_options.set(None);
    flow.loading.set(true);
    flow.error.set(String::new());
    let run = flow.generation.get_untracked();
    let auth = token.get_untracked();
    let step1_clue = if step1.value == UNSURE_STEP1 { flow.step1_clue.get_untracked() } else { None };
    crate::events::log(Screen::Briefing, "s1", format!("{}{}", step1.value, step1_clue.map_or_else(String::new, |clue| format!(":단서{clue}"))));
    let request = ThoughtNextRequest {
      issue_id: setup.issue_id,
      step:     2,
      answers:  ThoughtNextAnswers {
        step1: ThoughtAnswerWithClue { kind: step1.kind.clone(), value: step1.value.clone(), clue: step1_clue },
        step2: None,
      },
    };
    spawn_local(async move {
      let options = next_options(request, auth, fallback_step2()).await;
      if flow.generation.get_untracked() == run {
        if flow.step1_desc.get_untracked().is_none() {
          flow.step1_desc.set(options.description.clone());
        }
        flow.step2_options.set(Some(options));
        flow.loading.set(false);
      }
    });
  });

  // Advance to step 3 with the step-2 answers.
  let go_three = Callback::new(move |()| {
    let Some(setup) = flow.setup.get_untracked() else { return };
    let Some(step1) = flow.step1.get_untracked() else { return };
    flow.step.set(3);
    let picked = flow.step2_keywords.get_untracked().join(",");
    crate::events::log(Screen::Briefing, "s2", picked);
    flow.step3_options.set(None);
    flow.loading.set(true);
    flow.error.set(String::new());
    let run = flow.generation.get_untracked();
    let auth = token.get_untracked();
    let request = ThoughtNextRequest {
      issue_id: setup.issue_id,
      step:     3,
      answers:  ThoughtNextAnswers {
        step1: ThoughtAnswerWithClue::from(&step1),
        step2: Some(flow.step2_answer()),
      },
    };
    spawn_local(async move {
      let options = next_options(request, auth, fallback_step3()).await;
      if flow.generation.get_untracked() == run {
        flow.step2_clue_desc.set(options.clue_description.clone());
        flow.step3_options.set(Some(options));
        flow.loading.set(false);
      }
    });
  });

  // 정리 보기 / 다시 만들기: pick an allowed form, show that form's template at
  // once, and let the AI replace it within the 6-second window. A late answer
  // after the window never overwrites the template the user already saw.
  let generate = Callback::new(move |avoid: Option<u8>| {
    let Some(setup) = flow.setup.get_untracked() else { return };
    let Some(answers) = flow.answers() else { return };
    crate::events::log(Screen::Briefing, "s3", flow.step3_keywords.get_untracked().join(","));
    let form = crate::thought_forms::pick_form(&answers, avoid);
    let template = crate::thought_forms::template_draft(&answers, form);
    flow.step.set(4);
    flow.draft.set(template.clone());
    flow.draft_initial.set(template.clone());
    flow.draft_source.set(Some("template".into()));
    flow.draft_form.set(Some(form));
    crate::events::log(Screen::Briefing, "draft", format!("template:{form}"));
    flow.drafting.set(true);
    flow.note.set(String::new());
    flow.error.set(String::new());
    let run = flow.generation.get_untracked();
    let auth = token.get_untracked();
    let drafting = flow.drafting;
    let generation = flow.generation;
    if let Some(window) = web_sys::window() {
      let timeout = wasm_bindgen::closure::Closure::once(move || {
        if generation.get_untracked() == run { drafting.set(false); }
      });
      let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
        wasm_bindgen::JsCast::unchecked_ref(timeout.as_ref()), 6000);
      timeout.forget();
    }
    spawn_local(async move {
      let Some(auth) = auth else {
        if flow.generation.get_untracked() == run { flow.drafting.set(false); }
        return;
      };
      let request = BoothDraftRequest {
        answers: answers.clone(),
        issue_id: setup.issue_id,
        issue_title: None,
        lines: draft_lines(&answers, None),
        form: Some(form),
      };
      match api::thought_draft(&request, &auth).await {
        Ok(response) if !response.fallback && !response.draft.trim().is_empty() => {
          if flow.generation.get_untracked() != run { return; }
          // Only replace the untouched template and only inside the 6s window.
          if flow.drafting.get_untracked() && flow.draft.get_untracked() == template {
            let text: String = response.draft.trim().chars().take(MAX_TEXT).collect();
            flow.draft.set(text.clone());
            flow.draft_initial.set(text);
            flow.draft_source.set(Some("ai".into()));
            if let Some(form) = response.form { flow.draft_form.set(Some(form)); }
            crate::events::log(Screen::Briefing, "draft", format!("ai:{}", flow.draft_form.get_untracked().unwrap_or(form)));
          }
          flow.drafting.set(false);
        },
        _ => {
          if flow.generation.get_untracked() == run { flow.drafting.set(false); }
        },
      }
    });
  });

  // Save the record with the chosen mode and draft provenance, then continue to
  // the comment step (comment_draft) or the opinion map (private).
  let save = move |mode: &'static str| {
    let Some(setup) = flow.setup.get_untracked() else { return };
    let Some(auth) = token.get_untracked() else {
      flow.error.set("지금은 기록을 저장할 수 없어요. 잠시 뒤 다시 시도해 주세요.".into());
      return;
    };
    let Some(answers) = flow.answers() else { return };
    let Some(draft) = flow.composed() else { return };
    let payload = ThoughtV2Payload {
      issue_id:      setup.issue_id,
      thought_v2:    ThoughtFlowV2 { answers, draft: draft.clone() },
      mode:          Some(mode.to_owned()),
      draft_initial: Some(flow.draft_initial.get_untracked().trim().to_owned()),
      draft_final:   Some(draft.clone()),
      draft_source:  flow.draft_source.get_untracked(),
      draft_form:    flow.draft_form.get_untracked(),
    };
    flow.loading.set(true);
    flow.error.set(String::new());
    let run = flow.generation.get_untracked();
    spawn_local(async move {
      match api::create_thought_v2(&payload, &auth).await {
        Ok(_) => {
          flow.loading.set(false);
          thought_saved.set(Some(setup.issue_id));
          crate::events::log(Screen::Briefing, "mode", mode);
          if mode == "comment_draft" {
            // The draft is handed over as-is (no sentence frame).
            comment_draft.set(Some(draft));
            open.set(false);
            screen.set(Screen::Comments);
          } else {
            open.set(false);
            screen.set(Screen::OpinionMap);
          }
        },
        Err(message) => {
          if flow.generation.get_untracked() == run {
            flow.loading.set(false);
            flow.error.set(message);
          }
        },
      }
    });
  };
  let hand_off = Callback::new(move |()| save("comment_draft"));
  let save_private = Callback::new(move |()| save("private"));

  let make_draft = Callback::new(move |()| generate.run(None));

  // Spec 4-8 / 9-3: closing with an answer asks before discarding it; an empty sheet closes at once.
  let leave_confirm = RwSignal::new(false);
  let request_close = Callback::new(move |()| {
    if flow.answered() {
      leave_confirm.set(true);
    } else {
      open.set(false);
    }
  });

  view! {
      {move || if open.get() {
          view! { <div class="thought-buffer-overlay" role="presentation" on:click=move |_| request_close.run(())>
              <section class="thought-buffer-sheet" role="dialog" aria-modal="true" aria-label="내 생각 정리" on:click=|event| event.stop_propagation()>
                  <div class="thought-buffer-handle" aria-hidden="true"></div>
                  <header class="thought-buffer-header">
                      <h2><img class="thought-buffer-mark" src="public/brand/icons/lightbulb.svg" alt=""/>"내 생각 정리"</h2>
                      <button type="button" aria-label="닫기" on:click=move |_| request_close.run(())>"×"</button>
                  </header>
                  {move || match flow.state.get() {
                      BufferState::Loading => view! { <p class="thought-buffer-status" role="status">"이슈를 불러오는 중…"</p> }.into_any(),
                      BufferState::Missing => view! { <div class="thought-buffer-status" role="alert"><p>"연결된 이슈를 찾을 수 없어요."</p><button type="button" on:click=move |_| open.set(false)>"닫기"</button></div> }.into_any(),
                      BufferState::Failed(message) => view! { <div class="thought-buffer-status" role="alert"><p>{message}</p><button type="button" on:click=move |_| retry.update(|value| *value = value.wrapping_add(1))>"다시 시도"</button><button type="button" on:click=move |_| open.set(false)>"닫기"</button></div> }.into_any(),
                      BufferState::Ready => match flow.setup.get() {
                          None => ().into_any(),
                          Some(setup) => view! { <>
                              {
                                  let step = flow.step;
                                  view! { <div class="thought-buffer-pager">
                                      <div>
                                          <span class:active=move || { step.get() >= 1 }></span>
                                          <span class:active=move || { step.get() >= 2 }></span>
                                          <span class:active=move || { step.get() >= 3 }></span>
                                      </div>
                                      <span class="thought-buffer-count">{move || match step.get() { 4 => "완료".to_owned(), current => format!("{current}/3") }}</span>
                                  </div> }
                              }
                              {move || match flow.step.get() {
                                  1 => step_one(flow, setup.clone(), go_two, skip).into_any(),
                                  2 => step_two(flow, go_three).into_any(),
                                  3 => step_three(flow, make_draft).into_any(),
                                  _ => step_complete(flow, hand_off, save_private, generate).into_any(),
                              }}
                          </> }.into_any(),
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

/// One selectable chip. `selected` and `on_pick` are shared closures so the
/// chip can read the flow state while the click handler writes it.
fn chip(label: String, selected: Arc<dyn Fn() -> bool + Send + Sync>, on_pick: Arc<dyn Fn() + Send + Sync>, custom: bool) -> AnyView {
  let class_state = selected.clone();
  let pressed_state = selected.clone();
  let icon_state = selected;
  let base = if custom { "thought-chip is-custom" } else { "thought-chip" };
  view! { <button type="button"
      class=move || if class_state() { format!("{base} is-selected") } else { base.to_owned() }
      aria-pressed=move || pressed_state().to_string()
      on:click=move |_| on_pick()>
      {move || icon_state().then(|| view! { <img class="thought-chip-check" src="public/brand/icons/check.svg" alt=""/> })}
      {label}</button> }
  .into_any()
}

fn private_note() -> impl IntoView {
  view! { <p class="thought-buffer-private"><img src="public/brand/icons/lock-keyhole.svg" alt=""/>"답변은 나만 볼 수 있어요"</p> }
}

fn step_one(flow: Flow, setup: Setup, next: Callback<()>, skip: Callback<()>) -> AnyView {
  let legacy = setup.legacy;
  let chips = setup
    .options
    .clone()
    .into_iter()
    .map(|label| {
      let check = label.clone();
      let pick = label.clone();
      let value = label;
      let kind = if legacy { "custom" } else { "choice" };
      let selected: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || {
        !flow.step1_custom_mode.get() && flow.step1.with(|answer| answer.as_ref().is_some_and(|picked| picked.value == check))
      });
      let on_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        flow.step1.set(Some(ThoughtAnswer { kind: kind.into(), value: pick.clone() }));
        flow.step1_custom_mode.set(false);
        flow.step1_clue.set(None);
        flow.step1_desc.set(None);
      });
      chip(value, selected, on_pick, false)
    })
    .collect_view();
  let unsure_selected: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || {
    !flow.step1_custom_mode.get() && flow.step1.with(|answer| answer.as_ref().is_some_and(|picked| picked.value == UNSURE_STEP1))
  });
  let unsure_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
    flow.step1.set(Some(ThoughtAnswer { kind: "choice".into(), value: UNSURE_STEP1.into() }));
    flow.step1_custom_mode.set(false);
  });
  let custom_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
    flow.step1_custom_mode.set(true);
    flow.step1_clue.set(None);
    flow.step1_desc.set(None);
    let typed = flow.step1_custom.get_untracked();
    flow.step1.set((!typed.trim().is_empty()).then(|| ThoughtAnswer { kind: "custom".into(), value: typed }));
  });
  view! { <div class="thought-buffer-body">
      <section class="thought-buffer-step">
          <h3>{setup.question.clone()}</h3>
          <p class="thought-buffer-hint">"기사에서 눈에 띈 쟁점 하나를 골라 주세요. 정답은 없어요."</p>
          <div class="thought-buffer-chips">
              {chips}
              {chip(UNSURE_STEP1.into(), unsure_selected, unsure_pick, false)}
              <button type="button" class=move || if flow.step1_custom_mode.get() { "thought-chip is-custom is-selected" } else { "thought-chip is-custom" }
                  aria-pressed=move || flow.step1_custom_mode.get().to_string()
                  on:click=move |_| custom_pick()>
                  <img class="thought-chip-plus" src="public/brand/icons/plus.svg" alt=""/>{STEP1_OTHER_LABEL}</button>
          </div>
          {move || flow.step1_custom_mode.get().then(|| view! { <input type="text" maxlength="80" placeholder=STEP1_OTHER_PLACEHOLDER
              prop:value=move || flow.step1_custom.get()
              on:input=move |event| {
                  let value = event_target_value(&event);
                  flow.step1_custom.set(value.clone());
                  flow.step1.set(Some(ThoughtAnswer { kind: "custom".into(), value }));
              }/> })}
          {move || {
              let unsure = flow.step1.with(|answer| answer.as_ref().is_some_and(|picked| picked.value == UNSURE_STEP1));
              (unsure && !setup.clues.is_empty()).then(|| {
                  let clues = setup.clues.clone();
                  view! { <div class="thought-buffer-clues">
                      <h4>"어떤 내용을 조금 더 살펴볼까요?"</h4>
                      <div class="thought-buffer-chips">{clues.into_iter().enumerate().map(|(index, clue)| {
                          let selected: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || flow.step1_clue.get() == Some(index as u8));
                          let label = clue.label.clone();
                          let desc = clue.desc.clone();
                          let on_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
                              let already = flow.step1_clue.get_untracked() == Some(index as u8);
                              flow.step1_clue.set(if already { None } else { Some(index as u8) });
                              flow.step1_desc.set(if already { None } else { desc.clone() });
                          });
                          chip(label, selected, on_pick, false)
                      }).collect_view()}</div>
                  </div> }
              })
          }}
          {private_note()}
          {move || (!flow.error.get().is_empty()).then(|| view! { <p class="form-error" role="alert">{flow.error.get()}</p> })}
      </section>
      </div>
      <footer class="thought-buffer-footer">
          <button type="button" class="text-button" on:click=move |_| skip.run(())>"건너뛰기"</button>
          <button type="button" class="prism-button prism-button--primary"
              disabled=move || !flow.has_step1_answer() || flow.loading.get()
              on:click=move |_| next.run(())>"다음"</button>
      </footer>
  }
  .into_any()
}

fn step_two(flow: Flow, next: Callback<()>) -> AnyView {
  let chosen_value = move || flow.step1.with(|answer| answer.as_ref().map(|picked| picked.value.clone()).unwrap_or_default());
  let keyword_chips = move || {
    flow.step2_options.get().map(|options| {
      options
        .keywords
        .into_iter()
        .map(|keyword| {
          let check = keyword.clone();
          let pick = keyword.clone();
          let selected: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || flow.step2_keywords.with(|items| items.contains(&check)));
          let on_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            let next_keywords = pick_one(&flow.step2_keywords.get_untracked(), &pick);
            if !next_keywords.iter().any(|item| item == UNSURE) {
              flow.step2_clue.set(None);
            }
            flow.step2_keywords.set(next_keywords);
          });
          chip(keyword, selected, on_pick, false)
        })
        .collect_view()
    })
  };
  let unsure_selected: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || flow.step2_keywords.with(|items| items.iter().any(|item| item == UNSURE)));
  let unsure_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
    let next_keywords = pick_one(&flow.step2_keywords.get_untracked(), UNSURE);
    if !next_keywords.iter().any(|item| item == UNSURE) {
      flow.step2_clue.set(None);
    }
    flow.step2_keywords.set(next_keywords);
  });
  let clue_section = move || {
    flow.step2_keywords.with(|items| items.iter().any(|item| item == UNSURE)).then(|| {
      let clues = flow.step2_options.get().map(|options| options.clues).unwrap_or_default();
      view! { <div class="thought-buffer-clues">
          <h4>"생각할 단서를 골라 볼까요?"</h4>
          <p class="thought-buffer-hint">"더 알고 싶은 정보를 고르면, 다음 질문이 그 방향으로 이어져요."</p>
          <div class="thought-buffer-chips">{clues.into_iter().map(|clue| {
              let check = clue.clone();
              let pick = clue.clone();
              let selected: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || flow.step2_clue.with(|picked| picked.as_deref() == Some(check.as_str())));
              let on_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
                let already = flow.step2_clue.get_untracked().as_deref() == Some(pick.as_str());
                flow.step2_clue.set(if already { None } else { Some(pick.clone()) });
                flow.step2_clue_desc.set(None);
              });
              chip(clue, selected, on_pick, false)
          }).collect_view()}</div>
      </div> }
    })
  };
  view! { <div class="thought-buffer-body">
      <section class="thought-buffer-step">
          <div class="thought-buffer-context"><span>"내가 고른 쟁점"</span><strong>{chosen_value}</strong>
              {move || flow.step1_desc.get().map(|desc| view! { <p class="thought-buffer-quote">{desc}</p> })}</div>
          {move || match flow.step2_options.get() {
              Some(options) => view! { <h3>{options.question}</h3> }.into_any(),
              None => view! { <h3 class="thought-buffer-pending" role="status">"다음 질문 준비 중…"</h3> }.into_any(),
          }}
          <p class="thought-buffer-hint">"키워드만 골라도, 글만 써도, 둘 다 해도 괜찮아요."</p>
          <h4>"키워드"<small>"선택"</small></h4>
          <div class="thought-buffer-chips">
              {keyword_chips}
              {chip(UNSURE.into(), unsure_selected, unsure_pick, false)}
          </div>
          {clue_section}
          <label class="thought-buffer-field">
              <span>"내 생각 "<small>"자유 입력"</small></span>
              <textarea maxlength="500" placeholder="떠오르는 생각을 자유롭게 적어 주세요. 키워드를 고르지 않아도 괜찮아요."
                  prop:value=move || flow.step2_text.get()
                  on:input=move |event| flow.step2_text.set(event_target_value(&event))></textarea>
              <small class="thought-buffer-count-text">{move || format!("{} / 500", flow.step2_text.get().chars().count())}</small>
          </label>
          {private_note()}
          {move || (!flow.error.get().is_empty()).then(|| view! { <p class="form-error" role="alert">{flow.error.get()}</p> })}
      </section>
      </div>
      <footer class="thought-buffer-footer">
          <button type="button" class="prism-button prism-button--secondary" on:click=move |_| flow.step.set(1)>"이전"</button>
          <button type="button" class="prism-button prism-button--primary"
              disabled=move || !flow.has_step2_input() || flow.loading.get()
              on:click=move |_| next.run(())>{move || if flow.loading.get() { "다음 질문 준비 중…" } else { "다음" }}</button>
      </footer>
  }
  .into_any()
}

fn step_three(flow: Flow, next: Callback<()>) -> AnyView {
  let context = move || {
    flow.step2_keywords.with(|items| {
      let clue = flow.step2_clue.get();
      step2_summary(items, clue.as_deref(), "")
    })
  };
  let quoted = move || flow.step2_text.get().trim().to_owned();
  let keyword_chips = move || {
    flow.step3_options.get().map(|options| {
      options
        .keywords
        .into_iter()
        .map(|keyword| {
          let check = keyword.clone();
          let pick = keyword.clone();
          let selected: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || flow.step3_keywords.with(|items| items.contains(&check)));
          let on_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            let next_keywords = toggle_keyword(&flow.step3_keywords.get_untracked(), &pick);
            if !next_keywords.iter().any(|item| item == UNSURE) {
              flow.step3_clue.set(None);
            }
            flow.step3_keywords.set(next_keywords);
          });
          chip(keyword, selected, on_pick, false)
        })
        .collect_view()
    })
  };
  let unsure_selected: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || flow.step3_keywords.with(|items| items.iter().any(|item| item == UNSURE)));
  let unsure_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
    flow.step3_keywords.set(toggle_keyword(&flow.step3_keywords.get_untracked(), UNSURE));
  });
  let clue_section = move || {
    flow.step3_keywords.with(|items| items.iter().any(|item| item == UNSURE)).then(|| {
      let clues = flow.step3_options.get().map(|options| options.clues).unwrap_or_default();
      view! { <div class="thought-buffer-clues">
          <h4>"생각할 단서를 골라 볼까요?"</h4>
          <p class="thought-buffer-hint">"더 알고 싶은 정보를 고르면, 다음 질문이 그 방향으로 이어져요."</p>
          <div class="thought-buffer-chips">{clues.into_iter().map(|clue| {
              let check = clue.clone();
              let pick = clue.clone();
              let selected: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || flow.step3_clue.with(|picked| picked.as_deref() == Some(check.as_str())));
              let on_pick: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
                let already = flow.step3_clue.get_untracked().as_deref() == Some(pick.as_str());
                flow.step3_clue.set(if already { None } else { Some(pick.clone()) });
              });
              chip(clue, selected, on_pick, false)
          }).collect_view()}</div>
      </div> }
    })
  };
  view! { <div class="thought-buffer-body">
      <section class="thought-buffer-step">
          <div class="thought-buffer-context">
              <span>"앞선 답변"</span>
              <strong>{move || format!("{} → {}", flow.step1.with(|answer| answer.as_ref().map(|picked| picked.value.clone()).unwrap_or_default()), context())}</strong>
              {move || flow.step1_desc.get().map(|desc| view! { <p class="thought-buffer-quote">{desc}</p> })}
              {move || flow.step2_clue_desc.get().map(|desc| view! { <p class="thought-buffer-quote">{desc}</p> })}
              {move || (!quoted().is_empty()).then(|| view! { <p class="thought-buffer-quote">{format!("“{}”", quoted())}</p> })}
          </div>
          {move || match flow.step3_options.get() {
              Some(options) => view! { <h3>{options.question}</h3> }.into_any(),
              None => view! { <h3 class="thought-buffer-pending" role="status">"다음 질문 준비 중…"</h3> }.into_any(),
          }}
          <p class="thought-buffer-hint">"앞에서 쓴 답을 바탕으로 한 걸음 더 구체화해 봐요."</p>
          <h4>"키워드"<small>"선택"</small></h4>
          <div class="thought-buffer-chips">{keyword_chips}{chip(UNSURE.into(), unsure_selected, unsure_pick, false)}</div>
          {clue_section}
          <label class="thought-buffer-field">
              <span>"내 생각 "<small>"자유 입력"</small></span>
              <textarea maxlength="500" placeholder="떠오르는 생각을 자유롭게 적어 주세요. 키워드를 고르지 않아도 괜찮아요."
                  prop:value=move || flow.step3_text.get()
                  on:input=move |event| flow.step3_text.set(event_target_value(&event))></textarea>
              <small class="thought-buffer-count-text">{move || format!("{} / 500", flow.step3_text.get().chars().count())}</small>
          </label>
          {private_note()}
          {move || (!flow.error.get().is_empty()).then(|| view! { <p class="form-error" role="alert">{flow.error.get()}</p> })}
      </section>
      </div>
      <footer class="thought-buffer-footer">
          <button type="button" class="prism-button prism-button--secondary" on:click=move |_| flow.step.set(2)>"이전"</button>
          <button type="button" class="prism-button prism-button--primary"
              disabled=move || !flow.has_step3_input() || flow.loading.get()
              on:click=move |_| next.run(())>{move || if flow.loading.get() { "초안 만드는 중…" } else { "정리 보기" }}</button>
      </footer>
  }
  .into_any()
}

fn step_complete(flow: Flow, hand_off: Callback<()>, save_private: Callback<()>, generate: Callback<Option<u8>>) -> AnyView {
  let trail_one = move || flow.step1.with(|answer| answer.as_ref().map(|picked| picked.value.clone()).unwrap_or_default());
  let trail_two = move || {
    let clue = flow.step2_clue.get();
    step2_summary(&flow.step2_keywords.get(), clue.as_deref(), &flow.step2_text.get())
  };
  let trail_three = move || {
    let text = flow.step3_text.get();
    let keywords = flow.step3_keywords.get();
    let clue = flow.step3_clue.get();
    step2_summary(&keywords, clue.as_deref(), &text)
  };
  let empty = move || flow.draft.with(|text| text.trim().is_empty());
  let form_name = move || flow.draft_form.get().map(|form| crate::thought_forms::form_rule(form).0).unwrap_or("정리 초안");
  let again = Callback::new(move |()| {
    let avoid = flow.draft_form.get_untracked();
    generate.run(avoid);
  });
  view! { <div class="thought-buffer-body">
      <section class="thought-buffer-step thought-buffer-complete">
          <h3>"내 생각 정리 초안"</h3>
          <p class="thought-buffer-hint">"내가 답한 내용만 이어 붙였어요. 자유롭게 고친 뒤 쓸 곳을 골라 주세요."</p>
          <ol class="thought-buffer-trail">
              <li><span>"1 쟁점"</span><strong>{trail_one}</strong></li>
              <li><span>"2 생각 확장"</span><strong>{trail_two}</strong></li>
              <li><span>"3 입장 구체화"</span><strong>{trail_three}</strong></li>
          </ol>
          <div class="thought-buffer-form-row">
              <span class="thought-buffer-form-label">{move || format!("양식 · {}", form_name())}</span>
              <button type="button" class="text-button" disabled=move || flow.drafting.get()
                  on:click=move |_| again.run(())>{move || if flow.drafting.get() { "초안 만드는 중…" } else { "다시 만들기" }}</button>
          </div>
          <label class="thought-buffer-field thought-own-field">
              <span>"정리 초안"<small>"눌러서 수정"</small></span>
              <textarea maxlength="1000" placeholder="정리 초안" prop:value=move || flow.draft.get()
                  on:input=move |event| flow.draft.set(event_target_value(&event))></textarea>
              <small class="thought-buffer-count-text">{move || format!("{} / 1000", flow.draft.get().chars().count())}</small>
          </label>
          {move || (flow.drafting.get()).then(|| view! { <p class="thought-buffer-hint" role="status">"AI 초안을 만드는 중이에요. 지금 보이는 문장틀로도 쓸 수 있어요."</p> })}
          {private_note_public()}
          {move || (!flow.error.get().is_empty()).then(|| view! { <p class="form-error" role="alert">{flow.error.get()}</p> })}
      </section>
      </div>
      <footer class="thought-buffer-footer thought-buffer-footer-stack">
          <button type="button" class="prism-button prism-button--primary"
              disabled=move || empty() || flow.loading.get()
              on:click=move |_| hand_off.run(())>"이 정리로 댓글 초안 쓰기"</button>
          <button type="button" class="prism-button prism-button--secondary"
              disabled=move || empty() || flow.loading.get()
              on:click=move |_| save_private.run(())>"비공개로 저장하고 다음으로"</button>
      </footer>
  }
  .into_any()
}

fn private_note_public() -> impl IntoView {
  view! { <p class="thought-buffer-private"><img src="public/brand/icons/lock-keyhole.svg" alt=""/>"게시 여부는 내가 직접 정해요"</p> }
}

/// Debug frames (Figma 01–06) load fixed content without the network.
#[cfg(debug_assertions)]
fn apply_fixture(
  flow: Flow,
  fixture: crate::debug::ThoughtBufferFixture,
  open: RwSignal<bool>,
  saved_notice: RwSignal<bool>,
) {
  use crate::debug::ThoughtBufferFixture as F;
  let issues = ["시험의 공정성", "지식 시험의 의미", "부정행위 감시 확대", "기술 접근성 격차"];
  flow.setup.set(Some(Setup {
    issue_id: 1,
    question: "AI 안경을 이용한 부정행위 문제에서 가장 신경 쓰이는 부분은 무엇인가요?".into(),
    options:  issues.iter().map(|item| (*item).to_owned()).collect(),
    clues:    Vec::new(),
    legacy:   false,
  }));
  flow.state.set(BufferState::Ready);
  let step1 = ThoughtAnswer { kind: "choice".into(), value: "지식 시험의 의미".into() };
  let step2_options = Options {
    question: "AI가 정답을 쉽게 찾아줄 수 있다면, 앞으로 시험에서는 무엇을 중요하게 평가해야 한다고 생각하나요?".into(),
    keywords: vec!["사고 과정".into(), "지식 활용".into(), "기초 지식".into()],
    clues:    vec!["AI 안경으로 할 수 있는 일".into(), "지금의 시험 감독 방식".into(), "다른 시험의 평가 방식".into()],
    description: None,
    clue_description: None,
  };
  let step3_options = Options {
    question: "답을 설명하는 과정이 중요하다고 보셨네요. 그렇다면 학생들은 어떤 능력을 키워야 할까요?".into(),
    keywords: vec!["정보 검증".into(), "근거 설명".into(), "문제 정의".into()],
    clues:    vec!["공정성 기준".into(), "실행 가능성".into(), "남은 우려".into()],
    description: None,
    clue_description: None,
  };
  match fixture {
    F::Step1 => {
      flow.step1.set(Some(step1));
    },
    F::Step2Empty => {
      flow.step1.set(Some(step1));
      flow.step.set(2);
      flow.step2_options.set(Some(step2_options));
    },
    F::Step2 => {
      flow.step1.set(Some(step1));
      flow.step.set(2);
      flow.step2_options.set(Some(step2_options));
      flow.step2_keywords.set(vec!["사고 과정".into()]);
      flow.step2_text.set("정답을 맞혔는지뿐 아니라, 왜 그 답을 골랐는지 설명하는 과정을 평가해야 할 것 같아요.".into());
    },
    F::Step2Unsure => {
      flow.step1.set(Some(step1));
      flow.step.set(2);
      flow.step2_options.set(Some(step2_options));
      flow.step2_keywords.set(vec![UNSURE.into()]);
      flow.step2_clue.set(Some("지금의 시험 감독 방식".into()));
    },
    F::Step3 | F::Saved => {
      flow.step1.set(Some(step1));
      flow.step.set(3);
      flow.step2_keywords.set(vec!["사고 과정".into()]);
      flow.step2_text.set("정답을 맞혔는지뿐 아니라, 왜 그 답을 골랐는지 설명하는 과정을 평가해야 할 것 같아요.".into());
      flow.step3_options.set(Some(step3_options));
      flow.step3_keywords.set(vec!["근거 설명".into()]);
      flow.step3_text.set("정보가 맞는지 판단하고, 자기 말로 근거를 설명하는 능력이요.".into());
      if fixture == F::Saved {
        open.set(false);
        saved_notice.set(true);
      }
    },
    F::Complete => {
      flow.step1.set(Some(step1));
      flow.step.set(4);
      flow.step2_keywords.set(vec!["사고 과정".into()]);
      flow.step2_text.set("정답을 맞혔는지뿐 아니라, 왜 그 답을 골랐는지 설명하는 과정을 평가해야 할 것 같아요.".into());
      flow.step3_keywords.set(vec!["근거 설명".into()]);
      flow.step3_text.set("정보가 맞는지 판단하고, 자기 말로 근거를 설명하는 능력이요.".into());
      flow.draft_source.set(Some("ai".into()));
      flow.draft_form.set(Some(1));
      flow.draft_initial.set("저는 지식 시험의 의미가 달라져야 한다고 봅니다.".into());
      flow.draft.set(
        "저는 지식 시험의 의미가 달라져야 한다고 봅니다. 정답만 외우기보다 왜 그 답을 골랐는지 설명하는 과정을 평가해야 한다고 생각합니다."
          .into(),
      );
    },
    F::FromComment => {
      flow.step1.set(Some(step1));
      flow.step.set(4);
      flow.draft_source.set(Some("template".into()));
      flow.draft_form.set(Some(1));
      flow.draft.set("저는 이동 편의가 중요하다고 생각해요.".into());
    },
  }
}

#[cfg(test)]
mod tests {
  use {
    super::{
      MAX_KEYWORDS, MAX_TEXT, UNSURE, UNSURE_STEP1, IssueLookupTarget, ai_draft, build_answers_with_clues,
      because_prefill, compose, draft_lines, fit_line, line_budget, pick_one, skeleton, issue_lookup_target,
      step2_summary, toggle_keyword,
    },
    crate::types::{ThoughtAnswer, ThoughtDraftResponse},
  };

  fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
  }

  #[test]
  fn issue_id_lookup_takes_precedence_over_article_lookup() {
    assert_eq!(issue_lookup_target(Some(8171), None), Some(IssueLookupTarget::Issue(8171)));
    assert_eq!(issue_lookup_target(Some(8171), Some(42)), Some(IssueLookupTarget::Issue(8171)));
    assert_eq!(issue_lookup_target(None, Some(42)), Some(IssueLookupTarget::Article(42)));
    assert_eq!(issue_lookup_target(None, None), None);
  }

  #[test]
  fn step2_picks_one_keyword_at_a_time() {
    // The user's report (2026-12-08): step 2 let two keyword chips be on at once.
    assert_eq!(pick_one(&[], "사고 과정"), strings(&["사고 과정"]));
    assert_eq!(pick_one(&strings(&["사고 과정"]), "지식 활용"), strings(&["지식 활용"]), "a new pick replaces the old one");
    assert_eq!(pick_one(&strings(&["사고 과정"]), "사고 과정"), Vec::<String>::new(), "the same pick toggles off");
    assert_eq!(pick_one(&strings(&["사고 과정"]), UNSURE), strings(&[UNSURE]));
    assert_eq!(pick_one(&strings(&[UNSURE]), "사고 과정"), strings(&["사고 과정"]));
    assert_eq!(pick_one(&strings(&[UNSURE]), UNSURE), Vec::<String>::new());
    // Whatever the path, step 2 never holds two keywords.
    for next in [pick_one(&strings(&["a"]), "b"), pick_one(&strings(&[UNSURE]), "b"), pick_one(&[], "b")] {
      assert!(next.len() <= 1);
    }
  }

  #[test]
  fn keyword_toggle_adds_removes_caps_and_makes_unsure_exclusive() {
    assert_eq!(toggle_keyword(&[], "사고 과정"), strings(&["사고 과정"]));
    assert_eq!(toggle_keyword(&strings(&["사고 과정"]), "사고 과정"), Vec::<String>::new());
    let full = strings(&["a", "b", "c"]);
    assert_eq!(toggle_keyword(&full, "d"), full, "a fourth keyword is ignored");
    assert_eq!(toggle_keyword(&strings(&["a", "b"]), "c").len(), MAX_KEYWORDS);
    assert_eq!(toggle_keyword(&strings(&["a", "b"]), UNSURE), strings(&[UNSURE]));
    assert_eq!(toggle_keyword(&strings(&[UNSURE]), "a"), strings(&["a"]));
  }

  #[test]
  fn answers_need_step2_and_step3_input_and_keep_clue_only_with_unsure() {
    let step1 = ThoughtAnswer { kind: "choice".into(), value: "지식 시험의 의미".into() };
    assert!(build_answers_with_clues(&step1, &[], "", None, &strings(&["근거"]), "", None).is_none(), "step 2 empty");
    assert!(build_answers_with_clues(&step1, &strings(&["사고 과정"]), "", None, &[], "", None).is_none(), "step 3 empty");
    let plain = build_answers_with_clues(&step1, &strings(&["사고 과정"]), " 이유 ", Some("단서"), &strings(&["근거"]), "", None).unwrap();
    assert_eq!(plain.step2.text, "이유");
    assert_eq!(plain.step2.clue, None, "clue is dropped without the unsure keyword");
    let unsure = build_answers_with_clues(&step1, &strings(&[UNSURE]), "", Some("단서"), &strings(&[UNSURE]), "정리", Some("더 알고 싶은 정보")).unwrap();
    assert_eq!(unsure.step2.clue.as_deref(), Some("단서"));
    assert_eq!(unsure.step3.text, "정리");
    assert_eq!(unsure.step3.clue.as_deref(), Some("더 알고 싶은 정보"));
  }

  #[test]
  fn skeleton_uses_only_the_chosen_answers() {
    let step1 = ThoughtAnswer { kind: "choice".into(), value: "시험의 공정성".into() };
    let answers = build_answers_with_clues(&step1, &strings(&["평가 기준"]), "과정도 봐야 해요", None, &strings(&["설명 능력", "과제 평가"]), "", None).unwrap();
    assert_eq!(
      skeleton(&answers),
      "저는 「시험의 공정성」 부분이 가장 신경 쓰였어요. 「평가 기준」부터 생각해 봐야 한다고 봐요. 특히 「설명 능력」, 「과제 평가」 쪽을 중요하게 봐요."
    );
    // The typed text is the user's own words, so it never enters the skeleton.
    assert!(!skeleton(&answers).contains("과정도"));
    let unsure = ThoughtAnswer { kind: "choice".into(), value: UNSURE_STEP1.into() };
    let answers = build_answers_with_clues(&unsure, &strings(&[UNSURE]), "", Some("다른 사례 찾아보기"), &strings(&[UNSURE]), "", None).unwrap();
    assert_eq!(
      skeleton(&answers),
      "저는 아직 무엇이 가장 신경 쓰이는지 정하지 못했어요. 「다른 사례 찾아보기」에 대해 더 알고 싶어요. 어떤 점을 중요하게 볼지는 아직 모르겠어요."
    );
  }

  #[test]
  fn compose_adds_the_users_reason_or_posts_the_skeleton_alone() {
    assert_eq!(compose("저는 A가 신경 쓰였어요.", ""), "저는 A가 신경 쓰였어요.");
    assert_eq!(compose("저는 A가 신경 쓰였어요.", " 친구가 겪었어서 "), "저는 A가 신경 쓰였어요. 왜냐하면 친구가 겪었어서.");
    assert_eq!(compose("저는 A가 신경 쓰였어요.", "공정해야 해요"), "저는 A가 신경 쓰였어요. 왜냐하면 공정해야 해요");
    assert_eq!(compose(&"가".repeat(400), &"나".repeat(300)).chars().count(), 500);
    assert_eq!(because_prefill(" 과정도 봐야 해요 ", ""), "과정도 봐야 해요");
    assert_eq!(because_prefill("하나", "둘"), "하나 둘");
  }

  #[test]
  fn the_users_line_is_capped_so_nothing_is_cut_silently() {
    let frame = "가".repeat(300);
    let budget = line_budget(&frame);
    let line = fit_line(&"나".repeat(400), budget);
    let posted = compose(&frame, &line);
    assert!(posted.chars().count() <= MAX_TEXT);
    assert!(posted.ends_with(&format!("{line}.")), "the whole line is kept");
  }

  #[test]
  fn draft_lines_carry_every_answer_and_the_edited_draft() {
    let step1 = ThoughtAnswer { kind: "choice".into(), value: "지식 시험의 의미".into() };
    let answers = build_answers_with_clues(&step1, &strings(&["사고 과정"]), " 이유 ", None, &strings(&["근거 설명"]), "", None).unwrap();
    let lines = draft_lines(&answers, None);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0].a, "지식 시험의 의미");
    assert_eq!(lines[1].a, "사고 과정 · 이유");
    assert_eq!(lines[2].a, "근거 설명");
    // 다듬기 sends the user's current draft as the fourth line, which is the
    // endpoint's maximum (prism-api `validateThoughtDraftRequest`).
    let refined = draft_lines(&answers, Some(" 내가 고친 초안 "));
    assert_eq!(refined.len(), 4);
    assert_eq!(refined[3].a, "내가 고친 초안");
    assert!(refined[3].q.contains("초안"));
    assert_eq!(draft_lines(&answers, Some("   ")).len(), 3, "a blank edit adds no line");
  }

  #[test]
  fn ai_draft_keeps_the_text_only_when_the_endpoint_really_wrote_it() {
    let real = ThoughtDraftResponse { draft: "  저는 시험이 공정해야 한다고 봅니다.  ".into(), fallback: false, source: None, form: None };
    assert_eq!(ai_draft(&real).as_deref(), Some("저는 시험이 공정해야 한다고 봅니다."));
    let fallback = ThoughtDraftResponse { draft: "저는 답을 이어 붙인 글입니다.".into(), fallback: true, source: None, form: None };
    assert_eq!(ai_draft(&fallback), None, "a fallback draft keeps the sheet's own text");
    let blank = ThoughtDraftResponse { draft: "   ".into(), fallback: false, source: None, form: None };
    assert_eq!(ai_draft(&blank), None);
    let long = ThoughtDraftResponse { draft: "가".repeat(MAX_TEXT + 100), fallback: false, source: None, form: None };
    assert_eq!(ai_draft(&long).map(|text| text.chars().count()), Some(MAX_TEXT));
  }

  #[test]
  fn step2_summary_joins_keywords_clue_and_text() {
    assert_eq!(step2_summary(&strings(&["사고 과정"]), None, " 이유 "), "사고 과정 · 이유");
    assert_eq!(step2_summary(&strings(&[UNSURE]), Some("단서"), ""), format!("{UNSURE} · 단서"));
  }
}
