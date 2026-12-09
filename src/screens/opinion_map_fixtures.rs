//! Debug-only Figma Opinion Map states and sample comments; never used by
//! release builds.
use crate::{
  debug::OpinionMapFixture as Fixture,
  types::{IssueHeader, OpinionMapComment, OpinionMapGroup, OpinionMapResponse},
};

const TEXTS: [&str; 8] = [
  "주말 통행 제한으로 대기질이 나아지면 건강에도 도움이 될 것 같아요.",
  "차량을 줄이면 아이들이 더 안전하게 걸을 수 있어요.",
  "대기질 개선 효과가 실제로 있는지 먼저 확인해야 해요.",
  "차량 이동을 제한하면 호흡기 건강에 도움이 될 수 있어요.",
  "주말 도심 공기가 좋아지면 산책하기도 편할 것 같아요.",
  "도로가 막히는 시간대부터 시험해보면 좋겠어요.",
  "버스와 지하철을 늘리면 차 없이도 이동할 수 있어요.",
  "대중교통 배차 간격을 줄이는 게 먼저라고 생각해요.",
];

fn sample_comments() -> Vec<OpinionMapComment> {
  (0..24)
    .map(|index| OpinionMapComment {
      id:         index + 1,
      body:       TEXTS[(index as usize) % TEXTS.len()].to_owned(),
      mine:       index == 3,
      created_at: 1_793_150_400 + index,
    })
    .collect()
}

fn group(id: &str, name: &str, count: u32, percent: u32, claim: &str, reasons: &[&str], mine: bool) -> OpinionMapGroup {
  let start = match name {
    "대기질·건강" => 1,
    "도로 혼잡" => 9,
    "대중교통 대안" => 15,
    "상권 영향" => 20,
    _ => 23,
  };
  OpinionMapGroup {
    id: id.to_owned(),
    name: name.to_owned(),
    count,
    percent,
    core_claim: claim.to_owned(),
    reasons: reasons.iter().map(|reason| (*reason).to_owned()).collect(),
    comment_ids: (start..start + count as i64).collect(),
    mine,
    my_comment: None,
  }
}

pub(super) fn response(fixture: Fixture) -> OpinionMapResponse {
  let insufficient = fixture == Fixture::Insufficient;
  let groups = if insufficient {
    vec![]
  } else {
    vec![
      group(
        "g1",
        "대기질·건강",
        8,
        33,
        "통행 제한은 대기질과 시민 건강을 개선할 수 있어요.",
        &[
          "배출량이 줄면 공기가 나아져요.",
          "보행자와 아이들의 건강을 보호해야 해요.",
        ],
        true,
      ),
      group(
        "g2",
        "도로 혼잡",
        6,
        25,
        "교통량과 이동 흐름을 함께 고려해야 해요.",
        &["우회 차량으로 다른 도로가 막힐 수 있어요."],
        false,
      ),
      group(
        "g3",
        "대중교통 대안",
        5,
        21,
        "대중교통 접근성을 먼저 높여야 해요.",
        &["배차와 운행 시간을 늘려야 해요."],
        false,
      ),
      group(
        "g4",
        "상권 영향",
        3,
        13,
        "주말 방문객과 지역 상권의 영향을 살펴야 해요.",
        &["차량 이용 고객이 줄 수 있어요."],
        false,
      ),
      group(
        "g5",
        "기타",
        2,
        8,
        "여러 조건을 함께 고려해야 해요.",
        &["단계적으로 시행해야 해요."],
        false,
      ),
    ]
  };
  let mut comments = if insufficient {
    vec![
      OpinionMapComment {
        id:         1,
        body:       "주말 통행 제한이 대기질 개선에 도움이 되면 좋겠어요.".into(),
        mine:       true,
        created_at: 1_793_150_400,
      },
      OpinionMapComment {
        id:         2,
        body:       "대중교통을 먼저 늘려야 한다고 생각해요.".into(),
        mine:       false,
        created_at: 1_793_150_401,
      },
      OpinionMapComment {
        id:         3,
        body:       "주변 상권에 미칠 영향도 살펴봐야 해요.".into(),
        mine:       false,
        created_at: 1_793_150_402,
      },
    ]
  } else {
    sample_comments()
  };
  let mut groups = groups;
  if let Some(first) = groups.first_mut() {
    first.my_comment = comments.iter().find(|comment| comment.mine).cloned();
  }
  if !insufficient {
    if let Some(own_comment) = comments.iter_mut().find(|comment| comment.id == 9) {
      own_comment.mine = true;
    }
    if let Some(road_group) = groups.get_mut(1) {
      road_group.mine = true;
      road_group.my_comment = comments.iter().find(|comment| comment.id == 9).cloned();
    }
  }
  let intersections = if insufficient { Vec::new() } else {
    vec![crate::types::OpinionMapPairRef { group_a: groups[0].name.clone(), group_b: groups[1].name.clone() }]
  };
  OpinionMapResponse {
    state: if insufficient {
      "insufficient"
    } else {
      "ready"
    }
    .into(),
    header: IssueHeader {
      category:     "사회 · 환경".into(),
      title:        "주말 도심 차량 통행 제한 검토".into(),
      updated_at:   1_793_150_400,
      source_count: 4,
    },
    public_comment_count: if insufficient { 3 } else { 24 },
    analyzed_at: Some(1_793_150_400),
    groups,
    comments,
    has_more_comments: false,
    cached: true,
    common_ground: if insufficient {
      Vec::new()
    } else {
      vec![crate::types::OpinionCommonGround {
        point:         "시행 전에 주민 의견을 충분히 들어야 해요.".into(),
        comment_count: 6,
        group_count:   3,
      }]
    },
    intersections,
  }
}
