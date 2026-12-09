//! Demo-aligned thought draft forms (public/draft.js ①~⑤). The app picks one
//! of the forms the answers allow, asks the API for that form, and falls back to
//! the same form's template after the 6-second wait. Pure logic; no I/O.
use crate::types::ThoughtFlowAnswers;

pub(crate) const UNSURE: &str = "아직 모르겠어요";
pub(crate) const UNSURE_STEP1: &str = "아직 잘 모르겠어요";

/// ①~⑤ names and rules, copied from the demo web's draft forms.
pub(crate) fn form_rule(form: u8) -> (&'static str, &'static str) {
  match form {
    2 => ("결론 먼저", "해요체, 2문장. 「저는」으로 시작하지 않음. 첫 문장이 곧 주장이고 3단계 키워드를 첫 문장에 넣음. 둘째 문장에 2단계 답을 이유나 조건으로 덧붙임."),
    3 => ("궁금한 점으로 끝내기", "습니다체, 2문장. 첫 문장은 「…는 아직 판단하기 어렵습니다」 흐름. 마지막 문장을 「…는지 궁금합니다」로 끝냄."),
    4 => ("무엇보다 → 그러려면", "해요체, 2문장. 첫 문장에서 2단계 답을 「무엇보다」로 강조. 둘째 문장을 「그러려면」으로 시작해 3단계 키워드 2개 이상을 이음."),
    5 => ("한 문장 요약", "습니다체, 딱 1문장, 80자 안쪽. 짧고 분명하게 핵심 주장만."),
    _ => ("관심 → 생각 → 중요한 점", "습니다체, 2~3문장. 1문장: 「저는 (1단계 쟁점)이 가장 신경 쓰였습니다.」 2문장: 2단계 답을 바탕으로 한 생각. 3문장: 3단계 키워드 중 중요하게 본 점."),
  }
}

pub(crate) fn keywords(answers: &ThoughtFlowAnswers, step: u8) -> Vec<String> {
  let items = if step == 2 { &answers.step2.keywords } else { &answers.step3.keywords };
  items.iter().filter(|item| *item != UNSURE && *item != UNSURE_STEP1).cloned().collect()
}

fn step1_unsure(answers: &ThoughtFlowAnswers) -> bool {
  answers.step1.kind == "choice" && (answers.step1.value == UNSURE_STEP1 || answers.step1.value == UNSURE)
}

/// Forms the answers allow: complete 2·3단계 → ①②④⑤; a middle "모르겠어요" or
/// clue → ①③; one or zero step-3 keywords drops ④.
pub(crate) fn allowed_forms(answers: &ThoughtFlowAnswers) -> Vec<u8> {
  let unsure = step1_unsure(answers)
    || answers.step2.keywords.iter().any(|item| item == UNSURE)
    || answers.step3.keywords.iter().any(|item| item == UNSURE);
  let mut forms: Vec<u8> = if unsure { vec![1, 3] } else { vec![1, 2, 4, 5] };
  let kws = keywords(answers, 3);
  if !unsure && kws.is_empty() && answers.step3.text.trim().is_empty() {
    forms = vec![1, 5];
  }
  if kws.len() <= 1 {
    forms.retain(|form| *form != 4);
  }
  if forms.is_empty() { vec![1] } else { forms }
}

/// Picks a random allowed form, avoiding the form just used by 다시 만들기.
fn random_unit() -> f64 {
  #[cfg(target_arch = "wasm32")]
  { js_sys::Math::random() }
  #[cfg(not(target_arch = "wasm32"))]
  { 0.42 }
}

pub(crate) fn pick_form(answers: &ThoughtFlowAnswers, avoid: Option<u8>) -> u8 {
  let forms = allowed_forms(answers);
  let pool: Vec<u8> = if forms.len() > 1 && avoid.is_some() {
    forms.iter().copied().filter(|form| Some(*form) != avoid).collect()
  } else {
    forms.clone()
  };
  let index = (random_unit() * pool.len() as f64) as usize;
  pool.get(index).copied().unwrap_or(forms[0])
}

