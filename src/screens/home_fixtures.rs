//! Debug-only visual data for the ten Figma Home frames; never used by release.
use {
  super::home::{HomeFixture, HomeState},
  crate::types::{Article, Issue, Screen},
  leptos::prelude::*,
};

pub(super) fn populate(state: HomeState, fixture: HomeFixture) {
  state.loading.set(fixture == HomeFixture::InitialLoading);
  state
    .loading_more
    .set(fixture == HomeFixture::LoadMoreNewIssues);
  state.error.set(if fixture == HomeFixture::NetworkError {
    "인터넷 연결이 불안정해 이슈를 불러오지 못했어요".into()
  } else {
    String::new()
  });
  state
    .new_issue_count
    .set(usize::from(fixture == HomeFixture::LoadMoreNewIssues) * 3);
  state.snapshot_at.set(1_798_000_000);
  state
    .interests
    .set(vec!["정치".into(), "사회".into(), "환경".into()]);
  if fixture == HomeFixture::Guest {
    state.interests.set(Vec::new());
  }
  if fixture == HomeFixture::Environment {
    state.interests.set(vec!["환경".into()]);
  }
  if fixture == HomeFixture::EmptyEducation {
    state.interests.set(vec!["교육".into()]);
  }
  state.issues.set(
    if matches!(
      fixture,
      HomeFixture::InitialLoading | HomeFixture::NetworkError | HomeFixture::EmptyEducation
    ) {
      Vec::new()
    } else {
      sample_issues()
    },
  );
  if matches!(fixture, HomeFixture::Environment) {
    state.issues.set(
      sample_issues()
        .into_iter()
        .filter(|issue| issue.category.contains("환경"))
        .collect(),
    );
  }
  if fixture == HomeFixture::EmptyEducation {
    state.loading.set(false);
  }
  match fixture {
    HomeFixture::CategorySheet => state.overlay.set(super::home::HomeOverlay::Category),
    HomeFixture::SortSheet => state.overlay.set(super::home::HomeOverlay::Sort),
    HomeFixture::RecommendationReason => {
      state.reason_issue.set(
        sample_issues()
          .into_iter()
          .find(|issue| issue.recommendation_interest.is_some()),
      );
      state.overlay.set(super::home::HomeOverlay::Recommendation);
    },
    _ => {},
  }
  if fixture == HomeFixture::Environment {
    state.overlay.set(super::home::HomeOverlay::None);
  }
}

// TODO: Replace the member-only debug reward sample when the attendance policy
// is decided.
pub(super) fn attendance_banner(fixture: HomeFixture, screen: RwSignal<Screen>) -> AnyView {
  if fixture == HomeFixture::Guest {
    return view! { <div class="home-banner">
            <p>"로그인하고 출석 보상을 받아보세요"</p>
            <button type="button" class="home-attendance-button" on:click=move |_| screen.set(Screen::Login)>"로그인"</button>
        </div> }.into_any();
  }
  view! { <div class="home-banner">
      <p>"99일 연속 출석 중! 오늘의 출석 보상이 기다려요"</p>
      <button type="button" class="home-attendance-button" aria-disabled="true">"보상 받기"</button>
  </div> }
  .into_any()
}

struct SampleIssue {
  id: i64,
  title: &'static str,
  category: &'static str,
  summary: &'static str,
  sources: usize,
  comment_count: u32,
  recommendation_interest: Option<&'static str>,
  recent: bool,
}

fn sample_issues() -> Vec<Issue> {
  [
        SampleIssue { id: 101, title: "주말 도심 차량 통행 제한 검토", category: "사회 · 환경", summary: "지자체가 대기질 개선을 위해 주말 통행 제한을 검토 중이다. 적용 구간과 예외 차량은 아직 정해지지 않았다.", sources: 4, comment_count: 24, recommendation_interest: Some("환경"), recent: true },
        SampleIssue { id: 102, title: "일회용 컵 보증금, 적용 확대 논의", category: "환경 · 경제", summary: "컵을 반납하면 보증금을 돌려받는 제도의 확대가 논의되고 있다. 회수율 개선 효과와 매장 운영 부담이 검토 대상이다.", sources: 3, comment_count: 18, recommendation_interest: Some("환경"), recent: false },
        SampleIssue { id: 103, title: "기후 대응 예산 조정 논의", category: "환경", summary: "기후 대응 사업의 예산과 집행 일정을 두고 검토가 이어지고 있다.", sources: 4, comment_count: 24, recommendation_interest: None, recent: true },
        SampleIssue { id: 104, title: "지역 대중교통 개선안 발표", category: "사회", summary: "이동 편의를 높이기 위한 지역 교통 개선안이 공개됐다.", sources: 3, comment_count: 18, recommendation_interest: None, recent: false },
    ].into_iter().map(issue).collect()
}

fn issue(sample: SampleIssue) -> Issue {
  let published = if sample.recent {
    "2026-10-27T10:00:00Z"
  } else {
    "2026-10-27T08:00:00Z"
  };
  Issue {
    updates: Vec::new(),
    // Figma IssuePost 1 and 3 carry a photo; reuse the bundled sample image.
    image_url: matches!(sample.id, 101 | 103).then(|| "public/brand/images/briefing-hero.png".to_owned()),
    change_note: None,
    id: sample.id,
    title: sample.title.into(),
    category: sample.category.into(),
    updated_at: 1_798_000_000 - if sample.recent { 1_500 } else { 7_200 },
    summary: Some(sample.summary.into()),
    ai_generated: true,
    summary_model: Some("debug-fixture".into()),
    comment_count: sample.comment_count,
    recommendation_interest: sample.recommendation_interest.map(str::to_owned),
    briefing: None,
    articles: (0..sample.sources)
      .map(|index| Article {
        id:            sample.id * 10 + index as i64,
        title:         format!("{} · 기사 {}", sample.title, index + 1),
        url:           format!("https://example.com/debug/{}/{}", sample.id, index),
        provider:      format!("출처 {}", index + 1),
        category:      sample
          .category
          .split(" · ")
          .next()
          .unwrap_or(sample.category)
          .to_owned(),
        published_at:  published.into(),
        summary:       None,
        ai_generated:  false,
        summary_model: None,
        image_url:     None,
        video_url:     None,
      })
      .collect(),
  }
}
