//! Pure booth logic: the fixed 내 생각 정리 route, its display strings and the
//! fallback sentence frame, the mapping onto the API's v2 thought answers, and
//! the 의견 지도 bubble layout. No I/O here.
use {
  super::content::{self, OptionClue, PathOption, ThoughtPath},
  crate::types::{ThoughtAnswer, ThoughtFlowAnswers, ThoughtStep2Answer, ThoughtStep3Answer},
  serde::{Deserialize, Serialize},
};

/// The API's unsure keyword; it must stand alone and is the only keyword a clue may follow.
const API_UNSURE: &str = "아직 모르겠어요";
const MAX_STEP1: usize = 80;
const MAX_DRAFT: usize = 500;

/// Answers as the sheet collects them (persisted per device).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Answers {
  pub s1_key:      Option<char>,
  pub s1_clue:     Option<usize>,
  pub s1_text:     String,
  pub s2_index:    Option<usize>,
  pub s2_clue:     Option<usize>,
  pub s2_text:     String,
  pub s3_keywords: Vec<String>,
  pub s3_unknown:  bool,
  pub s3_clue:     Option<usize>,
  pub s3_text:     String,
}

pub struct Resolved {
  pub path:          char,
  pub s1_label:      Option<&'static str>,
  pub s1_clue_label: Option<&'static str>,
  pub s1_clue_desc:  Option<&'static str>,
  pub s1_text:       String,
  pub p:             &'static ThoughtPath,
  pub s2_index:      Option<usize>,
  pub s2_effective:  Option<usize>,
  pub s2_label:      Option<&'static str>,
  pub clue_label:    Option<&'static str>,
  pub clue_desc:     Option<&'static str>,
  pub s2_text:       String,
  pub s3_question:   Option<&'static str>,
  pub s3_options:    &'static [&'static str],
  pub s3_keywords:   Vec<String>,
  pub s3_unknown:    bool,
  pub s3_clue_label: Option<&'static str>,
  pub s3_text:       String,
}

fn clean(value: &str) -> String { value.split_whitespace().collect::<Vec<_>>().join(" ") }

fn end_punct(value: &str) -> String {
  if value.ends_with(['.', '!', '?', '。', '！', '？', '…', '"', '”', '\'']) { value.to_owned() } else { format!("{value}.") }
}

fn truncate(value: &str, max: usize) -> String { value.chars().take(max).collect() }