// ── 조사 붙이기 (public/draft.js) ─────────────────────────────────
fn last_hangul(word: &str) -> usize {
  let trimmed = word.trim_end_matches(|c: char| c.is_whitespace() || "'\"“”‘’」』)].,!?".contains(c));
  let Some(last) = trimmed.chars().last() else { return 0 };
  let code = last as u32;
  if (0xAC00..=0xD7A3).contains(&code) {
    return ((code - 0xAC00) % 28) as usize;
  }
  if let Some(digit) = last.to_digit(10) {
    return [1, 1, 0, 1, 0, 0, 1, 1, 1, 0][digit as usize];
  }
  0
}

fn josa(word: &str, with_batchim: &str, without: &str) -> String {
  format!("{word}{}", if last_hangul(word) > 0 { with_batchim } else { without })
}

fn quote(value: &str) -> String { format!("‘{value}’") }

fn end_punct(value: &str) -> String {
  if value.ends_with(['.', '!', '?', '。', '！', '？', '…', '"', '”', '\'']) { value.to_owned() } else { format!("{value}.") }
}

/// The form's fallback sentence frame (demo templateDraft). Uses only the
/// user's answers; no issue content is required.
pub(crate) fn template_draft(answers: &ThoughtFlowAnswers, form: u8) -> String {
  let step1 = if step1_unsure(answers) { String::new() } else { answers.step1.value.trim().to_owned() };
  let step2 = keywords(answers, 2).into_iter().find(|item| !item.is_empty())
    .or_else(|| answers.step2.clue.as_ref().map(|clue| clue.trim().to_owned()).filter(|clue| !clue.is_empty()))
    .unwrap_or_else(|| answers.step2.text.trim().to_owned());
  let step3 = keywords(answers, 3);
  let kw = if step3.is_empty() { None } else { Some(step3.iter().map(|item| quote(item)).collect::<Vec<_>>().join(", ")) };
  let want = answers.step3.clue.as_ref().map(|clue| clue.trim().to_owned()).filter(|clue| !clue.is_empty())
    .or_else(|| answers.step2.clue.as_ref().map(|clue| clue.trim().to_owned()).filter(|clue| !clue.is_empty()))
    .or_else(|| step3.first().cloned())
    .or_else(|| (!step2.is_empty()).then(|| step2.clone()));
  let s1 = if !step1.is_empty() { step1 } else if !step2.is_empty() { quote(&step2) } else { "이번 이슈".to_owned() };
  let s2 = if step2.is_empty() { None } else { Some(step2) };
  let mut out: Vec<String> = Vec::new();
  match form {
    2 => {
      let head = step3.first().cloned().or_else(|| s2.clone()).unwrap_or_else(|| s1.clone());
      out.push(if random_unit() < 0.5 {
        format!("{} 가장 중요하다고 생각해요.", josa(&quote(&head), "이", "가"))
      } else {
        format!("{}부터 살펴봐야 한다고 생각해요.", quote(&head))
      });
      if let Some(s2) = s2.as_ref().filter(|s2| **s2 != head) {
        out.push(format!("{} 생각하면 이 점부터 갖춰야 할 것 같아요.", josa(&quote(s2), "을", "를")));
      }
      if step3.len() > 1 {
        out.push(format!("{}도 함께 봤으면 해요.", step3[1..].iter().map(|item| quote(item)).collect::<Vec<_>>().join(", ")));
      }
    },
    3 => {
      out.push(if random_unit() < 0.5 {
        format!("{}에 대해서는 아직 판단하기 어렵습니다.", quote(s2.as_deref().unwrap_or(&s1)))
      } else {
        format!("저는 {}에 대한 생각을 아직 정하지 못했습니다.", quote(&s1))
      });
      if let Some(want) = want.as_ref() {
        out.push(format!("{} 더 알면 판단에 도움이 될지 궁금합니다.", josa(&quote(want), "을", "를")));
      } else {
        out.push("판단하려면 무엇을 더 알아야 하는지 궁금합니다.".into());
      }
    },
    4 => {
      let head = s2.as_deref().unwrap_or(&s1);
      out.push(if random_unit() < 0.5 {
        format!("{}에서는 무엇보다 {} 중요하다고 봐요.", quote(&s1), josa(&quote(head), "이", "가"))
      } else {
        format!("무엇보다 {} 중요하다고 생각해요.", josa(&quote(head), "이", "가"))
      });
      if let Some(kw) = kw.as_ref() {
        out.push(format!("그러려면 {kw} 같은 점을 함께 살펴봐야 할 것 같아요."));
      }
    },
    5 => {
      let head = step3.first().cloned().or_else(|| s2.clone()).unwrap_or_else(|| s1.clone());
      out.push(if head != *s2.as_deref().unwrap_or(&s1) && random_unit() < 0.5 {
        format!("{}에서는 {} 가장 중요하다고 생각합니다.", quote(s2.as_deref().unwrap_or(&s1)), josa(&quote(&head), "이", "가"))
      } else {
        format!("{} 가장 중요하다고 생각합니다.", josa(&quote(&head), "이", "가"))
      });
    },
    _ => {
      out.push(if random_unit() < 0.5 {
        format!("저는 {} 가장 신경 쓰였습니다.", josa(&quote(&s1), "이", "가"))
      } else {
        format!("이번 이슈에서는 {} 가장 마음에 걸렸습니다.", josa(&quote(&s1), "이", "가"))
      });
      if let Some(s2) = s2.as_ref() {
        out.push(format!("그래서 {}에 대해 생각해 봤습니다.", quote(s2)));
      }
      if step3.len() > 1 {
        out.push(format!("특히 {} 같은 점이 중요하다고 봅니다.", kw.unwrap_or_default()));
      } else if let Some(first) = step3.first() {
        out.push(format!("특히 {} 중요하다고 봅니다.", josa(&quote(first), "이", "가")));
      } else if answers.step3.keywords.iter().any(|item| item == UNSURE) {
        out.push("어떤 점을 중요하게 봐야 할지는 아직 모르겠습니다.".into());
      }
    },
  }
  if answers.step1.kind == "custom" && !answers.step1.value.trim().is_empty() {
    out.push(end_punct(answers.step1.value.trim()));
  }
  if !answers.step2.text.trim().is_empty() { out.push(end_punct(answers.step2.text.trim())); }
  if !answers.step3.text.trim().is_empty() { out.push(end_punct(answers.step3.text.trim())); }
  out.join(" ").chars().take(1000).collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::types::{ThoughtAnswer, ThoughtFlowAnswers, ThoughtStep2Answer, ThoughtStep3Answer};

  fn answers() -> ThoughtFlowAnswers {
    ThoughtFlowAnswers {
      step1: ThoughtAnswer { kind: "choice".into(), value: "시험의 공정성".into() },
      step2: ThoughtStep2Answer { keywords: vec!["평가 기준".into()], text: String::new(), clue: None },
      step3: ThoughtStep3Answer { keywords: vec!["설명 능력".into(), "과정".into()], text: String::new(), clue: None },
    }
  }

  #[test]
  fn allowed_forms_follow_the_demo_rules() {
    let mut one = answers();
    one.step3.keywords = vec!["설명 능력".into()];
    assert_eq!(allowed_forms(&one), vec![1, 2, 5]);
    let complete = answers();
    assert_eq!(allowed_forms(&complete), vec![1, 2, 4, 5]);
    let mut unsure = answers();
    unsure.step1 = ThoughtAnswer { kind: "choice".into(), value: UNSURE_STEP1.into() };
    assert_eq!(allowed_forms(&unsure), vec![1, 3]);
  }

  #[test]
  fn templates_are_non_empty_for_every_form() {
    for form in 1..=5 {
      assert!(!template_draft(&answers(), form).trim().is_empty(), "form {form}");
    }
  }

  #[test]
  fn avoid_picks_a_different_form_when_possible() {
    let a = answers();
    for _ in 0..20 {
      assert_ne!(pick_form(&a, Some(1)), 1);
    }
  }
}
