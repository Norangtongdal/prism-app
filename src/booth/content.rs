//! Booth pack for the event QR flow (DEC-261202-booth-mode): the fixed 내 생각
//! 정리 tree, the 1분 설문, missions and the booth consent rows. The copy is
//! ported verbatim from the booth demo (`prism-booth` content, Notion 「내 생각
//! 정리」 분기표 and Figma ⑦). It is written for the AI 부정행위 issue; the
//! briefing itself still comes from the API issue.

pub struct Stage1Option {
  pub key:   char,
  pub label: &'static str,
}

/// A 생각할 단서 under 1단계 '아직 잘 모르겠어요': it routes to path A–D.
pub struct Stage1Clue {
  pub label: &'static str,
  pub path:  char,
  pub desc:  &'static str,
}

/// A 생각할 단서 under a 2단계 '아직 모르겠어요' option: it replaces the 3단계 question.
#[derive(PartialEq)]
pub struct OptionClue {
  pub label:    &'static str,
  pub q3:       &'static str,
  pub keywords: [&'static str; 3],
  pub desc:     &'static str,
}

pub struct PathOption {
  pub label:    &'static str,
  pub q3:       &'static str,
  pub keywords: [&'static str; 3],
  pub clues:    &'static [OptionClue],
}

pub struct ThoughtPath {
  pub question: &'static str,
  pub options:  [PathOption; 4],
}

pub const STAGE1_QUESTION: &str = "이번 AI 부정행위 사건에서 가장 신경 쓰이는 부분은 무엇인가요?";
pub const STAGE1_SUB: &str = "기사에서 눈에 띈 쟁점 하나를 골라 주세요. 정답은 없어요.";
pub const STAGE1_OTHER: &str = "그 밖에 떠오른 생각";
pub const STAGE2_SUB: &str = "키워드만 골라도, 글만 써도, 둘 다 해도 괜찮아요.";
pub const STAGE3_SUB: &str = "키워드는 여러 개 골라도 괜찮아요.";
pub const STAGE3_UNKNOWN: &str = "아직 모르겠어요";
pub const CLUE_TITLE: &str = "생각할 단서를 골라 볼까요?";
pub const CLUE_SUB: &str = "더 알고 싶은 정보를 고르면, 다음 질문이 그 방향으로 이어져요.";
pub const CLUE_SUB3: &str = "더 알고 싶은 정보를 고르면, 정리 초안에 함께 담아요.";
pub const TEXT_PLACEHOLDER: &str = "떠오르는 생각을 자유롭게 적어 주세요. 키워드를 고르지 않아도 괜찮아요.";
pub const STAGE3_CLUES: [&str; 3] = ["실제 사례와 통계", "당사자들의 이야기", "다른 시험·다른 나라의 사례"];

/// The 의견 지도 center label for this issue.
pub const MAP_CENTER_LABEL: &str = "AI 부정\n행위";

pub const NOTE_TITLE: &str = "확인된 사실과 의혹을 구분해요";
pub const NOTE_BODY: &str = "준비 기간이 짧거나 성적이 높다는 이유만으로 부정행위를 단정할 수는 없어요.";

pub const STAGE1_OPTIONS: [Stage1Option; 5] = [
  Stage1Option { key: 'A', label: "정직하게 시험을 본 사람들이 입었을 피해" },
  Stage1Option { key: 'B', label: "기존 감독으로 부정행위를 막지 못한 점" },
  Stage1Option { key: 'C', label: "다른 합격자들까지 의심받는 상황" },
  Stage1Option { key: 'D', label: "AI 시대에 시험이 평가해야 할 능력" },
  Stage1Option { key: 'E', label: "아직 잘 모르겠어요" },
];

pub const STAGE1_CLUES: [Stage1Clue; 4] = [
  Stage1Clue { label: "합격 결과가 받은 영향", path: 'A', desc: "세무사 시험 수석 합격자가 카메라·스마트폰·생성형 AI로 부정행위를 했다고 자백했어요. 부정하게 얻은 점수가 같은 시험을 본 사람들의 합격·불합격에도 영향을 줬을 수 있어요." },
  Stage1Clue { label: "지금의 시험 감독 방식", path: 'B', desc: "세무사 시험에서는 감독위원이 특이사항을 발견하지 못했고, 교실에 CCTV도 없었어요. 리트에서는 시험 전 안경 검사를 받은 뒤 시험 중에 AI 스마트 안경으로 바꿔 쓴 수험생이 적발됐어요." },
  Stage1Clue { label: "의심받는 합격자들의 상황", path: 'C', desc: "정부는 최근 3~5년간 세무사 시험 최종합격자의 성적을 다시 살펴보기로 했어요. 준비 기간이 짧거나 성적이 높다는 이유만으로 부정행위를 단정할 수는 없어서, 정당한 합격자가 함께 의심받지 않게 하는 것도 쟁점이에요." },
  Stage1Clue { label: "다른 시험의 평가 방식", path: 'D', desc: "생성형 AI가 답을 만들어 낼 수 있게 되면서, 시험이 무엇을 확인해야 하는지도 질문이 되고 있어요. 대학이나 학교 시험도 운영 방식과 평가 방식이 바뀔 수 있어요." },
];

const NO_CLUES: &[OptionClue] = &[];

pub fn path(key: char) -> Option<&'static ThoughtPath> {
  match key {
    'A' => Some(&PATH_A),
    'B' => Some(&PATH_B),
    'C' => Some(&PATH_C),
    'D' => Some(&PATH_D),
    'E' => Some(&PATH_E),
    _ => None,
  }
}

static PATH_A: ThoughtPath = ThoughtPath {
  question: "정직하게 응시한 사람들이 시험 결과를 다시 믿으려면, 무엇이 우선되어야 할까요?",
  options:  [
    PathOption { label: "부정행위가 얼마나 있었는지 확인하기", q3: "부정행위의 범위를 확인하려면, 어디까지 조사하는 것이 적절할까요?", keywords: ["의심 사례부터", "해당 시험 전체", "다른 시험까지"], clues: NO_CLUES },
    PathOption { label: "다른 응시자에게 생긴 피해 확인하기", q3: "응시자들의 피해를 살펴볼 때, 어떤 부분을 중요하게 봐야 할까요?", keywords: ["합격 기회에 준 영향", "추가로 든 시간과 비용", "시험에 대한 신뢰 상실"], clues: NO_CLUES },
    PathOption { label: "부정행위에 맞는 책임 묻기", q3: "부정행위의 책임을 정할 때, 어떤 기준을 중요하게 봐야 할까요?", keywords: ["고의성과 계획성", "부정행위의 규모", "다른 응시자에게 준 피해"], clues: NO_CLUES },
    PathOption { label: "아직 모르겠어요", q3: "무엇을 더 알면 필요한 대응을 판단할 수 있을까요?", keywords: ["추가 부정행위 규모", "다른 응시자의 피해", "기존 제재 기준"], clues: &[
      OptionClue { label: "추가 부정행위 규모", q3: "부정행위 규모를 확인한다면, 어떤 자료부터 보고 싶나요?", keywords: ["조사 대상 시험과 기간", "적발된 사례 수", "확인 방법과 기준"], desc: "수험생들은 적발되지 않은 부정행위가 더 있는 건 아닌지 걱정하고 있어요. 정부는 최근 3~5년 세무사 시험 합격자의 성적과 올해 국가자격시험 답안을 다시 살펴보기로 했어요." },
      OptionClue { label: "다른 응시자의 피해", q3: "다른 응시자의 피해를 알려면, 무엇을 확인해야 할까요?", keywords: ["합격·불합격이 바뀐 사례", "점수 분포의 변화", "응시자들이 느낀 불안"], desc: "누군가 부정한 방법으로 점수를 얻었다면, 같은 시험을 본 다른 응시자의 합격 기회에 영향을 줬을 수 있어요. 피해가 얼마나 되는지는 아직 알려지지 않았어요." },
      OptionClue { label: "기존 제재 기준", q3: "지금의 제재 기준을 살펴볼 때, 무엇이 궁금한가요?", keywords: ["부정행위별 처벌 수위", "합격 취소 기준", "다른 시험과의 차이"], desc: "부정행위가 확인됐을 때 어떤 책임을 묻는지는 정해 둔 기준에 따라 달라져요. 지금의 기준이 이번 같은 AI 부정행위에도 맞는지 살펴볼 수 있어요." },
    ] },
  ],
};

static PATH_B: ThoughtPath = ThoughtPath {
  question: "비슷한 부정행위를 줄이기 위해, 어떤 대응을 먼저 검토하면 좋을까요?",
  options:  [
    PathOption { label: "시험 전 기기 검사 강화", q3: "기기 검사를 강화한다면, 어떤 조건을 갖춰야 할까요?", keywords: ["신종 기기 탐지 가능성", "응시자에게 동일한 기준", "검사 시간과 불편 고려"], clues: NO_CLUES },
    PathOption { label: "시험 중 감독 강화", q3: "CCTV나 감독 인력을 늘리는 방안을 판단할 때, 무엇을 중요하게 봐야 할까요?", keywords: ["실제 적발 효과", "촬영 범위와 영상 관리", "응시자의 집중에 미칠 영향"], clues: NO_CLUES },
    PathOption { label: "시험 후 답안·성적 분석", q3: "특이한 답안이나 성적이 발견됐을 때, 추가 조사를 결정하려면 무엇이 필요할까요?", keywords: ["추가 증거 확인", "분석 기준의 타당성", "당사자의 설명 확인"], clues: NO_CLUES },
    PathOption { label: "아직 모르겠어요", q3: "어떤 정보를 알면 대응 방식을 비교하기 쉬울까요?", keywords: ["방법별 적발 효과", "운영 비용과 인력", "응시자가 겪는 불편"], clues: &[
      OptionClue { label: "방법별 적발 효과", q3: "대응 방법별 효과를 비교하려면, 어떤 정보가 필요할까요?", keywords: ["방법별 실제 적발 사례", "새로운 기기에 대한 대응력", "우회할 수 있는 빈틈"], desc: "정부는 전자기기 확인 절차 강화, CCTV 확대, 전파탐지기 도입 등을 대책으로 내놨어요. 방법마다 실제로 얼마나 잡아낼 수 있는지는 다를 수 있어요." },
      OptionClue { label: "운영 비용과 인력", q3: "운영 비용과 인력을 따질 때, 무엇을 중요하게 봐야 할까요?", keywords: ["시험장마다 필요한 감독 인원", "장비 도입·유지 비용", "감독관 교육 부담"], desc: "CCTV나 전파탐지기를 들이고 감독을 늘리려면 장비와 사람이 더 필요해요. 대책마다 드는 비용과 인력이 달라요." },
      OptionClue { label: "응시자가 겪는 불편", q3: "응시자가 겪는 불편을 살펴볼 때, 어떤 점을 확인하고 싶나요?", keywords: ["검사에 드는 시간", "촬영·감시에 대한 부담", "시험 집중에 미치는 영향"], desc: "검사와 감시가 늘면 입실 전 확인 시간이 길어지고, 시험 중 촬영되는 데서 오는 부담도 생길 수 있어요." },
    ] },
  ],
};

static PATH_C: ThoughtPath = ThoughtPath {
  question: "추가 부정행위를 조사하면서도 정당한 합격자가 피해받지 않으려면, 무엇이 중요할까요?",
  options:  [
    PathOption { label: "조사 대상을 정하는 근거", q3: "성적이 높거나 준비 기간이 짧다는 이유로 의혹이 나올 때, 추가 조사 여부를 판단할 근거는 무엇이어야 할까요?", keywords: ["구체적인 제보·증거", "여러 자료의 교차 확인", "성적 외 시험 당시 정황"], clues: NO_CLUES },
    PathOption { label: "조사 결과를 공개하는 방식", q3: "조사 내용을 공개할 때, 어디까지 알리는 것이 적절할까요?", keywords: ["확정된 사실 중심", "조사 기준과 진행 상황", "개인을 식별하지 않는 통계"], clues: NO_CLUES },
    PathOption { label: "당사자가 설명할 기회", q3: "부정행위가 의심되는 사람에게 어떤 확인 절차를 보장해야 할까요?", keywords: ["의심 근거 안내", "설명·자료 제출 기회", "판단에 이의 제기할 기회"], clues: NO_CLUES },
    PathOption { label: "아직 모르겠어요", q3: "어떤 정보를 더 알면 조사와 개인 보호 사이의 기준을 세울 수 있을까요?", keywords: ["실제 조사 대상 선정 기준", "오해로 피해본 사례", "조사 결과 공개 범위"], clues: &[
      OptionClue { label: "실제 조사 대상 선정 기준", q3: "조사 대상을 정하는 기준에서, 무엇을 더 알고 싶나요?", keywords: ["의심을 시작하는 근거", "성적만으로 고르는지 여부", "기준을 정하는 사람"], desc: "정부는 최근 3~5년 세무사 시험 최종합격자의 성적을 다시 살펴보기로 했어요. 그중 누구를, 어떤 근거로 더 조사할지가 쟁점이에요." },
      OptionClue { label: "오해로 피해본 사례", q3: "오해로 피해를 본 사례에서, 어떤 점을 확인하고 싶나요?", keywords: ["의심받게 된 이유", "해명하기까지 걸린 시간", "이후 회복 과정"], desc: "준비 기간이 짧거나 성적이 높다는 이유만으로 부정행위를 단정할 수는 없어요. 확인되지 않은 의혹 때문에 정당하게 합격한 사람이 피해를 볼 수도 있어요." },
      OptionClue { label: "조사 결과 공개 범위", q3: "조사 결과를 공개할 때, 어떤 부분이 궁금한가요?", keywords: ["공개하는 정보의 종류", "개인정보 보호 방법", "공개 시점"], desc: "조사 결과를 얼마나 자세히 알리느냐에 따라, 시험에 대한 신뢰를 되찾는 일과 개인을 보호하는 일 사이의 균형이 달라질 수 있어요." },
    ] },
  ],
};

static PATH_D: ThoughtPath = ThoughtPath {
  question: "AI가 답을 만들어낼 수 있는 시대에도, 시험에서 중요하게 확인해야 할 능력은 무엇일까요?",
  options:  [
    PathOption { label: "스스로 알고 있는 기초 지식", q3: "AI로 찾아볼 수 있어도, 사람이 직접 알고 있어야 한다고 보는 지식은 무엇인가요?", keywords: ["핵심 개념과 원리", "잘못된 답을 구별할 지식", "즉시 판단하는 데 필요한 지식"], clues: NO_CLUES },
    PathOption { label: "답에 이르는 사고 과정", q3: "사고 과정을 확인하려면, 답안에서 어떤 부분을 살펴봐야 할까요?", keywords: ["근거를 설명하는 방식", "다른 풀이를 비교하는 과정", "오류를 발견하고 수정하는 과정"], clues: NO_CLUES },
    PathOption { label: "실제 상황에서 지식을 활용하는 능력", q3: "실제 활용 능력을 확인하려면, 어떤 과제가 적절할까요?", keywords: ["현실의 사례 해결", "조건이 바뀐 문제 해결", "도구를 활용한 결과 검증"], clues: NO_CLUES },
    PathOption { label: "아직 모르겠어요", q3: "어떤 내용을 더 알면 시험이 평가해야 할 능력을 생각하기 쉬울까요?", keywords: ["실제 업무에 필요한 능력", "현재 시험이 평가하는 것", "평가 방식별 장단점"], clues: &[
      OptionClue { label: "실제 업무에 필요한 능력", q3: "실제 업무에 필요한 능력을 생각할 때, 무엇이 궁금한가요?", keywords: ["현장에서 AI를 쓰는 방식", "사람이 직접 판단해야 하는 일", "직무별로 필요한 지식"], desc: "자격시험은 그 일을 맡을 능력이 있는지 확인하려고 치러요. AI를 쓸 수 있는 현장에서도 사람이 직접 갖춰야 할 능력이 무엇인지가 쟁점이에요." },
      OptionClue { label: "현재 시험이 평가하는 것", q3: "지금 시험이 무엇을 평가하는지 볼 때, 어떤 점을 확인하고 싶나요?", keywords: ["문제 유형과 출제 방식", "암기와 이해의 비중", "합격 기준"], desc: "이번 사건에서는 시험 중에 생성형 AI로 답을 구할 수 있었어요. 지금 시험이 어떤 능력을 확인하고 있는지 다시 볼 필요가 있어요." },
      OptionClue { label: "평가 방식별 장단점", q3: "평가 방식을 비교한다면, 어떤 기준으로 보고 싶나요?", keywords: ["공정하게 채점할 수 있는지", "부정행위에 강한지", "실제 실력을 보여 주는지"], desc: "필기, 말로 설명하기, 과제처럼 평가 방식마다 확인할 수 있는 능력도, 부정행위에 약한 부분도 달라요." },
    ] },
  ],
};

static PATH_E: ThoughtPath = ThoughtPath {
  question: "어떤 내용을 조금 더 살펴보고 싶나요?",
  options:  [
    PathOption { label: "부정행위가 어떻게 가능했는지", q3: "사건을 이해하려면 어떤 부분을 더 확인하고 싶나요?", keywords: ["사용된 기기의 기능", "당시 감독 절차", "부정행위가 드러난 과정"], clues: NO_CLUES },
    PathOption { label: "제시된 대책이 효과가 있을지", q3: "대책의 효과를 판단하기 위해 어떤 자료를 보고 싶나요?", keywords: ["실제 탐지·적발 결과", "대책을 우회한 사례", "도입 전후 비교"], clues: NO_CLUES },
    PathOption { label: "사람마다 어떤 영향을 받는지", q3: "누구의 경험이나 이야기를 더 들어보고 싶나요?", keywords: ["해당 시험 응시자", "정당하게 합격한 사람", "시험 운영·감독 담당자"], clues: NO_CLUES },
    PathOption { label: "무엇이 궁금한지도 아직 모르겠어요", q3: "지금 생각을 정리하는 데 어떤 도움이 있으면 좋을까요?", keywords: ["사건 흐름 다시 보기", "용어와 대책 설명 보기", "판단을 잠시 보류하기"], clues: &[
      OptionClue { label: "사건 흐름 다시 보기", q3: "사건 흐름에서 어떤 부분을 다시 보고 싶나요?", keywords: ["부정행위가 일어난 과정", "적발된 계기", "이후 정부 대응"], desc: "세무사 시험 수석 합격자의 자백, 리트 도중 AI 안경 바꿔치기 적발, 정부의 재점검과 감독 강화 발표까지 차례로 다시 볼 수 있어요." },
      OptionClue { label: "용어와 대책 설명 보기", q3: "어떤 설명이 있으면 이해하기 쉬울까요?", keywords: ["리트·세무사 시험이란", "전파탐지기 같은 대책", "재점검이 이뤄지는 방식"], desc: "리트는 로스쿨에 들어가려고 치르는 법학적성시험이에요. 정부는 전자기기 확인 강화, CCTV 확대, 전파탐지기 도입을 대책으로 내놨어요." },
      OptionClue { label: "판단을 잠시 보류하기", q3: "판단을 보류한다면, 어떤 소식이 나오면 다시 생각해 보고 싶나요?", keywords: ["추가 조사 결과", "새 대책의 시행", "당사자들의 입장"], desc: "재점검 결과와 새 대책의 효과는 아직 나오지 않았어요. 판단을 미루고 새 소식을 기다리는 것도 하나의 선택이에요." },
    ] },
  ],
};

// ── 미션 ─────────────────────────────────────────────────────────

pub const MISSIONS: [(&str, &str); 5] = [
  ("브리핑 읽기", "오늘의 이슈를 30초 만에 파악해요"),
  ("내 생각 정리", "질문 3개에 답하며 생각을 정리해요"),
  ("댓글 남기기", "정리한 생각으로 댓글을 남겨요"),
  ("의견 지도 보기", "다른 사람들은 어떻게 생각하는지 봐요"),
  ("1분 설문", "체험해 본 느낌을 알려 주세요"),
];

// ── 동의 ─────────────────────────────────────────────────────────

pub enum ConsentDetail {
  /// The app's static policy document.
  Document(crate::types::DocKind),
  /// Booth-only consent text (title, intro, labelled bullets).
  Text { title: &'static str, intro: &'static str, bullets: &'static [(Option<&'static str>, &'static str)] },
}

pub struct ConsentItem {
  pub label:  &'static str,
  pub detail: Option<ConsentDetail>,
}

pub const CONSENT_ITEMS: [ConsentItem; 5] = [
  ConsentItem { label: "[필수] 서비스 이용약관 동의", detail: Some(ConsentDetail::Document(crate::types::DocKind::Terms)) },
  ConsentItem { label: "[필수] 개인정보 수집·이용 동의", detail: Some(ConsentDetail::Document(crate::types::DocKind::Privacy)) },
  ConsentItem { label: "[필수] 만 14세 이상이에요", detail: None },
  ConsentItem { label: "[필수] 베타 댓글 수집·활용 동의", detail: Some(ConsentDetail::Document(crate::types::DocKind::Privacy)) },
  ConsentItem {
    label:  "[필수] 체험 기록·설문 응답 수집·이용 동의",
    detail: Some(ConsentDetail::Text {
      title:   "체험 기록·설문 응답 수집·이용 동의 (필수)",
      intro:   "PRISM 팀은 서비스를 개선하고 'AI 실증 프로젝트' 수업 결과를 분석하기 위해 아래 정보를 수집·이용해요.",
      bullets: &[
        (Some("수집 항목"), "닉네임, 내 생각 정리 답변과 정리 초안(비공개로 저장한 것 포함), 작성한 댓글, 설문 응답, 이용 기록(단계별 이용 시간, 고른 항목)"),
        (Some("이용 목적"), "서비스 개선, 수업 성과 발표용 통계 분석. 발표에는 개인을 알아볼 수 없는 형태로만 써요."),
        (Some("보관 기간"), "[            ]까지 보관한 뒤 파기해요."),
        (Some("AI 처리"), "정리 초안과 의견 지도를 만들기 위해 답변과 댓글 내용이 [            ]으로 전송돼요."),
        (Some("공개 범위"), "댓글은 다른 참여자에게 보이고 의견 지도에 반영돼요. 내 생각 정리 답변과 설문 응답은 공개되지 않아요."),
        (None, "답변과 댓글에는 이름, 연락처 같은 개인정보를 적지 말아 주세요."),
        (None, "동의하지 않을 수 있지만, 부스 체험(설문 포함)에 필요한 항목이라 동의하지 않으면 체험할 수 없어요."),
        (Some("문의"), "[            ]"),
      ],
    }),
  },
];

// ── 1분 설문 ─────────────────────────────────────────────────────

pub const SURVEY_SECTION_A: &str = "A. 체험 후 느낀 점";
pub const SURVEY_SECTION_B: &str = "B. 사용 경험";
pub const SURVEY_SECTION_C: &str = "C. 여러분의 의견을 남겨 주세요!";

pub const LIKERT: [(&str, &str); 5] = [
  ("q1", "1. 브리핑이 한쪽 입장에 치우치지 않았다고 느꼈다"),
  ("q2", "2. 질문에 답하다 보니 이 이슈에 대한 내 생각이 더 분명해졌다"),
  ("q3", "3. 평소보다 내 의견을 꺼내는 게 덜 부담스러웠다"),
  ("q4", "4. 나와 다른 입장이 왜 그렇게 생각하는지 이해하게 됐다"),
  ("q5", "5. 이 이슈에 대해 누군가와 더 이야기해 보고 싶어졌다"),
];

pub struct ChoiceQuestion {
  pub id:      &'static str,
  pub section: char,
  pub text:    &'static str,
  pub options: &'static [&'static str],
  pub other:   Option<&'static str>,
}

pub const CHOICES: [ChoiceQuestion; 5] = [
  ChoiceQuestion { id: "q6", section: 'B', text: "6. 추천된 선택지와 댓글 초안이 내 생각과 맞았나요?", options: &["잘 맞았다", "고쳐서 썼다", "안 맞아서 직접 썼다", "초안을 쓰지 않았다"], other: None },
  ChoiceQuestion { id: "q7", section: 'B', text: "7. 가장 헷갈리거나 불편했던 단계는?", options: &["시작(닉네임·동의)", "브리핑", "생각 정리", "댓글·의견 지도", "없음"], other: None },
  ChoiceQuestion { id: "q8", section: 'B', text: "8. 모든 시사 이슈가 이렇게 정리되어 있고, 어떤 이슈든 이런 방식으로 생각을 정리해 댓글을 남길 수 있다면 어떨 것 같나요?", options: &["꼭 쓸 것 같다", "필요할 때 가끔 쓸 것 같다", "지금 보는 뉴스·커뮤니티로 충분하다", "잘 모르겠다", "안 쓸 것 같다"], other: None },
  ChoiceQuestion { id: "q9", section: 'C', text: "9. 평소 시사 이슈에 내 의견을 말하거나 댓글을 남기는 편인가요?", options: &["자주", "가끔", "거의 안 함"], other: None },
  ChoiceQuestion { id: "q10", section: 'C', text: "10. Prism에서 딱 하나만 고쳐야 한다면 무엇을 고치면 좋을까요?", options: &["브리핑을 더 짧고 쉽게", "질문·추천 선택지", "댓글 쓰기", "다른 의견 보기(의견 지도)", "화면 디자인·글씨"], other: Some("기타 (직접 입력)") },
];

pub const FREE_TEXT: &str = "11. 마지막으로 하고 싶은 말 한마디! (선택)";
pub const FREE_PLACEHOLDER: &str = "응원, 아쉬운 점 모두 환영해요";
