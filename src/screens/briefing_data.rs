//! Briefing content schema for the 브리핑 tab, the fallbacks for older cached
//! briefings, and debug-only data construction.
use crate::types::{Article, BriefingImpact};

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
  /// Issue representative photo shown first, above 오늘의 질문 (demo .br-photo).
  pub(super) image:            Option<String>,
  /// 30초 상황 정리 numbered items from the API `facts` (event, spread, response);
  /// empty means "use the body fallback".
  pub(super) facts:            Vec<String>,
  /// Optional short heading per fact (①②③ subtitles).
  pub(super) fact_titles:      Vec<String>,
  pub(super) body:             Vec<String>,
  /// 영향 rows; empty hides the 누구에게 어떤 영향이 있을까요? card.
  pub(super) impacts:          Vec<BriefingImpact>,
  pub(super) related:          Vec<Article>,
  pub(super) related_reasons:  Vec<crate::types::RelatedReason>,
  pub(super) sources_sheet_open: bool,
  pub(super) unavailable:      bool,
  pub(super) briefing_missing: bool,
  pub(super) load_error: Option<String>,
  pub(super) related_loading: bool,
  pub(super) loading:          bool,
  pub(super) related_error:    Option<String>,
  pub(super) updated_at_epoch: i64,
  pub(super) sources:          Vec<Article>,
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
      image:             None,
      facts:             Vec::new(),
      fact_titles:       Vec::new(),
      body:              Vec::new(),
      impacts:           Vec::new(),
      related:           Vec::new(),
      related_reasons:   Vec::new(),
      sources_sheet_open: false,
      unavailable:       false,
      briefing_missing: false,
      load_error: None,
      related_loading: false,
      loading:           false,
      related_error:     None,
      updated_at_epoch:  0,
      sources:           Vec::new(),
    }
  }
}

impl BriefingContent {
  /// 30초 상황 정리 numbered items. Older cached briefings have no `facts`, so the
  /// first two body items stand in (DEC-261124-briefing-redesign-4a1c).
  /// ①②③ subtitles paired with their body. The API fact title is used when
  /// present; otherwise the circled number alone heads the sentence.
  pub(super) fn situation_items(&self) -> Vec<(String, String)> {
    let circles = ["①", "②", "③", "④", "⑤"];
    if self.facts.is_empty() {
      return self.body.iter().take(2).enumerate()
        .map(|(index, body)| (circles[index].to_owned(), body.clone())).collect();
    }
    self.facts.iter().enumerate().map(|(index, body)| {
      let circle = circles.get(index).copied().unwrap_or("·");
      let title = self.fact_titles.get(index).map(|title| title.trim())
        .filter(|title| !title.is_empty())
        .map(|title| if title.starts_with(['①','②','③','④','⑤']) { title.to_owned() } else { format!("{circle} {title}") })
        .unwrap_or_else(|| circle.to_owned());
      (title, body.clone())
    }).collect()
  }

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
    fact_titles:      vec!["무슨 일이 있었나".into(), "어디까지 번졌나".into(), "지금 어떤 대응 중인가".into()],
    image:            Some("public/brand/images/briefing-hero.png".into()),
    facts:            vec![
      "지자체가 주말 도심 차량 통행 제한을 검토한다고 밝혔어요.".into(),
      "인근 지자체로도 논의가 번지고 있어요.".into(),
      "지자체는 적용 구간과 예외 차량을 다시 확인하고, 주민 의견을 받은 뒤 결정하기로 했어요.".into(),
    ],
    body:             vec!["지자체는 주말 도심 차량 통행 제한을 검토하고 있다.".into()],
    impacts:          vec![
      BriefingImpact {
        situation: "출퇴근 직장인".into(),
        change:    "주말 이동 경로가 바뀔 수 있어요.".into(),
        worry:     "대체 교통비가 늘 수 있어요.".into(),
        unknown:   "적용 시간대는 아직 정해지지 않았어요.".into(),
      },
      BriefingImpact {
        situation: "대중교통 이용자".into(),
        change:    "버스와 지하철이 덜 붐빌 수 있어요.".into(),
        worry:     "배차가 조정되면 기다리는 시간이 길어질 수 있어요.".into(),
        unknown:   "노선 조정 여부는 아직 정해지지 않았어요.".into(),
      },
      BriefingImpact {
        situation: "주말 상인".into(),
        change:    "손님이 오는 방식이 달라질 수 있어요.".into(),
        worry:     "주말 매출이 줄 수 있어요.".into(),
        unknown:   "지원 방안은 아직 발표되지 않았어요.".into(),
      },
    ],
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
    image:            article.image_url.clone(),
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
  use {
    super::{BriefingContent, detail_issue_id},
    crate::types::BriefingImpact,
  };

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
    let content = BriefingContent {
      impacts: vec![BriefingImpact {
        situation: "직장인".into(),
        change: "c".into(),
        worry: "w".into(),
        unknown: "u".into(),
      }],
      ..Default::default()
    };
    assert_eq!(content.impacts.len(), 1);
    assert!(BriefingContent::default().impacts.is_empty());
  }
}