/// Path routing: 1단계 choice, or its clue under '아직 잘 모르겠어요', or free text only (path E).
pub fn resolve(a: &Answers) -> Option<Resolved> {
  let s1_text = clean(&a.s1_text);
  let s1_key = a.s1_key.filter(|key| content::path(*key).is_some());
  let s1_clue = (s1_key == Some('E')).then(|| a.s1_clue.and_then(|i| content::STAGE1_CLUES.get(i))).flatten();
  let path = s1_clue.map(|clue| clue.path).or(s1_key).or((!s1_text.is_empty()).then_some('E'))?;
  let p = content::path(path)?;
  let s2_text = clean(&a.s2_text);
  let s2_index = a.s2_index.filter(|i| *i < p.options.len());
  let s2_effective = s2_index.or((!s2_text.is_empty()).then_some(p.options.len() - 1));
  let s2_opt: Option<&'static PathOption> = s2_effective.map(|i| &p.options[i]);
  let clue: Option<&'static OptionClue> = s2_index.and_then(|i| a.s2_clue.and_then(|c| p.options[i].clues.get(c)));
  let (s3_question, s3_options): (Option<&'static str>, &'static [&'static str]) = match (clue, s2_opt) {
    (Some(clue), _) => (Some(clue.q3), &clue.keywords),
    (None, Some(opt)) => (Some(opt.q3), &opt.keywords),
    _ => (None, &[]),
  };
  let s3_unknown = a.s3_unknown && s3_question.is_some();
  let s3_keywords = if s3_unknown {
    Vec::new()
  } else {
    a.s3_keywords.iter().filter(|k| s3_options.contains(&k.as_str())).cloned().collect()
  };
  let s3_clue_label = s3_unknown.then(|| a.s3_clue.and_then(|i| content::STAGE3_CLUES.get(i).copied())).flatten();
  Some(Resolved {
    path,
    s1_label: s1_key.and_then(|key| content::STAGE1_OPTIONS.iter().find(|o| o.key == key)).map(|o| o.label),
    s1_clue_label: s1_clue.map(|c| c.label),
    s1_clue_desc: s1_clue.map(|c| c.desc),
    s1_text,
    p,
    s2_index,
    s2_effective,
    s2_label: s2_index.map(|i| p.options[i].label),
    clue_label: clue.map(|c| c.label),
    clue_desc: clue.map(|c| c.desc),
    s2_text,
    s3_question,
    s3_options,
    s3_keywords,
    s3_unknown,
    s3_clue_label,
    s3_text: clean(&a.s3_text),
  })
}

pub fn s1_display(r: Option<&Resolved>, s1_text: &str) -> String {
  let Some(r) = r else {
    let text = clean(s1_text);
    return if text.is_empty() { String::new() } else { format!("“{text}”") };
  };
  match (r.s1_label, r.s1_clue_label) {
    (Some(label), Some(clue)) => format!("{label} · {clue}"),
    (Some(label), None) => label.to_owned(),
    _ if !r.s1_text.is_empty() => format!("“{}”", r.s1_text),
    _ => String::new(),
  }
}

pub fn s2_display(r: &Resolved) -> String {
  match (r.s2_label, r.clue_label) {
    (Some(label), Some(clue)) => format!("{label} · {clue}"),
    (Some(label), None) => label.to_owned(),
    _ if !r.s2_text.is_empty() => format!("“{}”", r.s2_text),
    _ => String::new(),
  }
}

pub fn s3_display(r: &Resolved) -> String {
  let mut parts = Vec::new();
  if r.s3_unknown {
    parts.push(r.s3_clue_label.map_or_else(|| content::STAGE3_UNKNOWN.to_owned(), |clue| format!("{} · {clue}", content::STAGE3_UNKNOWN)));
  } else if !r.s3_keywords.is_empty() {
    parts.push(r.s3_keywords.join(", "));
  }
  if !r.s3_text.is_empty() {
    parts.push(format!("“{}”", r.s3_text));
  }
  parts.join(" · ")
}

pub fn draft_lines(r: &Resolved) -> Vec<crate::types::DraftAnswerLine> {
  use crate::types::DraftAnswerLine;
  let line = |q: &str, label: &str, clue: Option<&str>, text: &str| {
    let mut parts = Vec::new();
    if !label.is_empty() { parts.push(label.to_owned()); }
    if let Some(c) = clue { parts.push(format!("더 알고 싶은 정보: {c}")); }
    if !text.is_empty() { parts.push(format!("직접 입력: \"{text}\"")); }
    DraftAnswerLine { q: q.to_owned(), a: parts.join(" / ") }
  };
  let mut lines = vec![
    line(content::STAGE1_QUESTION, r.s1_label.unwrap_or_default(), r.s1_clue_label, &r.s1_text),
    line(r.p.question, r.s2_label.unwrap_or_default(), None, &r.s2_text),
  ];
  if let Some(c) = r.clue_label {
    lines.push(line(&format!("{} (더 알고 싶은 정보)", content::CLUE_TITLE), c, None, ""));
  }
  if let Some(q) = r.s3_question {
    let choice = if r.s3_unknown { API_UNSURE.to_owned() } else { r.s3_keywords.join(", ") };
    lines.push(line(q, &choice, r.s3_clue_label, &r.s3_text));
  }
  lines.retain(|line| !line.a.is_empty());
  lines
}

/// 예비 문장틀 ①~⑤: the draft used when the AI draft is late or fails.
pub fn template_draft(a: &Answers) -> String {
  let Some(r) = resolve(a) else { return String::new() };
  let last = r.p.options.len() - 1;
  let unknown2 = r.s2_effective == Some(last) || r.s2_index.is_none();
  let kw = r.s3_keywords.join(", ");
  let s2 = r.s2_label.unwrap_or_default();
  let mut out: Vec<String> = Vec::new();
  if let Some(s1_clue) = r.s1_clue_label {
    out.push("저는 이번 이슈에서 무엇이 가장 신경 쓰이는지 아직 정하지 못했습니다.".into());
    out.push(format!("다만 '{s1_clue}'에 대해 더 알고 싶습니다."));
    if !unknown2 {
      out.push(format!("그중에서도 '{s2}'에 대해 생각해 봤습니다."));
      if !kw.is_empty() { out.push(format!("특히 중요하게 본 점은 {kw}입니다.")); }
    } else {
      if let Some(clue) = r.clue_label { out.push(format!("특히 '{clue}'에 대해 더 알아보고 싶습니다.")); }
      if !kw.is_empty() { out.push(format!("판단하기 전에 더 알고 싶은 점은 {kw}입니다.")); }
    }
  } else if r.path != 'E' {
    out.push(format!("이번 이슈에서 제가 가장 신경 쓰인 부분은 '{}'입니다.", r.s1_label.unwrap_or_default()));
    if !unknown2 {
      out.push(format!("그래서 '{s2}'에 대해 생각해 봤습니다."));
      if !kw.is_empty() { out.push(format!("특히 중요하게 본 점은 {kw}입니다.")); }
    } else {
      out.push("다만 어떤 대응이 필요할지는 아직 정하지 못했습니다.".into());
      if let Some(clue) = r.clue_label { out.push(format!("그래서 '{clue}'에 대해 더 알아보고 싶습니다.")); }
      if !kw.is_empty() { out.push(format!("판단하기 전에 더 알고 싶은 점은 {kw}입니다.")); }
    }
  } else {
    if a.s1_key == Some('E') {
      out.push("저는 아직 이번 사건에 대한 입장을 정하기 어렵습니다.".into());
    } else {
      out.push(format!("이번 이슈를 보며 저는 이런 생각이 들었습니다. \"{}\"", r.s1_text));
    }
    if !unknown2 {
      out.push(format!("그래서 '{s2}'에 대해 더 알아보고 싶습니다."));
      if !kw.is_empty() { out.push(format!("특히 확인하고 싶은 점은 {kw}입니다.")); }
    } else {
      out.push("무엇이 궁금한지도 아직 잘 모르겠습니다.".into());
      if let Some(clue) = r.clue_label { out.push(format!("우선 '{clue}'부터 해 보고 싶습니다.")); }
      if !kw.is_empty() { out.push(format!("지금은 {kw} 쪽이 도움이 될 것 같습니다.")); }
    }
  }
  if r.s3_unknown {
    out.push("어떤 점을 중요하게 봐야 할지는 아직 모르겠습니다.".into());
    if let Some(clue) = r.s3_clue_label { out.push(format!("판단하려면 '{clue}'에 대해 더 살펴보고 싶습니다.")); }
  }
  if !r.s1_text.is_empty() && a.s1_key.is_some() { out.push(end_punct(&r.s1_text)); }
  if !r.s2_text.is_empty() { out.push(end_punct(&r.s2_text)); }
  if !r.s3_text.is_empty() { out.push(end_punct(&r.s3_text)); }
  truncate(&out.join(" "), MAX_DRAFT)
}

/// Maps the booth answers onto the API's v2 thought contract (`thought_v2`):
/// step 1 is free text (booth labels are not the issue's AI step-1 options),
/// a 2단계 '모르겠어요' row becomes the API unsure keyword so its clue may follow.
pub fn api_answers(a: &Answers) -> Option<ThoughtFlowAnswers> {
  let r = resolve(a)?;
  let step1 = truncate(&s1_display(Some(&r), &a.s1_text).replace(['“', '”'], ""), MAX_STEP1);
  let last = r.p.options.len() - 1;
  let (keywords2, clue2) = match r.s2_index {
    Some(i) if i == last => (vec![API_UNSURE.to_owned()], r.clue_label.map(str::to_owned)),
    Some(i) => (vec![r.p.options[i].label.to_owned()], None),
    None => (Vec::new(), None),
  };
  let (keywords3, clue3) = if r.s3_unknown {
    (vec![API_UNSURE.to_owned()], r.s3_clue_label.map(str::to_owned))
  } else {
    (r.s3_keywords.iter().take(3).cloned().collect(), None)
  };
  let step2 = ThoughtStep2Answer { keywords: keywords2, text: truncate(&r.s2_text, MAX_DRAFT), clue: clue2 };
  let step3 = ThoughtStep3Answer { keywords: keywords3, text: truncate(&r.s3_text, MAX_DRAFT), clue: clue3 };
  if step1.trim().is_empty()
    || (step2.keywords.is_empty() && step2.text.is_empty())
    || (step3.keywords.is_empty() && step3.text.is_empty())
  {
    return None;
  }
  Some(ThoughtFlowAnswers { step1: ThoughtAnswer { kind: "custom".into(), value: step1 }, step2, step3 })
}

// ── 의견 지도 bubble layout ───────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bubble {
  pub d: f64,
  pub x: f64,
  pub y: f64,
}

