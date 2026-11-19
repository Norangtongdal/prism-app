//! Briefing content schema and debug-only data construction.
use crate::types::Article;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BriefingContent {
  pub(super) issue_id:              Option<i64>,
  pub(super) title:                 String,
  pub(super) category:              String,
  pub(super) provider:              String,
  pub(super) updated_at:            String,
  pub(super) source_count:          usize,
  pub(super) hero_image:            Option<String>,
  pub(super) hero_credit:           Option<String>,
  pub(super) summary:               Option<String>,
  pub(super) body:                  Vec<String>,
  pub(super) unconfirmed:           Vec<String>,
  pub(super) perspectives:          Vec<Perspective>,
  pub(super) related:               Vec<Article>,
  pub(super) perspectives_expanded: bool,
  pub(super) sources_sheet_open:    bool,
  pub(super) unavailable:           bool,
  pub(super) loading:               bool,
  pub(super) related_error:         Option<String>,
  pub(super) updated_at_epoch:      i64,
  pub(super) sources:               Vec<Article>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Perspective {
  pub(super) name:        String,
  pub(super) keyword:     String,
  pub(super) claim:       String,
  pub(super) evidence:    String,
  pub(super) alternative: Option<String>,
  pub(super) source:      Option<Article>,
}

impl Default for BriefingContent {
  fn default() -> Self {
    Self {
      issue_id:              None,
      title:                 String::new(),
      category:              String::new(),
      provider:              String::new(),
      updated_at:            String::new(),
      source_count:          1,
      hero_image:            None,
      hero_credit:           None,
      summary:               None,
      body:                  Vec::new(),
      unconfirmed:           Vec::new(),
      perspectives:          Vec::new(),
      related:               Vec::new(),
      perspectives_expanded: false,
      sources_sheet_open:    false,
      unavailable:           false,
      loading:               false,
      related_error:         None,
      updated_at_epoch:      0,
      sources:               Vec::new(),
    }
  }
}

pub(super) fn debug_content() -> Option<BriefingContent> {
  #[cfg(debug_assertions)]
  {
    let frame = crate::debug::frame_from_query()?;
    if frame.thought_buffer_fixture().is_some() {
      return Some(debug_content_for(crate::debug::BriefingFixture::Collapsed));
    }
    let fixture = frame.briefing_fixture()?;
    Some(match fixture {
      crate::debug::BriefingFixture::Collapsed | crate::debug::BriefingFixture::PhotoError => BriefingContent {
        issue_id:              Some(90),
        title:                 "주말 도심 차량 통행 제한 검토".into(),
        category:              "사회 · 환경".into(),
        provider:              "출처 1".into(),
        updated_at:            "오늘 10:20".into(),
        source_count:          4,
        hero_image:            Some("public/brand/images/briefing-hero.png".into()),
        hero_credit:           Some("사진 · 샘플 이미지".into()),
        summary:               Some("지자체가 대기질 개선을 위해 주말 통행 제한을 검토 중이다.".into()),
        body:                  vec![
          "지자체는 주말 도심 차량 통행 제한을 검토하고 있다.".into(),
          "적용 구간과 예외 차량은 아직 정해지지 않았다.".into(),
        ],
        unconfirmed:           vec!["예외 차량 범위는 아직 확정되지 않았다.".into()],
        perspectives:          vec![
          Perspective {
            name:        "환경 단체".into(),
            keyword:     "대기질 개선".into(),
            claim:       "통행 제한이 대기질 개선에 효과적이다.".into(),
            evidence:    "주말 차량 감소가 미세먼지 농도를 낮춘다.".into(),
            alternative: Some("대중교통 확충 병행".into()),
            source:      None,
          },
          Perspective {
            name:        "상인 단체".into(),
            keyword:     "지역 상권".into(),
            claim:       "상권 매출이 감소할 수 있다.".into(),
            evidence:    "주말 방문객이 차량 의존적이다.".into(),
            alternative: None,
            source:      None,
          },
        ],
        related:               vec![],
        perspectives_expanded: false,
        sources_sheet_open:    false,
        unavailable:           false,
        loading:               false,
        related_error:         None,
        updated_at_epoch:      js_sys::Date::parse("2026-10-28T01:20:00Z") as i64 / 1000,
        sources:               Vec::new(),
      },
      crate::debug::BriefingFixture::Expanded => {
        let mut c = debug_content_for(crate::debug::BriefingFixture::Collapsed);
        c.perspectives_expanded = true;
        c
      },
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
        let mut c = debug_content_for(crate::debug::BriefingFixture::Collapsed);
        c.related_error = Some("관련 자료를 불러오지 못했어요".into());
        c
      },
      crate::debug::BriefingFixture::Unavailable => BriefingContent {
        unavailable: true,
        ..Default::default()
      },
      crate::debug::BriefingFixture::SourcesSheet => {
        let mut c = debug_content_for(crate::debug::BriefingFixture::Collapsed);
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

#[cfg(debug_assertions)]
pub(super) fn debug_content_for(f: crate::debug::BriefingFixture) -> BriefingContent {
  // Re-enter debug_content by matching; simpler: rebuild collapsed.
  let _ = f;
  BriefingContent {
    issue_id:              Some(90),
    title:                 "주말 도심 차량 통행 제한 검토".into(),
    category:              "사회 · 환경".into(),
    provider:              "출처 1".into(),
    updated_at:            "오늘 10:20".into(),
    source_count:          4,
    hero_image:            Some("public/brand/images/briefing-hero.png".into()),
    hero_credit:           Some("사진 · 샘플 이미지".into()),
    summary:               Some("지자체가 대기질 개선을 위해 주말 통행 제한을 검토 중이다.".into()),
    body:                  vec![
      "지자체는 주말 도심 차량 통행 제한을 검토하고 있다.".into(),
      "적용 구간과 예외 차량은 아직 정해지지 않았다.".into(),
    ],
    unconfirmed:           vec!["예외 차량 범위는 아직 확정되지 않았다.".into()],
    perspectives:          vec![
      Perspective {
        name:        "환경 단체".into(),
        keyword:     "대기질 개선".into(),
        claim:       "통행 제한이 대기질 개선에 효과적이다.".into(),
        evidence:    "주말 차량 감소가 미세먼지 농도를 낮춘다.".into(),
        alternative: Some("대중교통 확충 병행".into()),
        source:      None,
      },
      Perspective {
        name:        "상인 단체".into(),
        keyword:     "지역 상권".into(),
        claim:       "상권 매출이 감소할 수 있다.".into(),
        evidence:    "주말 방문객이 차량 의존적이다.".into(),
        alternative: None,
        source:      None,
      },
    ],
    related:               vec![],
    perspectives_expanded: false,
    sources_sheet_open:    false,
    unavailable:           false,
    loading:               false,
    related_error:         None,
    updated_at_epoch:      js_sys::Date::parse("2026-10-28T01:20:00Z") as i64 / 1000,
    sources:               Vec::new(),
  }
}

pub(super) fn from_article(article: &Article) -> BriefingContent {
  BriefingContent {
    issue_id:              None,
    title:                 article.title.clone(),
    category:              article.category.clone(),
    provider:              article.provider.clone(),
    updated_at:            article.published_at.clone(),
    source_count:          1,
    hero_image:            None,
    hero_credit:           None,
    summary:               article.summary.clone(),
    body:                  article.summary.clone().map(|s| vec![s]).unwrap_or_default(),
    unconfirmed:           Vec::new(),
    perspectives:          Vec::new(),
    related:               Vec::new(),
    perspectives_expanded: false,
    sources_sheet_open:    false,
    unavailable:           false,
    loading:               false,
    related_error:         None,
    updated_at_epoch:      0,
    sources:               vec![article.clone()],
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
  use super::detail_issue_id;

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
}
