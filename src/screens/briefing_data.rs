//! Briefing content schema for the 브리핑 tab, the fallbacks for older cached
//! briefings, and debug-only data construction.
use crate::types::{Article, BriefingImpact, ImpactEvidence, ImpactKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AttributedImpact {
  pub row: BriefingImpact,
  pub attribution: String,
  pub note_sources: [Option<String>; 3],
}

pub(super) fn attributed_impacts(rows: &[BriefingImpact], evidence: &[ImpactEvidence], sources: &[Article]) -> Vec<AttributedImpact> {
  let citation = |refs: &[i64]| -> Option<String> {
    if refs.is_empty() { return None; }
    let sources = refs.iter().map(|id| sources.iter().find(|s| *id > 0 && s.id == *id)
      .map(|s| format!("{} #{}", s.provider, s.id))).collect::<Option<Vec<_>>>()?;
    Some(sources.join(" · "))
  };
  rows.iter().filter_map(|row| {
    if row.situation.trim().is_empty() || rows.iter().filter(|r| r.situation == row.situation).count() != 1 { return None; }
    let mut matches = evidence.iter().filter(|e| e.situation == row.situation);
    let marker = matches.next()?;
    if matches.next().is_some() { return None; }
    let sources = citation(&marker.source_refs)?;
    let mut row = row.clone();
    let refs = [&marker.change_refs, &marker.worry_refs, &marker.unknown_refs];
    let mut note_sources = [None, None, None];
    let attribution = match marker.kind {
      ImpactKind::Editorial => {
        if refs.iter().any(|ids| !ids.is_empty())
          || [&row.change, &row.worry, &row.unknown].iter().any(|s| s.trim().is_empty()) { return None; }
        format!("편집 검토에 사용한 자료: {sources}")
      }
      ImpactKind::SourceAttributed => {
        for (i, (text, fallback)) in [
          (&mut row.change, "어떤 점이 달라질지는 아직 확인되지 않았어요."),
          (&mut row.worry, "구체적으로 어떤 걱정이 있는지는 아직 확인되지 않았어요."),
          (&mut row.unknown, "기사만으로는 더 자세한 내용을 알 수 없어요."),
        ].into_iter().enumerate() {
          let cited = citation(refs[i]);
          if text.trim().is_empty() || cited.is_none() {
            *text = fallback.into();
          } else {
            note_sources[i] = cited.map(|s| format!("참고 기사: {s}"));
          }
        }
        if note_sources.iter().all(Option::is_none) { return None; }
        format!("공개 기사 자료를 바탕으로 정리한 설명이에요. 대상 관련 기사: {sources}")
      }
      ImpactKind::Unknown => return None,
    };
    Some(AttributedImpact { row, attribution, note_sources })
  }).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BriefingContent {
  pub(super) issue_id:         Option<i64>,
  pub(super) title:            String,
  pub(super) category:         String,
  pub(super) provider:         String,
  pub(super) updated_at:       String,
  pub(super) source_count:     usize,
  /// Issue comment count for the 댓글 tab; `None` until the issue has loaded.
  pub(super) comment_count:    Option<u32>,
  /// 오늘의 질문. `None` when the cached briefing predates the field.
  pub(super) question:         Option<String>,
  /// 30초 상황 정리 lines from the API `facts`; empty means "use the body fallback".
  pub(super) facts:            Vec<String>,
  pub(super) body:             Vec<String>,
  /// 영향 rows; empty hides the 누구에게 어떤 영향이 있을까요? card.
  pub(super) impacts:          Vec<AttributedImpact>,
  pub(super) attributed_title: Option<String>,
  /// 나도 해당될까? text; `None` hides that block.
  pub(super) applies_to:       Option<String>,
  pub(super) related:          Vec<Article>,
  pub(super) sources_sheet_open: bool,
  pub(super) unavailable:      bool,
  /// A valid issue whose briefing has not been generated yet.
  pub(super) briefing_missing: bool,
  /// A transient issue-detail failure; unlike a 404 this can be retried.
  pub(super) load_error:       Option<String>,
  pub(super) loading:          bool,
  pub(super) related_error:    Option<String>,
  pub(super) related_loading:  bool,
  pub(super) updated_at_epoch: i64,
  pub(super) sources:          Vec<Article>,
  pub(super) input_source_ids: Option<Vec<i64>>,
}

impl Default for BriefingContent {
  fn default() -> Self {
    Self {
      issue_id:          None,
      title:             String::new(),
      category:          String::new(),
      provider:          String::new(),
      updated_at:        String::new(),
      source_count:      1,
      comment_count:     None,
      question:          None,
      facts:             Vec::new(),
      body:              Vec::new(),
      impacts:           Vec::new(),
      attributed_title:  None,
      applies_to:        None,
      related:           Vec::new(),
      sources_sheet_open: false,
      unavailable:       false,
      briefing_missing:  false,
      load_error:        None,
      loading:           false,
      related_error:     None,
      related_loading:   false,
      updated_at_epoch:  0,
      sources:           Vec::new(),
      input_source_ids:  None,
    }
  }
}

impl BriefingContent {
  /// 30초 상황 정리 lines. Older cached briefings have no `facts`, so the first
  /// two body items stand in (DEC-261124-briefing-redesign-4a1c).
  pub(super) fn situation_lines(&self) -> Vec<String> {
    if self.facts.is_empty() {
      self.body.iter().take(2).cloned().collect()
    } else {
      self.facts.clone()
    }
  }
}

/// Sample content for debug frames. Carries the new briefing fields so the
/// redesigned layout is reviewable without a live API.
#[cfg(debug_assertions)]
fn sample_content() -> BriefingContent {
  BriefingContent {
    issue_id:         Some(90),
    title:            "주말 도심 차량 통행 제한 검토".into(),
    category:         "사회 · 환경".into(),
    provider:         "출처 1".into(),
    updated_at:       "오늘 10:20".into(),
    source_count:     4,
    comment_count:    Some(12),
    question:         Some("주말 통행 제한, 누구의 이동이 가장 먼저 달라질까요?".into()),
    facts:            vec![
      "지자체가 주말 도심 차량 통행 제한을 검토한다고 밝혔고, 인근 지자체로도 논의가 번지고 있어요.".into(),
      "지자체는 적용 구간과 예외 차량을 다시 확인하고, 주민 의견을 받은 뒤 결정하기로 했어요.".into(),
    ],
    body:             vec!["지자체는 주말 도심 차량 통행 제한을 검토하고 있다.".into()],
    impacts:          [
      ("출퇴근 직장인", "주말 이동 경로가 달라질 수 있어요.", "우회하면 출근 시간이 길어질 수 있어요.", "예외 차량의 범위는 정해지지 않았어요."),
      ("대중교통 이용자", "버스 배차가 조정될 수 있어요.", "기다리는 시간이 달라질 수 있어요.", "새 배차 간격은 정해지지 않았어요."),
      ("주말 상인", "손님이 가게에 오는 경로가 바뀔 수 있어요.", "차로 오는 손님이 줄어들 수 있어요.", "매출에 미칠 영향은 아직 알 수 없어요."),
    ].into_iter().map(|(s, c, w, u)| AttributedImpact {
      row: BriefingImpact { situation:s.into(), change:c.into(), worry:w.into(), unknown:u.into() },
      attribution: "화면 예시".into(), note_sources: [None, None, None],
    }).collect(),
    applies_to:       Some("이 자료만으로 개인에게 미칠 구체적인 영향은 확인되지 않았어요.".into()),
    updated_at_epoch: js_sys::Date::parse("2026-10-28T01:20:00Z") as i64 / 1000,
    ..Default::default()
  }
}

pub(super) fn debug_content() -> Option<BriefingContent> {
  #[cfg(debug_assertions)]
  {
    let frame = crate::debug::frame_from_query()?;
    if frame.thought_buffer_fixture().is_some() {
      return Some(sample_content());
    }
    let fixture = frame.briefing_fixture()?;
    Some(match fixture {
      crate::debug::BriefingFixture::Collapsed => sample_content(),
      crate::debug::BriefingFixture::Loading => BriefingContent {
        loading: true,
        title: "주말 도심 차량 통행 제한 검토".into(),
        category: "사회 · 환경".into(),
        provider: "출처 1".into(),
        updated_at: "오늘 10:20".into(),
        updated_at_epoch: js_sys::Date::parse("2026-10-28T01:20:00Z") as i64 / 1000,
        source_count: 4,
        ..Default::default()
      },
      crate::debug::BriefingFixture::RelatedError => {
        let mut c = sample_content();
        c.related_error = Some("관련 자료를 불러오지 못했어요".into());
        c
      },
      crate::debug::BriefingFixture::Unavailable => BriefingContent {
        unavailable: true,
        ..Default::default()
      },
      crate::debug::BriefingFixture::SourcesSheet => {
        let mut c = sample_content();
        c.sources_sheet_open = true;
        // Figma 8010:5292 sample sources (매체 · 제목 · 시간). Times are relative to
        // now so the `오늘`/`어제` labels resolve the same way as live data.
        let now_ms = js_sys::Date::now();
        let samples = [
          ("샘플 매체 A", "지자체, 주말 도심 통행 제한 방안 검토", 30.0),
          ("샘플 매체 B", "주말 차량 통행 제한, 대기질 개선 효과는", 105.0),
          ("샘플 매체 C", "도심 상인들 '주변 도로 혼잡 우려'", 1_800.0),
          ("지자체 보도자료(샘플)", "주말 도심 교통 관리 방안 의견 수렴 안내", 1_500.0),
        ];
        c.sources = samples
          .iter()
          .enumerate()
          .filter_map(|(index, (provider, title, minutes_ago))| {
            let published = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(now_ms - minutes_ago * 60_000.0))
              .to_iso_string()
              .as_string()
              .unwrap_or_default();
            serde_json::from_value::<Article>(serde_json::json!({
              "id": index + 1,
              "url": "https://example.com/sample-source",
              "title": title,
              "provider": provider,
              "category": "사회",
              "published_at": published,
              "summary": null,
              "ai_generated": false,
              "summary_model": null,
            }))
            .ok()
          })
          .collect();
        c
      },
    })
  }
  #[cfg(not(debug_assertions))]
  {
    None
  }
}

pub(super) fn from_article(article: &Article) -> BriefingContent {
  BriefingContent {
    issue_id:         None,
    title:            article.title.clone(),
    category:         article.category.clone(),
    provider:         article.provider.clone(),
    updated_at:       article.published_at.clone(),
    source_count:     1,
    body:             article.summary.clone().map(|s| vec![s]).unwrap_or_default(),
    updated_at_epoch: 0,
    sources:          vec![article.clone()],
    ..Default::default()
  }
}

/// The issue id an opener carries into the detail screen. Openers holding a
/// real issue id (Home and Saved issue cards, issue-target thought records)
/// pass it through; article-only entries (Search synthetic cards, legacy
/// saved articles, linked comment rows) carry `None`, so the screen uses its
/// list-scan fallback instead of trusting a stale or synthetic id. Openers
/// write both `selected_article` and `selected_issue` together through the
/// card `on_open` handlers and the activity open paths — a navigation that
/// cannot name an issue must clear the id, never leave it from a previous
/// issue.
pub(super) fn detail_issue_id(carried: Option<i64>) -> Option<i64> { carried.filter(|id| *id > 0) }

#[cfg(test)]
mod tests {
  use super::{BriefingContent, detail_issue_id};

  #[test]
  fn issue_carrying_entries_pass_real_ids_and_article_entries_carry_none() {
    assert_eq!(detail_issue_id(Some(90)), Some(90));
    // A stale or synthetic id must not survive: non-positive ids are
    // rejected, and article-only openers pass None so the fallback scan
    // is used.
    assert_eq!(detail_issue_id(Some(0)), None);
    assert_eq!(detail_issue_id(Some(-7)), None);
    assert_eq!(detail_issue_id(None), None);
  }

  #[test]
  fn situation_lines_prefer_facts_and_fall_back_to_the_first_two_body_items() {
    let with_facts = BriefingContent {
      facts: vec!["사실 1".into(), "사실 2".into()],
      body: vec!["본문 1".into(), "본문 2".into(), "본문 3".into()],
      ..Default::default()
    };
    assert_eq!(with_facts.situation_lines(), vec!["사실 1".to_owned(), "사실 2".to_owned()]);

    // An old cache has no facts: the first two body items stand in.
    let old_cache = BriefingContent {
      body: vec!["본문 1".into(), "본문 2".into(), "본문 3".into()],
      ..Default::default()
    };
    assert_eq!(old_cache.situation_lines(), vec!["본문 1".to_owned(), "본문 2".to_owned()]);
    assert!(BriefingContent::default().situation_lines().is_empty());
  }

  #[test]
  fn impacts_default_to_empty_so_the_card_is_hidden() {
    assert!(BriefingContent::default().impacts.is_empty());
  }
}