pub const CENTER_D: f64 = 84.0;

pub fn bubble_size(share: f64) -> f64 { (72.0 + 3.12 * (share - 8.0)).clamp(72.0, 150.0) }

/// Places the biggest bubbles in the corners around a fixed center bubble and
/// pushes overlaps apart, shrinking until nothing overlaps.
pub fn layout_bubbles(shares: &[f64], w: f64, h: f64) -> Vec<Bubble> {
  let (cx, cy) = (w / 2.0, h / 2.0);
  let base: Vec<f64> = shares.iter().map(|s| bubble_size(*s)).collect();
  let area = base.iter().map(|d| d * d).sum::<f64>() + CENTER_D * CENTER_D;
  let max_area = w * h * 0.45;
  let mut scale = if area > max_area { (max_area / area).sqrt() } else { 1.0 };
  const SLOTS: [(f64, f64); 6] = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, 1.0), (0.0, -1.0)];
  for _ in 0..8 {
    let mut nodes: Vec<Bubble> = base
      .iter()
      .enumerate()
      .map(|(i, d)| {
        let d = (d * scale).max(60.0);
        let (sx, sy) = SLOTS[i % SLOTS.len()];
        Bubble { d, x: cx + sx * (w / 2.0 - d / 2.0 - 6.0) * 0.9, y: cy + sy * (h / 2.0 - d / 2.0 - 6.0) * 0.9 }
      })
      .collect();
    let center = Bubble { d: CENTER_D, x: cx, y: cy };
    for _ in 0..400 {
      for i in 0..=nodes.len() {
        for j in (i + 1)..=nodes.len() {
          let a = if i == 0 { center } else { nodes[i - 1] };
          let b = nodes[j - 1];
          let (mut dx, mut dy) = (b.x - a.x, b.y - a.y);
          let mut dist = dx.hypot(dy);
          if dist < 0.01 { dx = 0.7; dy = 0.7; dist = 1.0; }
          let min = a.d / 2.0 + b.d / 2.0 + 8.0;
          if dist < min {
            let push = min - dist;
            dx /= dist;
            dy /= dist;
            if i == 0 {
              nodes[j - 1].x += dx * push;
              nodes[j - 1].y += dy * push;
            } else {
              nodes[i - 1].x -= dx * push / 2.0;
              nodes[i - 1].y -= dy * push / 2.0;
              nodes[j - 1].x += dx * push / 2.0;
              nodes[j - 1].y += dy * push / 2.0;
            }
          }
        }
      }
      for n in &mut nodes {
        n.x = n.x.clamp(n.d / 2.0 + 2.0, (w - n.d / 2.0 - 2.0).max(n.d / 2.0 + 2.0));
        n.y = n.y.clamp(n.d / 2.0 + 2.0, (h - n.d / 2.0 - 2.0).max(n.d / 2.0 + 2.0));
      }
    }
    let all: Vec<Bubble> = std::iter::once(center).chain(nodes.iter().copied()).collect();
    let mut worst = 0.0_f64;
    for i in 0..all.len() {
      for j in (i + 1)..all.len() {
        let (a, b) = (all[i], all[j]);
        worst = worst.max(a.d / 2.0 + b.d / 2.0 + 4.0 - (b.x - a.x).hypot(b.y - a.y));
      }
    }
    if worst <= 0.0 {
      return nodes;
    }
    scale *= 0.92;
  }
  shares
    .iter()
    .enumerate()
    .map(|(i, _)| Bubble { d: 60.0, x: 40.0 + (i % 4) as f64 * 90.0, y: 40.0 + (i / 4) as f64 * 300.0 })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  fn answers() -> Answers { Answers::default() }

  #[test]
  fn routes_by_choice_clue_or_free_text() {
    assert!(resolve(&answers()).is_none());
    let mut a = answers();
    a.s1_key = Some('B');
    assert_eq!(resolve(&a).unwrap().path, 'B');
    a.s1_key = Some('E');
    a.s1_clue = Some(2);
    let r = resolve(&a).unwrap();
    assert_eq!(r.path, 'C');
    assert_eq!(s1_display(Some(&r), ""), "아직 잘 모르겠어요 · 의심받는 합격자들의 상황");
    let mut free = answers();
    free.s1_text = "  감독이   문제 ".into();
    let r = resolve(&free).unwrap();
    assert_eq!(r.path, 'E');
    assert_eq!(s1_display(Some(&r), &free.s1_text), "“감독이 문제”");
  }

  #[test]
  fn draft_lines_omit_unanswered_questions_in_partial_flows() {
    let mut a = answers();
    a.s1_text = "공정성이 중요해요".into();
    let lines = draft_lines(&resolve(&a).unwrap());
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].a, "직접 입력: \"공정성이 중요해요\"");
    a.s2_index = Some(0);
    let lines = draft_lines(&resolve(&a).unwrap());
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|line| !line.a.is_empty()));
  }

  #[test]
  fn stage3_follows_the_option_or_its_clue() {
    let mut a = answers();
    a.s1_key = Some('A');
    a.s2_index = Some(3);
    let r = resolve(&a).unwrap();
    assert_eq!(r.s3_question, Some("무엇을 더 알면 필요한 대응을 판단할 수 있을까요?"));
    a.s2_clue = Some(1);
    let r = resolve(&a).unwrap();
    assert_eq!(r.s3_options, &["합격·불합격이 바뀐 사례", "점수 분포의 변화", "응시자들이 느낀 불안"]);
    assert_eq!(s2_display(&r), "아직 모르겠어요 · 다른 응시자의 피해");
    a.s1_text = "공정성이 중요해요".into();
    a.s3_keywords = vec!["점수 분포의 변화".into()];
    let lines = draft_lines(&resolve(&a).unwrap());
    assert_eq!(lines[0].q, content::STAGE1_QUESTION);
    assert!(lines[0].a.ends_with("직접 입력: \"공정성이 중요해요\""));
    assert_eq!(lines[1].q, r.p.question);
    assert_eq!(lines[2].a, "다른 응시자의 피해");
    assert_eq!(Some(lines[3].q.as_str()), r.s3_question);
    // Keywords outside the current options are dropped.
    a.s3_keywords = vec!["점수 분포의 변화".into(), "의심 사례부터".into()];
    assert_eq!(resolve(&a).unwrap().s3_keywords, vec!["점수 분포의 변화".to_owned()]);
  }

  #[test]
  fn template_draft_matches_the_booth_frames() {
    let mut a = answers();
    a.s1_key = Some('B');
    a.s2_index = Some(1);
    a.s3_keywords = vec!["실제 적발 효과".into(), "촬영 범위와 영상 관리".into()];
    a.s3_text = "영상 보관 기간도 정해야 해요".into();
    assert_eq!(
      template_draft(&a),
      "이번 이슈에서 제가 가장 신경 쓰인 부분은 '기존 감독으로 부정행위를 막지 못한 점'입니다. 그래서 '시험 중 감독 강화'에 대해 생각해 봤습니다. 특히 중요하게 본 점은 실제 적발 효과, 촬영 범위와 영상 관리입니다. 영상 보관 기간도 정해야 해요."
    );
    let mut e = answers();
    e.s1_key = Some('E');
    e.s2_index = Some(3);
    e.s2_clue = Some(2);
    e.s3_unknown = true;
    e.s3_clue = Some(0);
    assert_eq!(
      template_draft(&e),
      "저는 아직 이번 사건에 대한 입장을 정하기 어렵습니다. 무엇이 궁금한지도 아직 잘 모르겠습니다. 우선 '판단을 잠시 보류하기'부터 해 보고 싶습니다. 어떤 점을 중요하게 봐야 할지는 아직 모르겠습니다. 판단하려면 '실제 사례와 통계'에 대해 더 살펴보고 싶습니다."
    );
  }

  #[test]
  fn api_answers_fit_the_v2_contract() {
    let mut a = answers();
    a.s1_key = Some('D');
    a.s2_index = Some(3);
    a.s2_clue = Some(0);
    a.s3_unknown = true;
    a.s3_clue = Some(1);
    let mapped = api_answers(&a).unwrap();
    assert_eq!(mapped.step1.kind, "custom");
    assert_eq!(mapped.step1.value, "AI 시대에 시험이 평가해야 할 능력");
    assert_eq!(mapped.step2.keywords, vec!["아직 모르겠어요".to_owned()]);
    assert_eq!(mapped.step2.clue.as_deref(), Some("실제 업무에 필요한 능력"));
    assert_eq!(mapped.step3.keywords, vec!["아직 모르겠어요".to_owned()]);
    assert_eq!(mapped.step3.clue.as_deref(), Some("당사자들의 이야기"));

    let mut plain = answers();
    plain.s1_key = Some('A');
    plain.s2_index = Some(0);
    plain.s3_keywords = vec!["의심 사례부터".into()];
    let mapped = api_answers(&plain).unwrap();
    assert_eq!(mapped.step2.keywords, vec!["부정행위가 얼마나 있었는지 확인하기".to_owned()]);
    assert_eq!(mapped.step2.clue, None);
    // Step 3 needs a keyword or text.
    plain.s3_keywords.clear();
    assert!(api_answers(&plain).is_none());
  }

  #[test]
  fn every_label_sent_as_a_keyword_fits_the_api_limit() {
    for key in ['A', 'B', 'C', 'D', 'E'] {
      let p = content::path(key).unwrap();
      for option in &p.options {
        assert!(option.label.chars().count() <= 32, "{}", option.label);
        for keyword in option.keywords.iter().chain(option.clues.iter().flat_map(|c| c.keywords.iter())) {
          assert!(keyword.chars().count() <= 32, "{keyword}");
        }
        for clue in option.clues {
          assert!(clue.label.chars().count() <= 64);
        }
      }
    }
  }

  #[test]
  fn bubbles_never_overlap_each_other_or_the_center() {
    let shares = [34.0, 22.0, 18.0, 14.0, 8.0, 4.0];
    let nodes = layout_bubbles(&shares, 353.0, 380.0);
    assert_eq!(nodes.len(), shares.len());
    let center = Bubble { d: CENTER_D, x: 176.5, y: 190.0 };
    let all: Vec<Bubble> = std::iter::once(center).chain(nodes.iter().copied()).collect();
    for i in 0..all.len() {
      for j in (i + 1)..all.len() {
        let (a, b) = (all[i], all[j]);
        assert!((b.x - a.x).hypot(b.y - a.y) + 0.5 >= a.d / 2.0 + b.d / 2.0, "{i} {j}");
      }
    }
    for n in &nodes {
      assert!(n.x - n.d / 2.0 >= 0.0 && n.x + n.d / 2.0 <= 353.0);
      assert!(n.y - n.d / 2.0 >= 0.0 && n.y + n.d / 2.0 <= 380.0);
    }
  }
}
