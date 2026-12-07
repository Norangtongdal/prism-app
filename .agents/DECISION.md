---
project: prism-ui
created: 2026-10-08
updated: 2026-12-07
---

# Decisions

## DEC-261207-booth-parity-493d — 부스 대응 화면은 부스의 색·크기·굵기·간격을 따른다

- **Date**: 2026-12-07
- **Status**: Active. `DEC-261207-opinion-map-colour-audit-16c9`를 대체한다(그 규칙 (a)(b)(c)와 적용 내역을 아래로 흡수). `DEC-261207-opinion-map-sheet-dim-048d`·`DEC-261207-opinion-map-inline-comments-38d8`의 동작 결정은 그대로 둔다.

### Context (배경)

[Fact] 사용자가 2026-12-07 세 번에 걸쳐 범위를 넓혔다: "다른곳에도 색상 처리안되어있는거 확인하고 적용" → "점검 범위를 전체로 확대" → "크기,굵기,간격도 부스에서 쓰인대로". 부스는 이 브랜치의 시각 기준이다.

[Fact] 앱은 Figma에서 옮긴 타입 토큰(`--prism-font-*`, `--prism-line-*`)을 쓰고 부스는 자체 유틸리티(`bt-t11`…`bt-t22b`, `bt-c-*`)를 쓴다. 크기·굵기·줄높이·간격이 요소별로 어긋나 있었다(예: 지도 요약 줄 16→14, 버블 이름 13→12, 푸터 12→11, 묶음 시트 카운트 규칙 없음, 시트 라벨 700→500, 댓글 닉네임 16/700→14/500).

[Fact] 사용자 답변(2026-12-08): 부스에 대응 화면이 없는 곳을 어떻게 할지 묻자 "앱 전체를 역할별로"라고 답했다. 선택지 설명은 "부스에 없는 화면도 제목·라벨·본문·버튼·목록 행처럼 역할이 같으면 부스 스타일로 바꿔요. 앱 전체가 부스처럼 보이지만 바뀌는 곳이 많아요. 공통 토큰과 기존 Figma 기준 테스트·결정 기록도 함께 고쳐요."였다. 역할 표는 다음 라운드에 반영한다.

### Decision (결정사항)

1. 부스 값이 이전 Figma 기반 앱 값보다 우선한다. 대상은 색(text/background/border), font-size, line-height, font-weight, margin/padding/gap, 컨트롤·아바타·요소 크기다. 모든 값에 booth.css·부스 마크업의 file:line을 붙인다(`.agents/067.todo.spec.md`의 배치별 감사 표).
2. 부스 대응이 없는 시트(6-4 결과·분류 수정·지도 읽기)의 작은 섹션 h3는 e31c916 규칙을 따라 브랜드 색을 쓴다(이전 규칙 (b) 흡수). 색 규칙이 아예 없던 클래스는 기존 앱 안내 패턴의 색만 빌린다(규칙 (c), `.comment-toned-banner` ← `.comment-tone-controls`).
3. 공유 클래스가 대응 없는 화면까지 바꾸면 부모 선택자로 대응 화면에만 스코프한다(`.issue-detail-head .briefing-tabs .tab`, `.opinion-issue-header .eyebrow`). 역할이 같은 전역 토큰은 부스 값으로 바꿀 수 있고, 그때 소비 화면 목록과 고정 테스트·DEC를 함께 갱신한다. 부스 값과 같은 토큰이 이미 있으면 그것을 쓴다. 대응 없는 화면의 개별 선택자는 역할 표가 나온 뒤 다음 라운드에 바꾼다.
4. 44px 터치 타깃·포커스 링은 부스가 더 작아도 유지한다(예: `.comment-menu-item` min-height 44, 부스 실효 56).
5. 진행은 배치 1~5(이슈 헤더·탭·의견 지도 / 댓글 / 브리핑 / 생각 기록 / 공유 조각)로 나눠 각각 커밋하고, 대응 없는 화면은 역할 표를 받은 다음 라운드에 배치 6+로 처리한다. 배치 1(3edf65b), 배치 2(c307c55) 완료.
6. 구조·모서리·그림자·문구·없는 아이콘·목록 마커·버블 배치 알고리즘은 이번 범위가 아니다. 시트 손잡이(56×36 버튼 vs 부스 36×4 바), 로드 버튼(primary vs 링크), 메뉴 컨테이너(플로팅 팝업 vs 시트 목록)는 kept-structural로 남긴다.

### Consequences (영향)

- Python `BoothMapParityTest`·`BoothCommentsParityTest`가 배치 1·2의 부스 값을 고정하고, `test_comment_menus_use_the_floating_elevation`은 부스 패딩·타입을 고정하도록 바뀌었다.
- 실측(390×844): 헤더 카테고리 14/20/500·제목 18/26/700·출처줄 12/18, 탭 14/20/500, 지도 요약 14/20/500, 버블 12/18/500, 푸터 11/19/tertiary, 묶음 시트 패딩 4/20/16·카운트 12/18·라벨 12/18/500·본문 14/20, 댓글 닉네임 14/20/500 #454342·시간 12/18·배지 11/19·입력창 14/20/9-14.
- 배치 3~5(브리핑·생각 기록·공유 조각)와 수정/삭제 시트 본문 타입이 남아 있다. 대응 없는 화면은 역할 표를 받은 다음 라운드에서 역할별 부스 스타일로 바꾼다.

### Alternatives (대안)

- 전역 토큰을 부스 값으로 재정의: 사용자가 "앱 전체를 역할별로"로 승인했으므로 이제 허용한다. 대신 소비 화면 목록과 고정 테스트·DEC를 같이 갱신한다.
- 시트 크롬·메뉴를 부스 구조로 재작성: 구조 변경이라 이번 범위(색·크기·굵기·간격)를 넘어 제외한다.


### Role mapping (배치 6~12, 2026-12-08 갱신)

- 부스 대응 화면은 부스 값을, 대응 없는 화면은 역할이 같은 부스 요소를 쓴다. 세부 표는 `.agents/067.todo.spec.md`의 배치 1~12 감사 표가 단일 기준이다.
- counterpart-shared(부스가 앱 화면을 그대로 렌더): 닉네임(부스 NicknameStep이 앱 `Nickname` 컴포넌트를 렌더), 동의·약관과 문서(ConsentStep `bt-consent-doc`, `screens.rs:132`). 이 화면들의 스타일을 바꾸면 부스 데모도 함께 바뀐다(x-booth로 확인). 스플래시는 **부분 공유**다: 부스는 자체 `bt-splash` 섹션(`screens.rs:22`)을 그리고 `.splash-wordmark`/`.splash-slogan`만 앱과 공유한다.
- 토큰: `--prism-line-title-14` 26→20(홈 카드 제목이 같은 커밋에서 title-16으로 이동), `--prism-line-body-15-medium` 20→22(문서 절 제목), 신규 `--prism-color-error-surface` #fff5f5(오류 배너), `--prism-color-bg-input` #f6f6f8(인증·닉네임 입력). 소비 화면은 spec 표의 “영향” 열에 적었다.
- kept-structural: 로그아웃 버튼(앱 전용 44px·14/20·radius 12 컴팩트 컨트롤, 부스 `bt-btn`은 전폭 52px CTA), 시트 손잡이 바(36×4 vs 56×36 버튼), 그룹 댓글 로드 버튼(primary vs 링크), 댓글 메뉴 팝업(시트 목록 vs 176px 팝업), 삭제 확인 다이얼로그, 아이콘 칩 카드(108×96 vs 라벨 필), related type-row/아이콘, 버블 배치. 모서리·그림자·문구·없는 아이콘은 부스와 다르게 유지한다.
- a11y 갭(유지): `.home-attendance-button` 36, `.select-all` 36, `.summary-sources a` 36, AI 링크/토글 40, `.activity-thought-item`·`.activity-comment-body` 최소 높이 없음. 앱이 이미 만족하는 44px 타깃·포커스 링은 유지.
- sub-AA(DEC-009, 새 승인 없음): brand `#6478ff`/white ≈3.7:1, white/brand ≈3.7:1, brand/brand-subtle ≈3.2:1, tertiary `#a9a7b1`/white ≈2.4:1, danger `#e5484d`/white ≈3.9:1, danger/#fff5f5 ≈3.6:1.

## DEC-261207-numbered-situation-96c6 — 30초 상황 정리를 번호 목록으로 보여 준다

- **Date**: 2026-12-07
- **Status**: Active. Supersedes the two-paragraph rendering of `DEC-261126-briefing-stakeholder-copy-7e2a` and the two-line `facts` rendering of `DEC-261124-briefing-redesign-4a1c`. The screen order, heading, question, impacts, and fallbacks stay as decided there.

### Context (배경)

[Fact] 사용자 요청(2026-12-07): "브리핑 30초 상황정리도," "1" "2" "3" "이런 번호 매긴 정리로 바꿔줘"

[Fact] 사용자가 고른 항목은 "세 항목으로 새로 구성 (Recommended)"이다: "1 무슨 일이 있었나, 2 어디까지 번졌나, 3 지금 어떤 대응 중인가로 나눠요. API의 생성 형식과 읽기 규칙, 앱(일반 브리핑과 부스)을 같이 바꿔요. 8187은 지금 있는 두 문장을 사실을 더하지 않고 세 항목으로 나눈 뒤 운영 D1에 넣어야 해요. 이 작업은 준비를 마친 뒤 따로 승인받을게요."

[Fact] prism-api `DEC-261207-numbered-situation-96c6`가 생성 형식(사건·확산 범위·현재 대응 세 항목)과 읽기 규칙(저장된 두 항목도 그대로 내보내고, 소제목 개수가 맞지 않으면 소제목만 뺀다)을 정했다.

### Decision (결정사항)

- 일반 브리핑의 "30초 상황 정리"는 항목을 `<ol>`/`<li>` 번호 목록으로 렌더한다. 제목 문구와 위치는 그대로 두고, 항목마다 역할 라벨 없이 번호만 보여 준다.
- 새 브리핑은 세 항목(사건 → 확산 범위 → 현재 대응)을 1, 2, 3으로 보여 준다. 예전 캐시의 두 항목은 그대로 1, 2로 보여 준다. `facts`가 없으면 `body` 앞 두 항목을 같은 번호 목록으로 쓴다.
- 부스 브리핑의 `facts`도 번호 목록이다. 항목에 `fact_titles`가 있으면 그 소제목을 같은 번호 항목 안, 본문 위에 둔다. 질문·facts·impacts가 모두 없을 때 쓰는 한 줄 요약 폴백은 번호 없는 문단으로 남긴다.
- 나머지 브리핑 화면(순서, 제목, 질문, 영향 카드)은 바꾸지 않는다.

### Consequences (영향)

- E2E C-11은 시드의 세 항목 번호 목록을, C-14는 본문 두 항목 번호 목록을 확인한다. 부스 번호 목록은 X-08을 추가해 확인한다.
- 디버그 샘플은 사실을 더하지 않고 첫 문장을 사건과 확산으로 나눠 세 항목으로 바꿨다.
- 이미 저장된 두 항목 브리핑은 다시 생성하지 않는다. 8187은 prism-api의 운영 D1 패치로 세 항목이 됐다.

### Alternatives (대안)

- 두 문단에 번호만 붙이기: 사건과 확산을 따로 읽을 수 없어 사용자가 고른 세 항목 구성을 택했다.

## DEC-261207-opinion-map-colour-audit-16c9 — 의견 지도 흐름의 빠진 강조 색을 부스 기준으로 채운다

- **Date**: 2026-12-07
- **Status**: Superseded by DEC-261207-booth-parity-493d. (부스 값 우선·색 규칙 (a)(b)(c)·중립 회색/굵기/간격 범위 밖 조항은 새 결정이 흡수했다.)

### Context (배경)

[Fact] 사용자 요청(2026-12-07): "다른곳에도 색상 처리안되어있는거 확인하고 적용" — 앞선 "일단 대부분 구현되어있는데, 강조 표시에 색상이 안들어가있네"와 e31c916(묶음 시트 라벨) 뒤에 의견 지도 흐름 전체를 보라는 요청이다.

[Fact] 부스는 강조를 브랜드 색으로 칠한다: 선택 버블 이름·퍼센트는 흰색(`booth.css:220` `.bt-mbubble.sel .bt-n, .bt-mbubble.sel .bt-pct`), 묶음 시트 라벨은 `bt-c-brand`(`booth.css:41`, issue.rs:560·562), '내 댓글' 배지·링크 버튼도 브랜드 계열이다. 앱은 버블 라벨을 `--prism-color-text-primary`, 퍼센트를 브랜드로 덮어써서 보라 배경 위에 어두운 글자/같은 색 퍼센트가 남았고(`opinion-map.css:30-31`), 6-4·분류 수정·지도 읽기 시트의 h3는 회색이었다.

### Decision (결정사항)

1. 색 판정 규칙: (a) 부스가 같은 역할의 요소를 강조색(brand/on-brand/brand-subtle)으로 칠하면 앱은 같은 `--prism-color-*` 토큰을 쓴다. (b) 부스 대응이 없는 의견 지도 시트(6-4 결과·분류 수정·지도 읽기)는 e31c916의 라벨 규칙을 따라 작은 섹션 h3를 브랜드로 칠한다. (c) 색 규칙이 아예 없는 클래스는 기존 앱 안내 패턴의 색만 빌려 온다.
2. 적용: 선택 버블 라벨·퍼센트 → `--prism-color-text-on-brand`(부스 흰색), `.map-intersection-sheet h3`·`.map-correction-sheet h3` → `--prism-color-brand`(규칙 b), `.comment-toned-banner` → `--prism-color-text-secondary`(바로 아래 `.comment-tone-controls` 색, comments.css:99).
3. 유지(근거 있음): 6-4 결과 시트의 묶음 제목(`.map-intersection-sheet .map-intersection-title`, `opinion-map.css:108`)은 `78c22eb fix<app>: match Figma raster drift on the 5-16, 6-4, 5-7 and bottom-nav screens`가 Figma에 맞춰 text-primary로 둔 값이라 바꾸지 않는다. 버블 dim 상태(`--prism-color-text-tertiary`), 공통 동의점 패널, '내 댓글' 상자, 탭 색(부스 `.bt-tab`과 동일한 tertiary/primary)도 그대로 둔다.
4. 중립 회색 차이는 손대지 않는다: 부스가 `bt-c-strong`/`bt-c-ter`를 쓰는 곳(지도 요약 줄, 묶음 댓글 닉네임, 푸터)은 앱이 primary/secondary를 쓰지만 강조색이 아니므로 이번 규칙 대상이 아니다.
5. `.comment-toned-banner`는 댓글 탭과 묶음 시트가 함께 쓰는 공유 클래스다. 색만 추가하므로 댓글 탭의 톤 안내도 회색 안내문이 된다(크기·여백 변화 없음).

### Consequences (영향)

- Python 테스트가 세 시트 h3의 브랜드 색, 선택 버블의 on-brand, 톤 배너의 안내 색을 고정한다(`test_map_sheet_section_labels_use_the_brand_colour`, `test_selected_bubble_text_uses_the_on_brand_token`, `test_tone_banner_uses_the_notice_colour`).
- 실측(390×844): 선택 버블 채움 `rgb(100, 120, 255)`, 라벨·퍼센트 `rgb(255, 255, 255)`; 세 시트 h3 `rgb(100, 120, 255)`; 톤 배너 `rgb(115, 113, 124)`.
- 굵기·크기·간격·문구·아이콘은 그대로다. 부스의 500 굵기와 앱의 700 차이는 이번 범위 밖이다.

### Alternatives (대안)

- 부스의 중립 회색 토큰(strong/ter)까지 전부 맞추기: 사용자가 지적한 '강조 색'이 아니고 화면 전체 대비가 바뀌어 제외한다.
- 6-4 시트 제목도 브랜드로: Figma 대조 커밋(78c22eb)이 정한 값을 뒤집게 되어 제외한다.

## DEC-261207-opinion-map-inline-comments-38d8 — 묶음 시트의 '이 묶음의 댓글 보기'는 같은 시트에서 댓글을 펼친다

- **Date**: 2026-12-07
- **Status**: Active. `DEC-261207-opinion-map-sheet-dim-048d`(딤·행 lift) 위에 얹는다. 댓글 탭의 클러스터 필터 코드는 남겨 두되 지도에서 더 이상 설정하지 않는다.

### Context (배경)

[Fact] 사용자 요청(2026-12-07): "의견 지도 -> 버블 클릭 -> 이 묶음의 댓글 N개 보기 버튼 누를 경우에도 이렇게 바로 보여줬으면 좋겠음" — 첨부한 부스 STEP 4/5 캡처는 시트가 92%로 펼쳐지고, 헤더(묶음 이름·댓글 수·%·핵심 주장·주요 이유) 아래에 전체 폭 구분선과 읽기 전용 댓글 행(아바타·닉네임·상대 시간·본문)이 이어지는 모습이다. 버튼은 사라져 있다.

[Fact] 부스는 `src/booth/issue.rs:567` (`bt-group-comments`) `group_sheet`가 버튼을 누르면 `load_group_comments`로 그 묶음 댓글을 같은 시트에 채운다(`comment_card(c, false)`: 반응·답글·메뉴 없음, `:135-157`). 앱은 `GroupDetailSheet`의 `on_comments`가 `show_comments.run(Some(group.name))`을 불러 댓글 탭 클러스터 필터를 걸고 화면을 옮겼다(예전 F-09).

### Decision (결정사항)

1. `GroupDetailSheet`가 자기 상태로 댓글을 가져온다. 버튼 탭 → `api::fetch_comments(article_id, token, CommentSort::Diverse, true)` 한 번(API는 루트 댓글을 전부 돌려주고 페이지 나눔이 없다), 결과에서 `!deleted && cluster == group.name`만 남긴다. 버튼은 하나의 고정 노드로 두고 라벨만 바꾼다 — 로딩이면 "불러오는 중…", 실패면 "다시 불러오기", 그 밖에는 "이 묶음의 댓글 N개 보기". `disabled` 대신 `aria-disabled`를 쓰고 재진입은 `load`의 로딩 가드가 막아, 포커스가 `<body>`로 떨어지지 않는다. 성공하면 목록이 버튼 자리를 대신하고 시트가 `is-expanded`(92dvh)로 펼쳐진다. 빈 결과는 "이 묶음의 댓글을 찾지 못했어요." 한 줄이다.
2. 응답이 오기 전에 시트가 닫히면(×·딤·6-4 스위치·뒤 탭) `is_disposed()`로 확인하고 신호를 건드리지 않고 돌아간다. 지연 포커스 콜백도 한 틱 뒤에 실행되므로 그 안에서 다시 확인한다 — 아니면 죽은 `NodeRef`를 읽어 wasm 트랩이 난다(`home.rs:544-556`이 고정한 실패 모드).
3. 선택 규칙은 `Comment.cluster == group.name`(예전 앱 경로)이다. 예전 F-09가 댓글 탭의 클러스터 필터로 정확히 `group.count`개를 확인했고, 같은 조건이면 앱이 그 묶음에 대해 보여 주던 댓글과 같아진다. 부스의 `comment_ids`는 부스 지도 응답이 id만 들고 있어서 쓰는 방식이다.
4. 데이터 의미는 댓글 탭 기본값을 유지한다: 정렬 Diverse(클러스터 필터가 강제하던 값), AI 톤 필터 ON, 루트 댓글만, 삭제 댓글 제외. 본문 표시도 탭과 같다(`components/comments.rs:176-198`): `toned`면 "다른 시각을 고려해 톤다운된 댓글이에요" 배너, 톤 플래그면 "공격적인 표현이 포함되어 숨겨졌어요." 안내와 '허용 범위 내 보기' 버튼을 두고, 펼치면 "AI가 표현을 다듬어 보여주고 있어요" + '다시 숨기기'와 함께 `toned_body`를 보여 준다. 나머지는 `body`를 `pre-line`으로 보여 준다. 이 토글은 내용 표시 전환이지 댓글 동작이 아니다.
5. 행은 읽기 전용이다. 앱 토큰과 기존 헬퍼만 쓴다: 아바타는 `.comment-avatar`(components.css:11), 상대 시간은 `components::comments::format_time`, "내 댓글"은 `.comment-mine`, 시간은 `.comment-time`. 반응·답글·수정·신고 메뉴와 푸터는 넣지 않고(톤 표시 토글만 예외), 부스 마크업(`bt-*`)은 가져오지 않는다.
6. 포커스: 목록 컨테이너를 `role="region" aria-label="묶음 댓글" tabindex="-1"`로 두고 성공 직후 포커스를 옮긴다. 포커스가 있던 버튼이 사라져 키보드가 `<body>`로 떨어지지 않게 하려는 것이다.
7. 딤·레이어는 `DEC-261207-opinion-map-sheet-dim-048d` 그대로다(딤 z34, `is-above-dim` 행 z36은 시트가 열린 동안만, 시트 z37). "내 댓글" 상자와 "분류 수정 요청"도 그대로 남는다.

### Consequences (영향)

- F-09가 바뀐다. 예전에는 버튼 탭 뒤 댓글 탭이 `aria-current`이고 탭에 `count`개가 보이는지 확인했다. 이제 의견 지도 탭이 `aria-current`로 남고, 시트가 `is-expanded`이며, 시트 안 `article.map-group-comment`가 버튼 라벨의 N개이고, 버튼이 사라지고, 반응·답글·메뉴 컨트롤이 없고, "묶음 댓글" 영역이 포커스를 받는지 확인한다.
- F-09에 두 사례를 더한다: 댓글 응답을 붙잡은 채 시트를 닫아도 `panicked|disposed|unreachable` 오류 없이 앱이 계속 동작하는지, 500 응답 뒤 포커스가 같은 버튼에 남고 라벨이 "다시 불러오기"인지.
- 댓글 탭의 `cluster_filter`(`comments.rs`, `comments_view.rs`)는 남지만 지도에서 `Some(name)`을 설정하는 곳이 없어 사실상 쓰이지 않는 코드가 된다. 제거는 별도 과제다.
- 디버그 fixture(`?prism-frame=map-group-detail`)는 선택 기사가 없어 버튼이 "다시 불러오기"로 끝난다. 프레임 렌더링은 그대로다.

### Alternatives (대안)

- 댓글 탭으로 이동 유지: 사용자가 "바로 보여줬으면"이라고 했고 부스와 다르므로 제외한다.
- 기존 `CommentCard` 재사용: 반응·답글·메뉴 컨트롤이 함께 붙고 편집·신고 상태가 필요해 읽기 전용 요구와 어긋나 제외한다.
- `group.comment_ids`로 선택: 앱의 댓글 탭이 보여 주던 집합과 다를 수 있어(클러스터 기준) 제외한다.

## DEC-261207-opinion-map-sheet-dim-048d — 의견 지도 묶음 시트에 부스와 같은 전체 딤을 깐다

- **Date**: 2026-12-07
- **Status**: Active. 바꾸는 것은 QA F 목록의 F-07·F-08 동작뿐이다. 토글 노출 규칙(Figma 8010:977·946, DEC-261119-mvp-tier2-4-7c2e)과 6-4 결과 시트(Figma 8010:5497)는 그대로 둔다.

### Context (배경)

[Fact] 사용자 요청(2026-12-07): "의견지도 에서 클릭하면 이렇게 dimm 이 추가되는데 현재 앱/웹 에서는 그게 구현안되어있음 구현좀" — 부스 STEP 4/5 의견 지도 캡처는 버블을 누르면 하단 시트가 열리고 화면 전체가 약 40% 검정 딤으로 덮이는 모습이다.

[Fact] 부스 흐름은 `src/booth/ui.rs:130` · `ui.rs:130` `sheet_frame`이 `.bt-dim`(`booth.css:137`, `--bt-overlay`, `z-index:40`)을 깔고 시트를 그 위에 둔다. 앱·웹 의견 지도는 같은 묶음 상세 시트를 딤 없이 띄웠다(변경 전 `.map-detail-sheet`는 `z-index:35`). Leptos 코드베이스 하나가 Tauri 앱과 웹을 함께 서빙하므로 한 변경으로 둘 다 적용된다.

[Fact] 6-4 토글 행은 버블을 선택했거나 6-4 모드가 켜져 있을 때만 보인다(`.agents/DECISION.md:558`, Figma 8010:977·946). 딤이 화면 전체를 덮으면 이 행을 누를 수 없어 6-4 비교로 들어갈 길이 막힌다.

[Fact] 사용자가 "토글 행만 딤 위로 (Recommended)"를 골랐다: 딤은 헤더·탭·버블 등 나머지를 모두 덮고, '공통 교차점 보기' 행만 밝게 남겨 지금처럼 누를 수 있게 한다. 이때 딤을 누르면 시트가 닫힌다는 부스 동작도 함께 수용했다.

### Decision (결정사항)

1. 묶음 상세 시트가 열릴 때(`selected_group`이 `Some`) `GroupDetailSheet`가 전체 화면 딤 `.map-detail-dim`을 시트 앞에 함께 렌더한다. `position:fixed; inset:0; z-index:34; background:var(--prism-color-bg-overlay)` — 부스와 같은 40% 토큰(`design-system.css:15`)이다.
2. `.map-detail-sheet`는 `z-index:37`. 토글 행의 lift(`position:relative; z-index:36`, 페이지와 같은 불투명 `--prism-color-surface` 전폭 배경)는 **묶음 시트가 열려 있을 때만** 붙는 `is-above-dim` 상태 클래스에 두고, 기본 `.map-common-toggle-row` 규칙은 develop 그대로 둔다. 그래야 시트가 열린 동안만 행이 딤 위에서 밝게 남고, 6-4 모드에서는 고정된 결과 시트(`z-index:30`)가 예전처럼 행을 덮는다. 딤은 앱 크롬·이슈 헤더·탭·타이틀·버블·캡션·공통 동의점·푸터를 모두 덮는다. 펼친 시트(92dvh)는 행 위에 남는다.
3. 딤 탭은 ×와 똑같이 `selected_group.set(None)`으로 닫는다. 그래서 시트가 열린 채 다른 버블을 눌러 내용을 바꾸던 예전 F-08 동작은 사라진다. 토글을 켜면 예전대로 시트가 닫히고 6-4 모드가 시작된다(`e5c2c0a`).
4. 분류 수정 시트 오버레이(`.map-sheet-overlay`, `z-index:50`), 지도 안내 시트, "분류 수정 요청을 보냈어요" 토스트(`z-index:55`)는 이 딤 위에 남는다. 6-4 교차점 결과 시트(`.map-intersection-sheet`, `z-index:30`)는 비모달 그대로이며 딤을 얻지 않는다.
5. a11y: 묶음 시트는 `role="dialog"`을 유지하되 `aria-modal`·`inert`를 쓰지 않는다. 시트 밖의 토글이 의도적으로 조작 가능한 상태라, 화면 나머지를 모달로 선언하면 실제 조작과 어긋난다.

### Consequences (영향)

- F-07은 "딤 없는" 문구를 지우고 딤이 실제로 탭 위를 덮는지(`document.elementFromPoint`)와 토글 행이 딤 위에 있는지 확인한다. F-08은 딤 탭 닫기와 × 닫기를 확인한다.
- H-08/H-09는 시트가 열린 채 스위치를 누른다. 비강제 클릭이 통과하는 것이 행이 딤 위에 있다는 결정적 증거다.
- `tests/test_figma_typography_tokens.py`가 딤 토큰, 34/37 레이어, 그리고 lift가 기본 규칙이 아니라 `is-above-dim`에만 있음을 정적으로 고정한다.
- H-08에 375×667 사례를 더한다. 6-4 결과 시트와 행이 겹치는 구간에서 `document.elementFromPoint`가 결과 시트를 가리켜야 한다(행이 결과 시트를 덮지 않는다는 증거).
- 딤은 이 시트에만 붙는다. 다른 지도 시트(분류 수정·지도 읽는 법)는 이미 자체 오버레이를 갖고 있고, 6-4 결과 시트는 비모달로 남는다.

### Alternatives (대안)

- 토글 행을 시트 안으로 옮기기: Figma 8010:977의 위치와 6-4 진입 흐름을 바꿔야 해 제외한다.
- 딤을 화면 일부에만 깔기: 부스 캡처와 다르고 "전체 딤" 요청을 충족하지 못해 제외한다.
- 묶음 시트를 `SheetDialog` 계약(DEC-015)으로 전환: 이번 요청 범위 밖이고 별도 과제로 남긴다(DEC-015의 시트 계약 항목).
## DEC-261206-booth-demo-gap-031a — 부스 초안과 브리핑을 시연 기준에 맞춘다

- **Date**: 2026-12-06
- **Status**: Active

### Context
11월 28일 부스에서 보여 준 질문과 답을 함께 전달해야 초안이 어떤 선택을 다듬는지 알 수 있다.

### Decision
부스는 이슈 제목과 실제 질문·답을 보낸다. 초안은 ‘저는’으로 시작하는 습니다체 2~3문장, 220자 이내로 요청한다. 부스 댓글은 작성·수정 모두 500자까지다. 사실 제목과 관련 기사 이유가 있으면 표시하고, 코치 팁 꼬리는 가운데에 둔다. 아바타는 기존 사람 아이콘을 32px로 쓴다.

### Consequences
예전 브리핑은 본문과 기사 카드만으로 읽을 수 있다. 일반 앱의 문장틀과 ‘왜냐하면’ 단계, 12월 2일 결정은 그대로 둔다.

### Alternatives
건너뛰기를 생각으로 따로 저장하지 않는다. 사용자가 선택한 대로 행동 이벤트만 유지하며 새 테이블이나 API는 만들지 않는다. 닉네임 화면과 설문 ‘기타’ 칩도 바꾸지 않는다.

## DEC-261202-feedback-round — 태그라인·온보딩, 분야 3개, 자기 언어 초안, 공통 동의점

- **Date**: 2026-12-02
- **Status**: Active

### Context (배경)

[Fact] 부스 피드백 수정 요청에서 사용자가 1(문구·디자인), 2(질문 품질), 3(자기 언어 초안), 5(의견 지도 공통점)를 골랐다. 온보딩 그림은 "기존 캐릭터 + 코드 말풍선", 2·3번은 "일반 앱만", 분야는 "교육, 사회, 과학·기술만"으로 정했다. 부스 AI 초안 댓글 30개 중 고쳐 올린 것은 2개(7%)였다.

### Decision (결정사항)

- **태그라인**: "여러 관점으로, 내 생각을 정리해요"(`onboarding::TAGLINE`). 스플래시, 부스 스플래시, 웹 제목·설명에 적용한다.
- **온보딩 2번 그림**: O/X 팻말 대신 서로 다른 이유 말풍선 3개를 쓴다(효과·비용·영향받는 사람).
- **분야**: 앱 `CATEGORIES`를 사회·과학·기술·교육 세 개로 줄인다(DEC-261202-active-categories). 온보딩 1번의 칩과 문구도 맞춘다.
- **생각 정리 완료 단계**: AI 완성 초안을 없앤다.
  - 고른 답만으로 뼈대 문장을 만들고(`skeleton`), 사용자가 "왜냐하면" 뒤를 직접 쓴다. 앞 단계에서 직접 입력한 글은 미리 채우고, 비워 둬도 올릴 수 있다.
  - AI는 맞춤 질문 1개와 힌트 단어 3개만 준다.
  - 다듬기는 선택 사항이다. 바뀐 단어를 표시하고, 사용자가 "이대로 쓰기"를 눌러야 반영된다.
  - 미리보기는 뼈대를 연하게, 내 말을 진하게 보여 준다.
  - 부스 모드는 이번 변경에서 바꾸지 않는다.
- **의견 지도**: "여러 묶음이 함께 동의하는 점"을 근거 댓글 수·묶음 수와 함께 보여 준다. 동의점이 없으면 아직 찾지 못했다고 그대로 말한다.

### Consequences (영향)

- 저장된 생각 기록의 `draft`는 이제 뼈대와 사용자 문장을 합친 것이다.
- 다듬기와 힌트는 API의 새 라우트가 필요하다. 이전 API에서는 기본 질문·힌트로 대체되고, 다듬기는 "지금은 다듬을 수 없어요"로 표시된다.

### Alternatives (대안)

- 새 일러스트(말풍선 든 똑구리)는 받지 않고, 기존 confident 캐릭터와 코드 말풍선으로 구현했다.

## DEC-261202-booth-mode — `?issue=<id>&booth=1`로 부스 체험 흐름을 연다

- **Date**: 2026-12-02
- **Status**: Active

### Context (배경)

[Fact] 사용자가 배포된 부스 데모(`prism-booth.prism-beta.workers.dev`, 바닐라 JS)를 기준으로 prism-app에 부스 모드를 넣기로 했다. 사용자 결정은 다음과 같다. 진입은 "?issue=<id>&booth=1", 생각 정리는 "부스 고정 트리로 이식", 부가 기능은 미션 안내 + STEP 진행바, 행동 기록(이벤트 로그), 코치 말풍선이다. "다음 방문자 초기화는 잘못 선택"했다고 정정했다. "계약 형태를 맞출 필요는 없고", "선물/이벤트는 구현 X, 이벤트: 로깅만", 설문 제출 뒤에는 "앱 홈으로 이동"한다.

### Decision (결정사항)

- `src/main.rs`는 `?issue=<id>&booth=1`(또는 `booth=true`)이면 앱 셸 대신 `booth::Booth`를 마운트한다. `?issue=`만 있으면 기존 진입 링크 동작을 유지한다.
- 흐름: 스플래시(부스 pill) → 앱 닉네임 화면 재사용 → 부스 동의 5항목(체험 기록·설문 동의 포함) → 미션 안내 → 브리핑(STEP 1/5) → 내 생각 정리 시트 → 댓글 → 의견 지도 → 1분 설문 → 앱 홈.
  - 브리핑·출처는 API 이슈 데이터를 쓴다.
  - 생각 정리 트리, 설문 문항, 미션, 동의 문구, 확인 노트, 지도 중앙 라벨은 `src/booth/content.rs`에 정적으로 담는다. 이 콘텐츠는 AI 부정행위 이슈용이다.
- 생각 정리 초안은 기존 `/v1/ai/thought-draft`에 요청하고, 3초 안에 응답이 없거나 fallback이 오면 부스 예비 문장틀을 쓴다.
  - 저장은 기존 `POST /v1/me/thoughts` v2 페이로드로 한다. 1단계는 `custom`, 2·3단계의 '모르겠어요' 행은 API의 `아직 모르겠어요` 키워드와 단서로 바꾼다.
- 댓글은 평면 목록, 내 댓글 수정·삭제, 10초 새로고침으로 구성한다. 의견 지도는 부스 버블 배치를 쓰고, 미반영·미완성 상태에서는 3초, 그 밖에는 15초마다 새로고침한다.
- 설문 답변과 행동 이벤트는 prism-api `POST /v1/booth/{issueId}/survey|events`로 보낸다. 이벤트는 8개가 쌓였을 때, 8초마다, 단계 이동 시, 화면이 가려질 때 전송한다.
- 선물 단계와 완료 요약 화면은 없다. 설문을 제출하면 `prism-onboarded` 표시를 남기고 `/`(앱 홈)으로 이동한다. 미션의 '1분 설문' 부제는 "체험해 본 느낌을 알려 주세요"로, 동의 문구의 "(설문과 선물 포함)"은 "(설문 포함)"으로 바꿨다.
- 진행 상태는 기기 localStorage `prism-booth-v1-<issue>`에 남겨 새로고침해도 이어진다. 다음 방문자 초기화 절차는 넣지 않는다.
- 스타일은 `booth.css`에 `bt-` 접두사로 분리해 기존 화면에 영향을 주지 않는다. 아이콘은 앱 아이콘을 `currentColor` 마스크로 재사용하고 새 자산은 추가하지 않는다.

### Consequences (영향)

- 닉네임은 앱·API 계약에 따라 2~10자다. 부스 데모는 12자였다.
- 부스 데모는 첫 방문자를 위해 예시 댓글 15개를 시드했다. 이 앱 모드는 시드하지 않으므로 의견 지도는 해당 이슈에 공개 댓글이 15개 모여야 묶음을 보여 준다. 운영 데이터 준비는 별도 승인 사항이다.
- 정적 콘텐츠는 AI 부정행위 이슈 전용이다. 다른 이슈 id로 부스 모드를 열면 생각 정리 질문이 브리핑과 맞지 않는다(Risk).

### Alternatives (대안)

- 앱 v2 AI 적응형 시트를 재사용하는 안은 사용자가 고정 트리를 택해 제외했다.
- 선물 1회 지급과 완료 요약 화면은 사용자 결정으로 제외했다.

## DEC-261128-remove-applies-to-ce2f — 브리핑의 '나도 해당될까?' 기능을 제거한다

- **Date**: 2026-11-28
- **Status**: Active

### Context (배경)

[Fact] 사용자 결정에 따라 `applies_to` 생성·검증·조회·화면 표시를 제거한다. 이는 DEC-261124-briefing-redesign-4a1c 중 해당 기능에 관한 결정만 대체한다.

### Decision (결정사항)

`applies_to`를 생성, 응답, 렌더링하지 않는다. 기존 캐시의 키는 읽을 때 무시하며 D1 행은 수정하지 않는다. 질문, 30초 상황 정리, 영향 칩과 세 설명 상자, 폴백 및 나머지 브리핑 필드는 유지한다. DEC-261124-briefing-redesign-4a1c의 다른 결정은 계속 적용한다.

### Consequences (영향)

기존 앱 모델은 해당 키가 있는 캐시를 계속 읽을 수 있고, 서버 응답과 새 앱 모델은 해당 키를 노출하지 않는다.

### Alternatives (대안)

해당 없음.

## DEC-261126-briefing-stakeholder-copy-7e2a — 브리핑 질문·30초 상황 정리·영향 카드를 '누구에게' 기준으로 다듬는다

- **Date**: 2026-11-26
- **Status**: Active. Supersedes the wording and chip semantics of `DEC-261124-briefing-redesign-4a1c` for the 오늘의 질문, 30초 상황 정리, and 영향 카드 copy only; the screen order, fallbacks, and hidden sections stay as decided there. The 나도 해당될까? portion is superseded by DEC-261128-remove-applies-to-ce2f.
- 신규 `facts` 개수만 Superseded by DEC-261207-numbered-situation-96c6.

### Context (배경)

[Fact] 사용자 요청(2026-11-26): ① 오늘의 질문은 '~해요?'가 아니라 '~할까요?/~일까요?'로 끝낸다. ② 30초 상황 정리는 두 문단 구조를 그대로 두되 1문단은 "무슨 일이 있었고 어디까지 번졌나", 2문단은 "지금 어떤 대응 중인가"를 쓴다. ③ 제목은 "나에게는 어떤 영향이 있을까요?" → "누구에게 어떤 영향이 있을까요?", 안내는 "나와 가까운 상황을 골라 보세요." → "궁금한 사람을 골라 보세요.", 칩은 이해관계자(수험생 / 대학생 / 이미 합격한 사람 / 시험을 앞둔 학생)이고 세 칸은 그 사람 입장 문장으로 쓴다.
[Fact] 요청의 예시(세무사 시험 부정행위)는 설명용 예시이며, 실제 문장은 공급된 출처에 근거해야 한다.

### Decision (결정사항)

- 영향 카드 제목은 "누구에게 어떤 영향이 있을까요?", 안내는 "궁금한 사람을 골라 보세요.", 칩 그룹의 접근 이름은 "궁금한 사람"이다. 세 칸 제목(달라질 수 있는 점 / 걱정될 수 있는 점 / 아직 모르는 점)과 첫 칩 기본 선택, `aria-pressed`는 그대로다.
- 칩은 `impacts[].situation`이며 이제 사람/집단 이름이다. prism-api는 라벨이 짧은 명사구인지(문장·절·숫자 형태 거부)만 기계적으로 검사하고, 사람/집단 여부와 세 칸의 '그 사람 입장' 여부는 프롬프트의 예시·금지 목록과 편집 검토로 확인한다. 기계 검증으로 주장하지 않는다.
- 30초 상황 정리는 여전히 `facts` 두 항목을 두 `<p>`로 렌더한다. 생성 계약은 1~2문장 문단이고, 1문단은 사건과 확산, 2문단은 대응이다. 현재 배포된 파서는 항목당 한 문장만 읽으므로, 배포 전 기존 20개 캐시 패치는 문단당 한 문장으로 준비했다. 예전 캐시의 단문 두 줄 폴백은 그대로 읽힌다.
- 오늘의 질문 문구 규칙은 서버 계약이다(prism-api `briefing.question`, `-ㄹ까요?` 형태). 앱은 문구를 만들지 않는다.
- "나도 해당될까?"(`applies_to`) 부분은 DEC-261128-remove-applies-to-ce2f에 의해 대체되었다.

### Consequences (영향)

- E2E C-11은 두 문단 문구, C-12는 새 제목·안내·이해관계자 칩, C-14는 새 제목으로 조정했다.
- 디버그 프레임 샘플(`briefing_data.rs`)과 prism-api e2e 시드도 새 계약 모양으로 바꿨다.
- 이미 생성된 브리핑 캐시는 서버의 20개 한정 갱신 작업 전까지 예전 문구로 보인다(별도 승인).

### Alternatives (대안)

- 앱에서 질문·문단·칩을 다시 쓰기: 생성 계약이 서버에 있으므로 기각.
- "나도 해당될까?"를 이해관계자 섹션에 합치기: 요청에 없어 기각(유지).

## DEC-261124-activity-nav-5b3c — 하단 메뉴에 '내 활동' 탭을 추가한다

- **Date**: 2026-11-24
- **Status**: Active. Supersedes the MVP D2 two-item bottom navigation (피드 · 설정) in `src/components/bottom_nav.rs`.

### Context (배경)

[Fact] 활동 화면(저장한 이슈·내 댓글·생각 기록)은 `ActivityTabs` 탭 줄(`src/records.rs`)로만 이동할 수 있었고, 하단 메뉴에는 진입점이 없었다(DEC-261124-thought-v2-edit-7d1b Consequences).
[Fact] 사용자 결정(2026-11-24): "하단 메뉴에 '내 활동' 탭 추가", 순서 피드 · 내 활동 · 설정.

### Decision (결정사항)

- 하단 메뉴는 피드 · 내 활동 · 설정 순서다. 내 활동은 `Screen::Saved`(저장한 이슈)로 연다. 활동 탭 줄의 첫 탭이므로 기본 탭이다.
- 내 활동 항목은 `Saved`, `ActivityComments`, `Thoughts` 중 하나가 열려 있으면 선택 표시(`aria-current="page"`)다.
- 세 항목 모두 `aria-label`을 둔다. 선택되지 않은 항목의 글자는 CSS로 숨기므로 접근 이름이 필요하다.
- 화면 이동은 기존 `request_navigation`을 거친다. 생각 기록 수정 중 나가면 작성 중 나가기 확인이 뜬다(draft guard).
- 로그인 전 활동 화면의 빈 상태(로그인 안내)는 바꾸지 않는다.

### Consequences (영향)

- 하단 메뉴가 세 항목으로 늘었다. 폭 350px에서 선택 항목 112px, 나머지 66px로 맞는다.
- E2E B-11은 두 항목 기대를 세 항목으로 조정했다. U-01~U-04를 추가했다.
- 이 변경은 앱 재배포(0.3.6)가 필요하다. 릴리스 승인은 아직 없다.

### Alternatives (대안)

- 설정 안에 활동 진입점 두기: 자주 쓰는 기록 화면에 두 번 탭해야 해서 기각.
- 기본 탭을 생각 기록으로 두기: 사용자가 저장한 이슈를 먼저 보도록 탭 순서를 따랐다.

## DEC-261124-thought-v2-edit-7d1b — 저장된 v2 생각 기록은 v2 전용 편집기로 고친다

- **Date**: 2026-11-24
- **Status**: Active. Extends DEC-261124-thought-v2-3f8a (the v2 sheet). Legacy v1 records keep the existing editor unchanged.

### Context (배경)

[Fact] prism-api `20a269b`(develop, Worker `0ea4b5c8-…`)는 `PATCH /v1/me/thoughts/:id`에 완전한 v2 payload를 받고, legacy payload를 v2 기록에 보내면 `400 invalid_input`을 돌려준다(README v2 edit 계약). 예전 편집기는 v2 기록을 legacy payload로 저장해 `thought_v2`를 지웠다.
[Fact] 사용자 결정(2026-11-24): "v2 전용 편집기로 대체". v2 기록은 새 편집기, v1 기록은 기존 편집기.

### Decision (결정사항)

- v2 기록(`thought_v2` 있음)은 읽기 화면을 쟁점·생각 확장·입장 구체화·정리 초안 순서로 보여 주고, 수정하기는 v2 편집기를 연다.
- v2 편집기는 쟁점(1단계 선택지 + "아직 잘 모르겠어요" + 직접 입력), 2·3단계 글, 정리 초안을 고친다. 저장은 `issue_id`와 완전한 `thought_v2`만 `PATCH`로 보낸다.
- 2·3단계 키워드와 단서는 처음 고른 값을 그대로 보여 주며 바꿀 수 없다. 그 선택지는 생성 시점의 AI 응답이라 저장돼 있지 않다.
- 1단계 선택지는 이슈의 `thought_start.issues`를 저장 시점에 다시 읽는다. 저장된 선택이 목록에 없으면 칩으로 남겨 재저장이 가능하게 한다.
- 검증은 생성과 같다: 1단계 1자 이상(선택지 32자, 직접 입력 80자), 2·3단계 키워드 또는 글 중 하나 이상, 글 500자, 정리 초안 1~500자.
- v1 기록은 legacy payload와 기존 화면을 그대로 쓴다.

### Consequences (영향)

- 활동 화면의 진입점이 릴리스 빌드에 없다(하단 메뉴는 피드·설정뿐이고, `Screen::Thoughts`를 여는 곳은 탭 줄뿐). 따라서 사용자는 아직 이 편집기에 도달할 수 없다. 진입 경로는 별도 결정이 필요하다.
- 디버그 활동 프레임은 세션 복원을 건너뛰어 예전부터 로그인 빈 화면만 보였다. 디버그 빌드의 활동 픽스처 프레임에만 자리표시자 토큰을 준다(`src/app.rs`). 서버 호출은 픽스처 경로에서 일어나지 않는다.
- E2E: T-01~T-05 추가. T-05는 API 계약(v2 PATCH 200, legacy PATCH 400)을 직접 확인한다.

### Alternatives (대안)

- 예전 편집기를 v2 기록에서 계속 쓰기: 저장 때 `thought_v2`가 지워져 기각.
- 2·3단계 키워드를 다시 고르게 하기: 선택지를 저장하지 않아 재생성 없이는 불가능해서 기각.
- 서버가 legacy 저장을 허용하고 v2를 보존하기: API 계약이 400으로 정해져 있어 기각.

## DEC-261124-thought-v2-3f8a — 내 생각 정리를 적응형 3단계 + 완료 초안으로 바꾼다 (Figma M01 v2)

- **Date**: 2026-11-24
- **Status**: Active. Supersedes the fixed three-step thought buffer (`중요한 점 → 이유 → 다른 입장의 우려`, Q1 chips from briefing keywords, Q3 from briefing concerns) for the M01 sheet. Q3 concerns stay in the API and the activity editor for legacy records; the sheet no longer reads them.

### Context (배경)

[Fact] Figma `3Ef1BGISe3bZr88nmacAWf` 섹션 `1-322` "내 생각 정리 기획안 버전" (frames 01–06, 기획 메모 `1:783–1:788`) defines the v2 flow: 1단계 쟁점 고르기 → 2단계 생각 확장 → 3단계 입장 구체화 → 완료 초안.
[Fact] prism-api `feat/thought-flow-v2` (33ee275) adds `briefing.thought_start`, `POST /v1/ai/thought-next`, `POST /v1/ai/thought-draft`, and `thought_v2` on `/v1/me/thoughts`. AI failures return `fallback:true` with HTTP 200.
[Fact] 사용자 결정(2026-11-24): 질문 생성은 "1단계 미리, 2·3단계 실시간", 정리 초안은 "AI가 내 답변만으로 다듬기", 예전 브리핑은 서버에서 최신 20개 재생성.

### Decision (결정사항)

- 1단계 질문과 4개 쟁점은 브리핑의 `thought_start`에서 바로 쓴다(요청 없음). 쟁점 칩 + "아직 잘 모르겠어요" + "직접 입력"(custom).
- 1단계 '다음'에서 2단계 질문을 `thought-next`(step 2)로 실시간 요청하고, 준비되기 전에는 "다음 질문 준비 중…"을 보이며 '다음'을 막는다. 2단계 '다음'에서 3단계 질문(step 3)을 같은 방식으로 요청한다.
- 2단계: 키워드(최대 3개, "아직 모르겠어요"는 단독) + 자유 입력(500자). "아직 모르겠어요"를 고르면 "생각할 단서" 칩 3개를 펼친다. '다음'은 키워드와 글이 모두 비면 비활성.
- 3단계: 키워드 3개 + 자유 입력. '정리 보기'는 키워드와 글이 모두 비면 비활성이고 `thought-draft`를 호출한다.
- 완료 화면: 쟁점·생각 확장·입장 구체화 요약, 편집 가능한 정리 초안(500자), `이 정리로 댓글 초안 쓰기`(댓글 입력창에 초안을 넣음)와 `비공개로 기록하기`(`thought_v2`로 저장).
- 실패 처리: AI 요청 실패, 401, 또는 로그인 전이면 클라이언트 기본 질문(서버 fallback 문구와 같음)을 쓴다. 초안 실패는 내 답변을 순서대로 이어 붙인 초안을 연다. 이 경우 예전 D-12 토스트("초안을 만들지 못했어요")는 띄우지 않는다.
- 건너뛰기(1단계): 기록 없이 시트를 닫고 댓글 입력으로 간다(spec 4-9 유지). Figma에는 1단계 '건너뛰기'만 있다.
- 예전 캐시(`thought_start` = null): 질문은 예전 v1 문구("이 이슈에서 가장 중요하게 보는 점은 무엇인가요?")이고, 선택지는 브리핑 관점 키워드를 `custom` 답으로 보낸다. 관점도 없으면 "아직 잘 모르겠어요"와 "직접 입력"만 남는다.
- 이전 화면에서 답변은 유지된다.

### Consequences (영향)

- 예전 `comment-draft` 호출과 Q1/Q3 칩 구성은 이 시트에서 빠졌다. 저장 기록은 v2 형식으로 남고, 활동 탭의 예전 편집기는 v2 기록을 그대로 열 수 있지만(legacy 필드 유지) 저장하면 `thought_v2`가 지워진다. 활동 편집 흐름은 이번 변경 범위가 아니다.
- E2E: D-03/D-04/D-06/D-07/D-08/D-10/D-11/D-12 조정, D-14~D-17 추가, X-01/X-02/K-01 조정.

### Alternatives (대안)

- 2·3단계 질문을 브리핑 시점에 미리 생성: 사용자가 실시간을 선택해 기각.
- 초안 실패 시 빈 입력창 + 토스트 유지: 사용자가 답변 이어 붙이기를 선택해 기각.
- 1단계 '건너뛰기'를 키워드만 채우는 흐름으로 변경: Figma 기획 메모에 없어 기존 동작을 유지.

## DEC-261124-briefing-redesign-4a1c — 브리핑 탭을 시안대로 재구성한다 (질문·30초 상황 정리·영향 칩·나도 해당될까?)

- **Date**: 2026-11-24
- **Status**: Active except the 나도 해당될까? component, superseded by DEC-261128-remove-applies-to-ce2f. Otherwise supersedes, for the briefing screen only: (a) the MVP C hero photo on the briefing (Figma 8010:260, spec 4-2 photo area, as wired by `DEC-261119-article-image-change-note-6a4e`'s briefing use); (b) the MVP D2 memo that kept 핵심 요약, 뉴스 본문, 아직 확인되지 않은 내용, and 관점 비교 behind a flag (Figma 8010:305, previously `SHOW_SECONDARY_SECTIONS` in `briefing_sections.rs`). The home-card photo rule in `DEC-261119-article-image-change-note-6a4e` is unchanged.
- 신규 `facts` 개수만 Superseded by DEC-261207-numbered-situation-96c6.

### Context (배경)

[Fact] 사용자가 브리핑 시안(상단 topbar, 헤더, 탭, 오늘의 질문, 30초 상황 정리, 영향 카드, 관련 기사·영상, 하단 CTA)을 제시했다.
[Fact] 사용자 결정(2026-11-24): 사진·뉴스 본문·아직 확인되지 않은 내용·입장별 관점은 "시안 그대로"로 브리핑 화면에서 뺀다. 칩은 "AI가 이슈마다 3~4개 생성". "나도 해당될까?"는 아직 사용자 정보가 없으므로 "대한민국 국민, 20대"를 기준으로 쓴다. 기존 캐시는 "카테고리별 최신 20개 재생성"(서버, 별도 작업).
[Fact] prism-api `feat/briefing-screen-schema`(1ff8a76)가 `briefing.question`, `facts`, `impacts`, `applies_to`를 추가한다. 예전 캐시는 이 필드를 `null`로 돌려준다. `body`, `unconfirmed`, `perspectives`, `concerns`, `related`는 그대로다.

### Decision (결정사항)

- 브리핑 화면 순서: 상단 "이슈 브리핑" → 헤더(분야 칩, 제목, `출처 N ›`) → 탭 → 오늘의 질문 카드 → 30초 상황 정리(`facts` 두 줄) → 영향 카드 → 관련 기사·영상 → 하단 CTA(캡션 + `내 생각 정리하기`).
- 영향 칩은 `impacts[].situation` 버튼이며 `aria-pressed`로 선택을 나타낸다. 첫 칩이 기본 선택이고 전환은 화면 로컬 상태다. 선택된 칩의 세 칸은 달라질 수 있는 점 / 걱정될 수 있는 점 / 아직 모르는 점이다.
- `applies_to` 문장과 그 UI는 DEC-261128-remove-applies-to-ce2f에 따라 제거한다.
- 폴백: 질문이 `null`이면 질문 카드를 숨긴다. `facts`가 `null`이면 30초 상황 정리에 `body`의 앞 두 문단을 쓴다. `impacts`가 `null`이면 영향 카드 전체를 숨긴다. 관련 기사·영상은 항상 보여 준다. 브리핑 자체가 `null`이면 기존 관련 기사 동작(`fill_related`)을 유지한다.
- 사진 영역, 뉴스 본문, 핵심 요약 상자, 아직 확인되지 않은 내용, 관점 비교 렌더는 브리핑 화면에서 제거한다. API 필드와 `BriefingData`의 해당 필드는 Thought 버퍼와 released 앱 호환을 위해 남긴다.
- 출처 N 버튼은 기존 출처·업데이트 시트를 연다. 생각 정리 진입, 오류·재시도 배너, 로딩·unavailable 상태, 탭 세 개는 유지한다. Q3 concerns는 Thought 버퍼가 읽으며 이 화면 UI와 무관하다.

### Consequences (영향)

- 예전 캐시 이슈(필드 `null`)는 칩 없이 보인다. `applies_to` 캐시 키는 읽기에서 무시한다.
- 탭은 로딩 중에도 보인다(헤더는 로드 후에만). 댓글 탭은 이슈의 `comment_count`를 `댓글 N`으로 보여 준다(추가 API 호출 없음).
- E2E C-03, C-04, C-08은 DEC 주석과 함께 조정했고, C-10~C-15를 추가했다. H-01, H-02는 출처 트리거 선택자만 바꿨다.

### Alternatives (대안)

- 사진을 유지하고 시안 아래에 두기: 사용자가 시안 그대로를 선택해 기각.
- 질문·영향 필드가 없을 때 정적 문구로 채우기: 가짜 정보가 될 수 있어 기각(숨김 폴백).

## DEC-261124-remove-phrase-bar-6a2e — 키보드 위 '이어 쓸 표현' 칩 바와 추천 문구 시트를 제거한다

- **Date**: 2026-11-24
- **Status**: Active. Supersedes the earlier choice to route the phrase chips through AI (“문구 칩도 AI로”), for the phrase chips and their sheet only. The AI 생각 질문 bar (`suggestion_question`, below the input row) and its ↻ refresh are unchanged.

### Context (배경)

[Fact] 사용자 결정(2026-11-24, 메시지 “키보드 위 phrase_suggestion 삭제”): 댓글·답글 입력창 위(키보드 바로 위)에 뜨는 '이어 쓸 표현' 칩 바를 없앤다.
[Fact] 칩 바는 입력문이 비어 있지 않을 때만 렌더링되며 `src/components/comments_interactions.rs` Composer에 있었다. 칩 목록은 `/v1/ai/suggestions`의 `phrases`, ⌃ 시트는 `m07`에서 왔다.
[Fact] 이전 DECISION.md에는 이 칩을 AI로 생성하기로 한 항목이 없다. 그 선택은 대화 기록에만 있었으므로 이 항목은 그 선택을 대체한다고만 기록한다.

### Decision (결정사항)

- 이어 쓸 표현 칩 바, ⌃ 더보기, 추천 문구 시트(`phrase_sheet`)와 관련 상태(`phrase_suggestions`, `m07_phrases`, `phrase_sheet_open`), 파서(`SuggestionParts`), 픽스처(`compose-phrase-applied`, `m07-phrases`, `reply-phrase-applied`), 타입(`SuggestionPhrase`), CSS(`.suggest-next`, `.suggest-item`)를 제거한다.
- AI 생각 질문 바와 ↻ 다른 질문, 생각 정리 진입, 오류·재시도 배너는 그대로 둔다.
- `/v1/ai/suggestions` 응답의 `phrases`/`m07`은 앱이 읽지 않으며 무시된다.

### Consequences (영향)

- 앱은 `questions`만 읽는다. 서버 응답 필드를 제거하지는 않는다. prism-api 쪽 문구 생성 비용 정리는 별도 작업이다.
- E2E 케이스 중 칩을 기대하는 케이스는 없었다(K-02는 질문 바를 검증하며 유지).

### Alternatives (대안)

- 칩을 입력창 위가 아니라 시트에만 두기: 사용자가 바 자체를 원하지 않아 기각.
- 서버 `phrases`/`m07` 생성까지 끄기: prism-api 변경이 필요하므로 이 작업 범위가 아니다.

## DEC-261124-nickname-unique-a7d2 — 공개 닉네임 중복을 금지하고 기존 중복은 유지한다

- **Date**: 2026-11-24
- **Status**: Active. Supersedes the duplicate-allowed rule of DEC-019 (“중복 허용”). DEC-019의 분리·중립 기본값·길이 결정은 그대로 유효하다.

### Context (배경)

[Fact] 팀 기능명세서 1-3은 “'시작하기' 때 서버에서 확인하고, 이미 쓰는 닉네임이면 입력칸 아래 '이미 사용 중인 닉네임이에요' 표시 후 진행 막음”, 8-6은 “중복 불가(가입 때와 같은 안내)”를 요구한다.
[Fact] 사용자 결정(2026-11-24): 닉네임은 “명세대로 중복 금지”, 기존 중복은 “기존은 유지, 이후만 검사”.
[Fact] prism-api(같은 세션, 별도 변경)가 닉네임 유일성을 강제하며, 중복 시 `409 {"error":"nickname_taken"}`을 반환한다.

### Decision (결정사항)

1. 앱은 `409 nickname_taken`을 `이미 사용 중인 닉네임이에요`(`api::NICKNAME_TAKEN_MESSAGE`)로 매핑한다.
2. 1-3 닉네임 입력: 메시지는 입력칸 아래에 표시되고, 거절된 닉네임이 그대로인 동안 ‘시작하기’를 막는다. 값을 바꾸면 막힘이 풀린다(`core::nickname_rejected`).
3. 8-6 닉네임 수정: 2~10자일 때만 ‘저장’이 활성이다. 실패하면 시트를 닫지 않고 시트 안 입력칸 아래에 메시지를 보여 준다. 성공하면 시트를 닫고 토스트를 띄운다.
4. 중복 검사는 서버가 맡는다. 앱은 로컬에서 중복을 판단하지 않는다.
5. 이미 중복인 기존 계정은 유지된다. 검사는 이후 생성·변경 요청부터 적용된다.

### Consequences (영향)

- 앱 변경만으로는 중복이 막히지 않는다. 서버 유일성 변경이 배포된 뒤에야 실제로 막힌다(prism-api 배포 전에는 409가 오지 않는다).
- 익명 계정 재발급(같은 기기 재시작)은 같은 닉네임을 보내므로 자기 계정과 충돌하지 않도록 서버가 처리해야 한다. 이 경계는 API 쪽 계약이다.

### Alternatives (대안)

- 앱이 로컬에서 중복을 검사: 다른 기기 계정을 알 수 없어 기각.
- 기존 중복 계정 강제 변경: 사용자가 “기존은 유지”를 선택해 기각.

## DEC-261124-settings-notices-row-b3e9 — 설정에 공지사항 줄을 추가한다(다섯 줄)

- **Date**: 2026-11-24
- **Status**: Active. Amends the spec row G 설정 (“네 줄”).

### Context (배경)

[Fact] 명세서 G 설정은 프로필·약관·문의하기·버전 정보 네 줄이고, 공지사항을 빼기 목록에 두었다.
[Fact] 사용자 결정(2026-11-24): “설정에 공지사항 줄 추가 (Recommended)” — “어제 고르신 대로 관리 화면에서 쓴 공지가 앱에 보이게 합니다. 명세서와는 다르게 설정이 다섯 줄이 됩니다.”

### Decision (결정사항)

1. 설정 메인에 “공지사항” 줄을 둔다(`src/screens/settings.rs`, 약관·정책 위). 누르면 `SettingsView::Notices`로 이동하고 `GET /v1/notices`를 읽는다(DEC-261123-api-notices-5e1b).
2. 나머지 줄(프로필, 약관·정책, 문의하기, 버전 정보)은 그대로다.

### Consequences (영향)

- 설정 메인은 다섯 줄이 된다. 명세서의 “네 줄” 문구와 다르며, 이 차이는 의도된 것이다.

### Alternatives (대안)

- 공지를 설정 바깥 진입점으로 두기: 사용자가 설정 줄을 선택해 기각.

## DEC-261124-kept-excluded-features-c4f1 — 명세서 빼기 목록의 기능은 모두 유지한다

- **Date**: 2026-11-24
- **Status**: Active. Records the user's “제외 기능 → 모두 유지” choice; it supersedes the exclusions of the Nov 10 명세서 “빼기” 표 for this app.

### Context (배경)

[Fact] 명세서 “빼기” 표는 홈 정렬·분야 필터·추천 이유, 댓글 정렬·프로필 미리보기·추천 문구·신고·차단, 의견 지도 분류 수정 요청, 검색, 이슈 저장, 관심 분야·추천 설정·차단 목록 등을 MVP에서 뺀다고 적었다.
[Fact] 사용자 결정(2026-11-24): “모두 유지 (Recommended)”. 선택지 설명은 신고·차단·프로필 미리보기·분류 수정 요청·이슈 저장·댓글 AI 추천 문구·검색을 유지한다고 적었다.

### Decision (결정사항)

1. 명세서 “빼기” 표의 기능은 모두 유지한다. 홈 정렬·분야 필터·추천 이유, 설정의 관심 분야·추천 설정·차단 목록 등이 여기에 포함된다.
2. 해석 주의: 선택지 설명은 일부 기능만 나열했다. 나열되지 않은 항목(예: 홈 정렬·분야 필터)을 유지할지는 이 해석으로 확정한 것이 아니다. 확인이 필요하면 아래 Gaps에 기록한다.

### Consequences (영향)

- 해당 명세서 행은 DIFFERS-BY-DECISION으로 표시한다. 기능을 제거하지 않는다.

### Alternatives (대안)

- 명세서 빼기 목록 그대로 제거: 사용자가 “모두 유지”를 선택해 기각.

## DEC-261123-api-notices-5e1b — 설정 공지사항을 공개 API `GET /v1/notices`로 전환한다

- **Date**: 2026-11-23
- **Status**: Active. Supersedes the notice-source decision in DEC-021 (앱 내 정적 목록·초기 빈 목록). DEC-021의 IA25·IA27 결정은 그대로 유효하다.

### Context (배경)

[Fact] DEC-021은 공지사항을 앱 내 정적 목록으로 두고 출시 때마다 앱 배포가 필요하다고 기록했다.
[Fact] prism-api에 공개 `GET /v1/notices`가 추가됐다(인증 없음, 게시된 항목만, `created_at DESC, id DESC`, `pinned`는 표시용 메타데이터). 계약은 prism-api README의 Admin API 절에 있다.
[Fact] 사용자는 공지사항 관리를 “API 공지로 전환 + 앱 연동”으로 결정했다.
[Fact] prism-api가 정지 계정에 대해 작성 요청을 `403 {"error":"user_suspended"}`로 거부한다.

### Decision (결정사항)

1. 설정 → 공지사항은 `GET /v1/notices`를 가져온다(`src/api.rs`의 `fetch_notices`). 서버 순서를 그대로 쓴다.
2. 로딩·빈 목록(“공지사항이 없어요”)·오류(재시도 가능) 상태를 모두 둔다. 항목을 누르면 본문이 펼쳐진다.
3. 본문은 일반 텍스트로만 그린다(`settings.rs`의 `notice-body`, HTML 삽입 없음).
4. 서버가 404를 주면(라우트가 없는 이전 서버) 빈 목록으로 처리하고 오류로 보이지 않게 한다(`notices_or_empty`).
5. 정지 계정의 작성 거부는 `user_suspended` → “운영 정책에 따라 작성이 제한된 계정이에요.”로 매핑한다(`api::error_message`). 모든 쓰기 경로가 `request`를 거치므로 같은 메시지가 나온다.
6. 고정 공지는 제목 앞에 “고정 · ”을 붙이는 표시만 한다. 고정 공지의 별도 스타일은 이번 범위가 아니다.

### Consequences (영향)

- 공지 내용 변경에 앱 배포가 필요 없다. 서버에 게시하면 다음 설정 진입 때 보인다.
- 공지 조회는 공개 GET이므로 CSP·CORS 정책을 바꾸지 않는다(기존 API 호스트 `https://prism.bdev.io`만 사용).
- 오프라인 캐시는 두지 않는다. 오프라인이면 오류 상태와 재시도가 보인다.
- 이 앱 변경은 prism-api 배포(migration 0024 적용 포함)가 끝나야 실제 데이터가 보인다. 그 전에는 빈 목록 또는 404 처리가 동작한다.

### Alternatives (대안)

- 정적 목록 유지: 공지 변경마다 앱 배포가 필요해 기각(사용자 결정).
- 앱 시작 때 공지 미리 로드: 설정 진입 시에만 필요해 요청을 늘린다. 기각.

## DEC-261123-hide-sso-buttons-3c7e — 로그인 화면에서 SSO 버튼을 제거한다

- **Date**: 2026-11-23
- **Status**: Active. Supersedes the SSO “준비 중” notice-only part of DEC-011 (`Figma 소셜 버튼 탭 시 준비 중 안내` wording, DEC-011 section below).

### Context (배경)

[Fact] DEC-011은 Kakao·Google·Apple 버튼을 Figma대로 렌더링하고 탭하면 “준비 중”만 표시하도록 정했다. 실제 OAuth 연동 계약이 없다.
[Fact] ClickUp 기획 항목 z8q7hbwtvb "[DEC] 이메일 비밀번호 흐름과 SSO 버튼 '준비 중' (prism-ui DEC-011)"에서 사용자는 “SSO 버튼 숨기기”를 선택했다(“'준비 중' 안내 대신 버튼을 없앱니다.”).

### Decision (결정사항)

1. `src/screens/auth.rs`에서 `SocialButtons` 컴포넌트와 그 호출, 그리고 “또는” 구분선을 제거한다. 이메일 로그인·비밀번호 단계·회원가입 전환(`AccountSwitch`)은 그대로 둔다.
2. `src/screens/account_data.rs`의 `SSO_BUTTONS` 상수를 제거한다. 다른 사용처는 없다.
3. 이 화면만 쓰던 `auth.css`의 `.auth-divider`, `.social-login`, `.social-button`, `.social-notice` 규칙과 `styles.css`의 미사용 `.sso-list`, `.sso-button` 규칙을 제거한다.
4. 디자인 토큰 `--prism-color-social-kakao`(`design-system.css`)는 디자인 시스템 소유이므로 유지한다.
5. 홈 카드 “AI 생성 요약”(`src/screens/summaries.rs`)과 검색/탐색 화면은 이번 결정 범위가 아니므로 변경하지 않는다.

### Consequences (영향)

- 로그인 화면은 이메일 입력 → 비밀번호 → 로그인/회원가입 전환으로 끝난다. “준비 중” 상태 메시지가 더 이상 노출되지 않는다.
- SSO 연동이 필요해지면 새 결정과 OAuth 계약을 먼저 정한다. 이 결정은 그 계약을 막지 않는다.
- 회귀 확인: 기존 Python UI 테스트는 소셜 클래스나 “또는” 문구를 검사하지 않는다.

### Alternatives (대안)

- “준비 중” 안내 유지: 사용자가 기각했다.
- 버튼을 비활성(disabled)으로만 표시: 사용자가 기각했다. 빈 연동 자리가 남는다.

## DEC-261119-figma-micro-geometry-5a8c — 5497 버블 기하와 182 로더 행을 Figma 노드 데이터에 맞춘다

- **Date**: 2026-11-19
- **Status**: Active.

### Context (배경)

[Fact] Figma 8010:5497(의견 지도)은 버블 캔버스(393×380) 안에 고정된 위치와 지름으로 버블을 배치한다. 측정값(`get_figma_data`): 대기질·건강 150px @(10,15), 도로 혼잡 126 @(212,32), 대중교통 대안 112 @(24,214), 상권 영향 92 @(234,219), 기타 72 @(144,294), 가운데 이슈 84 @(136,153). [Fact] Figma 8010:182의 `LoadMore`는 패딩 16px 20px, 20px 스피너와 12px 캡션을 가진 행이다(높이 52px).

### Decision (결정사항)

1. **버블 지름**: 측정한 다섯 점을 구간 선형 보간한다(8%→72, 13%→92, 21%→112, 25%→126, 33%→150, 양끝 고정). 기존 `72 + 2p`(상한 114)를 대체한다. 6개 이상 묶음의 원형 배치는 기존 114 상한을 유지한다.
2. **버블 위치**: 다섯 묶음 이하는 비중 순위(0 = 가장 큰 묶음)대로 측정한 슬롯 중심을 쓴다(`SLOT_CENTERS`). 가운데 이슈 버블은 `ISSUE_CENTER`(178,195)다.
3. **182 로더**: `.home-load-more` 최소 높이를 32px에서 20px로 바꿔 패딩과 스피너가 만드는 52px과 맞춘다.
4. **[Scope]** 캔버스 폭은 353px(카드 여백 포함)이다. Figma 좌표는 393px 기준이라 가로 좌표는 여백만큼 차이가 날 수 있다. 실기기에서 확인이 필요하다(Gap).

### Consequences (영향)

- 묶음 수가 5개 이하인 지도는 Figma 슬롯과 같은 배치가 된다. 6개 이상은 기존 원형 배치다.
- 회귀 테스트: `Figma8010MicroGeometryTest`, `ring_tests`(지름·순위·슬롯).

### Alternatives (대안)

- 로그 곡선으로 지름 맞춤: 측정 점과 최대 4px 어긋나 기각. 슬롯을 묶음 이름으로 고정: 이름은 AI가 정하므로 기각.

## DEC-261119-article-image-change-note-6a4e — 홈 카드 대표 사진, CSP 이미지 호스트, 4-6 변경 내용

- **Date**: 2026-11-19
- **Status**: Active. Supersedes DEC-261119-visual-pass-factual-sources-5f3a (factual-only 변경 내용) per the user decision "둘 다 Figma대로". The change-note contract (API DEC-261119-article-image-change-note-6a4e §Change note) is the source of truth.

### Context (배경)

[Fact] Figma 8010:156 홈 카드는 우측에 대표 사진을 둔다. [Fact] 관측된 Daum 기사 `og:image` 호스트는 `img1.daumcdn.net`, `t1.daumcdn.net`이다(API DEC-261119-article-image-change-note-6a4e에 인용).

### Decision (결정사항)

1. 홈 카드는 이슈의 `image_url`이 있을 때만 76px 사진을 우측에 둔다. 없으면 썸네일을 두지 않는다. 사진 자리를 가짜 이미지로 채우지 않는다.
2. `src-tauri/tauri.conf.json`의 `csp`와 `devCsp`에서 `img-src`는 `'self' data: https://img1.daumcdn.net https://t1.daumcdn.net`이다. 회귀 테스트 `ArticleImageCspTest`가 정확한 목록을 고정한다.
3. [Risk] 언론사 사진 표시의 저작권 위험은 사용자가 수용했다. 자세한 내용은 API DEC 참조.

### Consequences (영향)

- 라이브 이미지는 API 배포 후 다음 크롤부터 채워진다. 배포 전 카드는 썸네일 없이 보인다.

### Alternatives (대안)

- 사진 자리에 회색 플레이스홀더를 모든 카드에 표시: 실제 없는 사진처럼 보여 기각. CSP에 `https:` 전체 허용: 와일드카드라 기각.

### 4-6 변경 내용 (Figma 8010:5292)

- 업데이트 목록 아래에 `변경 내용` 한 줄을 둔다. 값은 API `change_note`(최신 업데이트에 대한 AI 문장 한 개)다. 값이 없으면 줄을 두지 않는다.
- 샘플 문장은 프레임 그대로 `시민 의견 수렴 일정 내용을 추가했어요`(디버그 fixture)다.
- 저장된 이슈와 생성 실패 시에는 줄이 없다(빼기 목록 제외 항목).

## DEC-261119-keyboard-chip-9e2a — 입력 바는 키보드 위로 올라가고, 선택 칩은 Figma 14px 라벨을 쓴다

- **Date**: 2026-11-19
- **Status**: Active. Extends DEC-261119-sticky-entry-9c3d (sticky bottom). Does not yet supersede DEC-261119-visual-pass-factual-sources-5f3a, because the 변경 내용 generation was NOT implemented in this round (see Consequences).

### Context (배경)

[Fact] 사용자 요구: 댓글 입력 창은 키보드가 열리면 키보드 바로 위에 있어야 한다. [Fact] 저장소에는 키보드 높이 처리가 없었다(`src/screens/sheets.rs`는 포커스 트랩만). [Fact] Figma SelectChip(8010:49 등)은 모든 상태에서 `Prism/Body/14-Medium`, 미선택 1px·선택 1.5px 테두리를 쓴다.

### Decision (결정사항)

1. **키보드 상승**: `src/screens/comments_keyboard.rs`가 `visualViewport`의 `resize`·`scroll`로 가려진 높이(레이아웃 높이 − visual viewport 하단)를 `--comments-keyboard-inset`에 쓰고, 입력 래퍼의 sticky `bottom`에 더한다. 키보드가 닫히면 0이다. 컴포넌트 언마운트 시 리스너와 속성을 제거한다(패턴: `home_feed.rs` InfiniteScroll의 `StoredValue::new_local` + `on_cleanup`).
2. **선택 칩**: `.select-chip`의 라벨을 14px medium, 미선택 테두리 1px로 맞췄다(`styles.css`). 칩 패딩은 노드 데이터에서 확인할 수 없어 그대로 둔다(Gap).
3. **검증 범위**: 키보드 상승은 실기기 WKWebView에서만 확인된다. 이번 라운드에는 실기기 확인이 없다(Gap).

### Consequences (영향)

- 배포 전 확인 항목: 실기기에서 키보드가 열릴 때 입력 바가 키보드 바로 위에 붙는지.
- 미구현(다음 라운드 대상): 4-6 변경 내용 AI 문장(사용자 "둘 다 Figma대로"), 기사 대표 이미지 수집(og:image, D1 migration, CSP `img-src` 최소 확장과 `[Risk]` 기록), 5497 버블 기하, 182 로더 위치 재측정.

### Alternatives (대안)

- 래퍼 대신 키보드 높이를 CSS 환경변수로만 처리: 저장소에 `env(keyboard-inset-height)` 같은 지원이 없어 기각.

## DEC-261119-sticky-entry-9c3d — 댓글 입력 바는 하단 고정, 6-4 토글은 버블 선택 후에만 보인다

- **Date**: 2026-11-19
- **Status**: Active. Supersedes the order-based placement in DEC-261119-support-config-and-composer-order-7b1f (the `order: 5` mechanism). The regression test and the wrapper list stay.

### Context (배경)

[Fact] 사용자 요구: 댓글 입력 창(키보드 입력 창)은 Sticky로 하단에 고정되어야 한다. [Fact] 래퍼(`.comments-main-composer`, `.reply-composer-wrapper`) 안의 sticky 폼은 자기 래퍼 밖으로 나갈 수 없어서 고정되지 않았다. [Fact] 저장소에는 `visualViewport`/키보드 높이 처리가 없다(`src/screens/sheets.rs`의 포커스 트랩만 있음).

### Decision (결정사항)

1. **고정 위치**: 두 래퍼가 `position: sticky; bottom: max(34px, env(safe-area-inset-bottom))`를 가진다. 내부 `.comment-composer`는 `position: relative`다. 목록은 `padding-bottom: 160px`로 마지막 댓글을 가리지 않는다. 순서(`order: 5`)는 흐름상 위치만 정한다.
2. **키보드**: iOS WKWebView의 기본 동작에 맡긴다. 시뮬레이터 확인은 사용자 결정으로 이번 라운드에서 면제되어 키보드 상승은 실기기 미검증이다(Gap).
3. **6-4 토글 진입**: Figma 8010:946(기본 지도)에는 `공통 교차점 보기` 행이 없고, 8010:977(버블 선택 후 상세 시트)과 8010:5443·5497(6-4 모드)에는 있다. 그래서 행은 버블이 선택되었거나 6-4 모드가 켜졌을 때만 보인다(`opinion_map.rs`, `is-hidden`).
4. **6-4 쌍 상태**: 8010:5443의 `두 묶음을 비교했어요` 제목과 `다른 버블을 누르면 비교할 묶음이 바뀌어요` 안내 문장을 복원했다. 공통점이 없는 빈 상태 8010:5497에는 넣지 않는다(Figma에 없음).

### Memo 근거 (Figma 메모 원문)

- 8010:5538: "· 6-4: 의견 지도에서 '공통 교차점 보기' 토글 → 버블 두 개 선택 → 함께 중요하게 보는 점 / 의견이 갈리는 지점 / · 여러 개면 1/N 넘기기, 없으면 '공통점을 아직 찾지 못했어요'"
- 8010:5621: "5-10 AI 생각 질문: 입력 바와 키보드 사이 추천 바에 '생각해 볼 질문' 1개 + ↻ 다른 질문. 한쪽 입장을 유도하지 않는 열린 질문, 입력창에는 들어가지 않음"
- 8010:5875: "5-4 AI 톤 필터: '공격적인 표현 숨기기' 토글. 숨긴 댓글은 '허용 범위 내 보기' → AI 순화 문장으로 펼침, '다시 숨기기'로 복귀. 차단 관리 연결은 없음"

### Consequences (영향)

- composer wrapper가 sticky이므로 목록 끝 여백(160px)과 함께 맞물린다.
- 키보드 상승 동작은 WKWebView 실기기에서 확인해야 한다.

### Alternatives (대안)

- `visualViewport`로 키보드 높이를 계산해 bottom을 조정: 저장소에 기존 패턴이 없고 실기기 검증이 필요해 이번 라운드에서는 기각(후속 과제). 토글을 항상 표시: 8010:946과 어긋나 기각.

## DEC-261119-support-config-and-composer-order-7b1f — 문의하기는 단일 설정 지점, composer는 래퍼 포함 order 고정

- **Date**: 2026-11-19
- **Status**: Active

### Context (배경)

[Fact] 문의하기 URL은 사용자 답변 "나중에"로 아직 없다. [Fact] 댓글 composer 회귀는 래퍼 요소가 `comments.css` order 규칙에서 빠져 발생했다(TestFlight 0.2.11 스크린샷).

### Decision (결정사항)

1. **문의하기**: `settings_logic.rs`의 `SUPPORT_URL`이 유일한 설정 지점이다. `None`이면 행은 비활성(`준비 중이에요`), 값이 있으면 외부 링크다. URL을 임의로 만들지 않는다.
2. **composer 순서**: `comments_view.rs`가 렌더링하는 composer 래퍼(`.comments-main-composer`, `.reply-composer-wrapper`)는 `comments.css`의 `order: 5` 규칙에 포함해야 한다. 회귀 테스트가 이를 고정한다.
3. **검증 기준**: 수용 확인은 실제 Tauri iOS 앱의 iOS 시뮬레이터 스크린샷으로 한다(사용자 지시). 브라우저 렌더는 수용 근거가 아니다.

### Consequences (영향)

- 문의하기 URL이 도착하면 `SUPPORT_URL`만 바꾸면 된다.
- 시뮬레이터 수용 확인에는 탭 주입 수단이 필요하다. 현재 없음(BLOCKED).

### Alternatives (대안)

- 래퍼를 제거하고 composer를 직계 자식으로 두기: 숨김·reply 상태 관리가 더 얽혀 기각. URL을 소스에 하드코딩: 사용자가 URL을 제공하지 않아 기각.

## DEC-261119-fixture-gaps-5d2e — AI 생각 질문 바는 입력 바 아래, 출처 행은 아이콘 링크

- **Date**: 2026-11-19
- **Status**: Active

### Context (배경)

[Fact] 8010:5621 메모는 5-10 AI 생각 질문을 "입력 바와 키보드 사이 추천 바"에 둔다고 적는다. 이전 구현은 질문 바를 입력 행 위에 그렸다(`components/comments_interactions.rs`). [Fact] 8010:5292 출처 행은 우측 외부 링크 아이콘을 쓰고 헤더 아래에 이슈 제목을 둔다.

### Decision (결정사항)

1. **AI 생각 질문 바**: 입력 행 아래(글자 수 표시 직전)로 옮겼다. 입력이 비어 있을 때만 보이고, 입력 후에는 기존 표현 추천 바가 입력 위에 그대로 남는다.
2. **출처 행 링크**: `기사 보기` 텍스트 대신 `external-link.svg` 아이콘(접근성 이름 `기사 보기`)을 행 우측에 둔다. 시트 헤더 아래에 이슈 제목을 표시한다.
3. **fixture**: 8010:698·5584는 목록을 그린 뒤 composer를 얹는 경로로, 8010:874는 전체 목록의 삭제된 루트로, 8010:5292는 업데이트 행 샘플로 재현한다.
4. **유지한 차이(의도)**: 8010:182 홈 카드의 `AI 생성 요약` 표시는 AI 출처 표시이므로 유지한다. 프레임에는 없어서 카드가 조금 더 높고, 로딩 문구가 뷰포트 아래로 밀린다. 제거 여부는 사용자 결정 사항으로 남긴다.

### Consequences (영향)

- 질문 바 위치는 모든 composer(댓글·답글)에 공통 적용된다.
- fixture 보정은 디버그 빌드에만 영향이 있다.

### Alternatives (대안)

- 질문 바를 입력 위에 유지: 메모(5621)와 어긋나 기각. `AI 생성 요약` 표시 제거: 제공자 표시 책임을 사용자 결정 없이 바꾸므로 기각.

## DEC-261119-visual-pass-3-4c7a — 54px 오프셋은 하네스 아티팩트, 설정 로그인 리다이렉트 제거, 프레임 대조 결과

- **Date**: 2026-11-19
- **Status**: Active

### Context (배경)

[Fact] 웹 프리뷰의 우측 ~54px 오프셋은 CSS 결함이 아니다. Chrome headless 창의 최소 폭이 500px이어서 `innerWidth`가 500이 되고, `.container.home-shell`(393px, `margin: 0 auto`)이 53.5px씩 가운데 정렬된다. `--window-size=393`으로 찍은 스크린샷은 왼쪽 53.5px을 잘라 내 오프셋처럼 보였다. DevTools `Emulation.setDeviceMetricsOverride(393×852, mobile)`로 `innerWidth=393`, `scrollWidth=393`을 확인했다(`getBoundingClientRect` 체인 탐색 결과 증거).

### Decision (결정사항)

1. **오프셋**: 제품 CSS 변경 없음. 프리뷰 캡처는 DevTools 393px 에뮬레이션으로 한다.
2. **설정 로그인 리다이렉트 제거**: `unblock`·`set_personalization`의 `Screen::Login` 분기를 중립 오류 문구로 바꿨다(DEC-261116: 로그인 게이트는 도달 가능한 경로에서 제거). 로그인 코드의 사후 삭제는 여전히 deletion pass 대상.
3. **`save_nickname` 분리**: `settings_actions.rs`를 300줄 아래로 내리려고 닉네임 저장을 `settings_nickname.rs`로 옮겼다(`settings_version.rs`와 같은 패턴). 설정 모듈 목록 테스트에 두 파일을 등록했다.
4. **8-6 닉네임 시트**: 프레임처럼 어둡게 덮인 하단 시트로 표시한다(`styles.css` `.settings-sheet-overlay`). 디버그 fixture `settings-nickname`(8010:5717) 추가.
5. **4-11·5-10·8-6·254 fixture**: 8010:5543 → `m01-saved`, 8010:5584 → `compose-empty`(질문 바 일치, 목록은 composer-only fixture라 미재현), 8010:254 → `briefing-loading`, 8010:5717 → `settings-nickname`.
6. **frame별 수정**: 8010:260 실패 사진을 한 줄 행으로(`styles.css` `.briefing-hero-error`), 8010:436 3/3 하단을 전폭 기본 버튼 + 외곽 보조 버튼으로(`home.css` `.thought-buffer-sheet .thought-buffer-step footer`), 3/3 기본 선택을 `아직 모르겠어요`로(`thought_buffer.rs`), 8010:5393 빈 상태 버튼 표시(fixture `on_action`), 8010:5684 캐릭터 추가(`opinion_map.rs`, `opinion-map.css`).

### Consequences (영향)

- 래스터 대조는 393px 에뮬레이션 캡처 기준이다.
- 4-6 업데이트 행의 생성 변경 문장 제외(DEC-261119-visual-pass-factual-sources-5f3a)는 그대로다.
- 8010:946의 `공통 교차점 보기` 토글은 6-4 재노출(tier 2) 때문에 남긴다(946 프레임은 그보다 앞선 상태).

### Alternatives (대안)

- 프리뷰 창 폭 변경으로 오프셋 숨기기: 원인 증거 없이 가리는 방식이라 기각. 5-10 질문 바를 5584에서 숨기기: 메모(5621)가 입력 전 질문 바를 요구해 기각.

## DEC-261119-visual-pass-2-9e41 — Figma 래스터 대조 결과, 답글 강조 범위, 6-4 시트와 하단 메뉴 문구

- **Date**: 2026-11-19
- **Status**: Active

### Context (배경)

[Fact] `download_figma_images`는 `imageRef` 없는 프레임 노드도 PNG로 렌더한다(393 폭, 높이는 프레임별). 래스터는 `.figma-scratch`(워크스페이스 루트, 저장소 밖)에 받아 Chrome 렌더와 나란히 대조했고, 대조 후 삭제했다.

### Decision (결정사항)

1. **답글 강조 범위**: 8010:5404는 대상 **루트** 댓글만 연파랑(`#DCEBFF`)으로 강조한다. 답글 입력은 항상 루트(depth 1)를 대상으로 하므로(`comments.rs` `begin_reply`가 `parent_id.unwrap_or(id)` 사용) 답글 카드는 강조 대상이 되지 않는다. 답글 카드 강조는 추가하지 않는다(의도된 차이, 이유: 대상 규칙).
2. **6-4 결과 시트**: 8010:5497의 하단 시트를 화면 하단 고정 오버레이(핸들, `상권 영향 × 기타` 제목, ✕ 닫기)로 바꾸고, 제목 색은 본문 텍스트 색을 쓴다. 고정 픽셀 문구는 프레임 그대로.
3. **하단 메뉴 문구**: 8010:156의 첫 항목 라벨은 `피드`다(이전 `홈`). 항목 구성(피드·설정 2개)은 DEC-261116 그대로.
4. **5-7 차단 관리 링크**: 8010:5796 프레임에는 `차단한 사용자 관리 N명` 행이 있으나 8010:5875 메모가 "차단 관리 연결은 없음"을 명시한다. 메모를 따라 링크는 두지 않는다(의도된 차이).
5. **5-7 AI 질문 바**: 8010:5361 스레드 프레임에는 질문 바가 없으나, 답글 입력 바에는 8010:5441 메모에 따라 AI 질문을 둔다(의도된 차이).
6. **fixture 상태**: `reply-mode-list`(8010:5404, 목록 + 루트 강조 + 답글 입력 + 메인 composer 숨김)와 `map-common-no`(8010:5497, 상권 영향 × 기타)를 추가/정정했다.

### Consequences (영향)

- 5-16 답글 모드의 목록/강조 상태가 fixture로 재현된다. `reply-empty`는 composer-only 상태로 남는다.
- 래스터 대조는 텍스트·레이아웃 수준이며, 웹 프리뷰 우측 ~54px 오프셋은 여전히 해소되지 않았다(TODO 참조).

### Alternatives (대안)

- 답글 카드도 강조: 답글 대상이 루트뿐이라 기각. 6-4 시트를 인라인 유지: 프레임과 위치가 달라 기각. 하단 메뉴를 `홈` 유지: 프레임 라벨과 달라 기각.

## DEC-261119-visual-pass-factual-sources-5f3a — 4-6 변경 내용은 사실 문구로 유지하고, 시각 검증 결과를 기록한다

- **Date**: 2026-11-19
- **Status**: Active

### Context (배경)

[Fact] Figma 8010:5292(4-6 출처·업데이트 시트)는 업데이트 행마다 생성형 "변경 내용" 문장(예: "시민 의견 수렴 일정 내용을 추가했어요")을 보여 준다. [Fact] API는 출처 수집 시각에서 파생한 이력(`updates`)만 제공하며 생성 문장을 만들지 않는다(API DEC-261119-issue-update-history-5e1a).

### Decision (결정사항)

1. **사용자 결정 "사실 문구 유지"**: 업데이트 행은 `출처 N개 추가`와 시각만 보여 준다. 생성형 "변경 내용" 문장은 추가하지 않는다. 이는 **의도된 Figma 차이**이며 사유는 생성 비용과 월 예산 상한 및 사실 검증 부담이다.
2. **출처별 시각**: 4-6 출처 행은 `published_at`을 `오늘 HH:MM` / `어제 HH:MM` / `M월 D일 HH:MM`으로 표시한다(`components/issue_header.rs::source_time_label`). 추가 API는 없다.
3. **시각 검증(2026-11-19, Chrome headless, 393×852, 디버그 fixture)**: 5-7 스레드·deleted-root·unavailable(8010:5361/5377/5393), 5-16 답글 입력(8010:5404), 4-6 시트(8010:5292), 6-4 토글(8010:5497)을 캡처해 Figma 텍스트·색 데이터와 대조했다. 수정은 TODO에 기록한다.

### Consequences (영향)

- 업데이트 행은 Figma 프레임보다 단순하다(시각별 사실 문구만). 
- 웹 프리뷰는 우측 약 54px 오프셋과 클리핑을 보인다. 이는 프리뷰 하네스 아티팩트로 보고, 시뮬레이터/기기 확인을 Gap으로 남긴다.
- 5-16 강조(`#DCEBFF`)는 라이브 댓글 카드에 적용했으나, fixture(`reply-empty`)는 목록을 렌더하지 않아 강조를 캡처하지 못한다.

### Alternatives (대안)

- 생성형 변경 문장 추가: 사용자가 "사실 문구 유지"를 선택해 기각(예산·검증 부담).
- 업데이트 행 숨김: 사용자가 사실 행을 유지하도록 결정해 기각.

## DEC-261119-mvp-tier2-4-7c2e — MVP 2~4순위 구현과 버전 최신 여부 (DEC-261116 버전 조항 대체)

- **Date**: 2026-11-19
- **Status**: Active. Supersedes the DEC-261116 clause "버전 정보는 앱 버전만" (item (4) 설정 and Consequences). The rest of DEC-261116 remains in force.

### Context (배경)

[Fact] Figma `MVP 구현 기준`(`8010:2`)은 2~4순위(4-6 출처 시트, 5-6/5-7/5-16 답글, 6-4 공통 교차점, 4-11 비공개 기록, 5-10 AI 질문, 6-5 지도 읽는 법, 6-9 지도 앞당기기, 8-6 닉네임 수정, 5-4 AI 톤 필터)와 8-14 버전 정보(현재 버전 + 최신 여부)를 요구한다. 사용자는 2~4순위 전부 구현, 6-4 포함, 문의하기 URL 미확정 상태 유지, 최신 여부는 API 제공을 선택했다.

### Decision (결정사항)

1. **재노출(빼기 목록 밖)**: 답글 말풍선·답글 더 보기·답글 입력 모드(5-6/5-16), 공통 교차점 토글(6-4, 기존 `/opinion-map/intersection` 그대로), 비공개 기록 저장(4-11, 저장 후 생각 버퍼 닫고 토스트), 톤 필터 시트(5-4, `tone_filter` 서버 판정 + `/v1/ai/toned-rewrite` 순화 문장), 닉네임 수정 시트(8-6, 설정 위 시트, 2~10자). 출처 시트는 홈 게시물의 출처 수와 브리핑 헤더에서 같은 시트로 연다(홈 출처 수는 `HomeState.sources_intent`로 전달).
2. **유지되는 제외**: 정렬(`comments-sort-bar` hidden), 반응(전구), 저장(카드), 추천 이유, 댓글 메뉴의 수정·신고·차단 흐름, 톤 필터 시트의 차단 관리 링크(삭제), 로그인.
3. **문의하기**: URL 확정 전까지 비활성 유지(사용자 결정).
4. **버전 정보(8-14)**: `GET /v1/app/version`이 운영 설정 `LATEST_APP_VERSION`(비밀 아님, wrangler vars)을 반환한다. 앱은 컴파일된 `CARGO_PKG_VERSION`과 비교해 `최신 버전이에요` / `업데이트가 있어요`를 보여 준다. 조회 실패·값 없음·파싱 불가면 현재 버전만 보여 준다(오류 문구 없음).
5. **API**: 답글 목록은 `created_at ASC, id ASC`로 정렬하고, 루트 응답은 앞 2개만 인라인으로 준다(`/v1/comments/{id}/replies`는 전체).

### Consequences (영향)

- 답글 순서가 API에서 보장된다(이전에는 정렬 없는 SQL 결과에 의존).
- `LATEST_APP_VERSION`은 릴리스마다 wrangler vars를 갱신하고 Worker를 재배포해야 한다.
- 1순위 A–G의 프레임별 재대조(drift)는 이번 라운드에 수행하지 못했다 — TODO에 남긴다.
- 설정의 `Screen::Login` 리다이렉트 두 곳(`settings_actions.rs` 연결·차단 해제 경로)은 공개 MVP 흐름 밖이라 사후 삭제 패스 대상으로 남긴다.

### Alternatives (대안)

- 최신 여부를 App Store 조회로 판단: 외부 네트워크·의존성이 늘고 앱 심사 상태와 어긋나 기각.
- 버전 비교 실패를 오류로 표시: 사용자 결정(현재 버전만)에 어긋나 기각.
- 답글 전체 보기를 별도 화면으로: 이번에는 같은 목록에서 펼치는 방식으로 대체하고, 별도 화면 차이를 Gap으로 기록.

## DEC-261116-mvp-rework-anonymous-identity-4db0 — MVP 피벗: 로그인 없는 기기 익명 계정과 우선순위 1 화면 재작업

- **Date**: 2026-11-16
- **Status**: Active

### Context (배경)

[Fact] Figma 새 파일 `495qN4sBhMZJT9Uooy7LUf`의 `MVP 구현 기준` 페이지(`8010:2`)가 MVP 범위를 축소·변형했고(1~4순위 티어), `Prism UI` 페이지(`3:311`)는 기존 파일과 동일해 재사용 가능한 프레임은 유효하다. 1순위 마감은 2026-11-23이다. [Fact] 사용자 결정은 다음과 같이 확정됐다: 앱 전제는 "로그인 없음 · 닉네임만 입력 · 댓글은 최신순만 · 하단 메뉴는 홈·설정 2개 · 흐름: 스플래시 → 온보딩 → 닉네임 → 동의 → 홈 → 이슈 상세", 1순위(A~G)만 이번 라운드, 빼기 항목은 진입점만 제거하고 코드는 사후 삭제 패스까지 보존, 로그인/회원가입 화면과 로그인 필요 팝업·`require_account` 게이트는 즉시 모든 도달 경로에서 제거, 동의 화면은 마케팅 수신 제거 + 베타 테스터 댓글 수집·활용 추가, 약관/개인정보/오픈소스는 앱 내 정적 문서(운영·법무 검토 중 표기), 문의하기는 URL 확정 전까지 비활성, 버전 정보는 앱 버전만, AI 댓글 초안은 이미 설정된 최저가 모델 사용·실패 시 초안 없이 작성기 유지.

### Decision (결정사항)

(1) **식별**: `POST /v1/auth/anonymous {device_id, nickname}`가 기존 `sessions` 테이블에 토큰을 발급한다. migration은 `users`에만 컬럼을 추가하고(`is_anonymous`, `device_key` 부분 UNIQUE 인덱스) `email`/`password_hash` NOT NULL 계약은 유지한다(합성 주소 `anon+<uuid>@local.invalid` + 로그인 불가 난수 해시). 같은 `device_id` 재호출은 같은 사용자 + 새 토큰을 반환한다. `owner()`/Bearer 계약을 그대로 재사용하므로 댓글·생각·본인 삭제·`mine` 로직은 변경하지 않는다. 닉네임은 앱과 API 모두 2~10 코드포인트(트림, 제어/포맷 문자 거부)로 통일하고 `PUT /v1/me/profile`도 같은 규칙을 쓴다. 앱은 `device_id`를 키체인(`device-id` 계정)에 저장하고 토큰은 기존 세션 키체인을 쓴다.
(2) **라우팅**: `core::splash_destination(onboarded, has_nickname, consented)`가 첫 실행→온보딩, 온보딩 완료·닉네임 없음→닉네임, 닉네임 있음·동의 없음→동의, 전부 있음→홈으로 보낸다. `require_account`는 삭제했고, 세션 만료는 로그인 화면 대신 같은 기기로 익명 세션을 재발급한다. 비로그인 쓰기 시도는 로그인 팝업 대신 작성기 오류 문구로 처리한다.
(3) **동의**: 온보딩 동의 화면의 4개 항목은 모두 필수이며(서비스 이용약관 / 개인정보 수집·이용 / 만 14세 / 베타 테스터 댓글 수집·활용), 수락 시 `prism-consented` 로컬 마커를 1회 기록한다. 서버 동의 레코드는 만들지 않는다.
(4) **설정**: 메인 목록을 닉네임 / 약관·정책 / 문의하기(비활성) / 버전 정보로 축소한다. 하위 뷰(차단 목록·추천 설정·공지사항·계정 관리)는 코드와 상태 머신을 보존하되 메인 목록에서 진입점을 제거한다. `SettingsView::Policy`와 `Screen::Document(DocKind)`를 추가해 정적 문서 3종을 렌더링한다.
(5) **AI 초안**: `POST /v1/ai/comment-draft {issue_id, body}`가 `OPENROUTER_MODEL`(이미 설정된 최저가 모델)을 `comment_draft` kind로 호출하고 `{draft: string|null}`을 돌려준다. 실패는 정상 응답(null)이며 캐시에 실패를 남기지 않는다. 게시는 항상 사용자 행동으로만 일어난다.

### Consequences (영향)

[Risk] 로컬 D1 migration `0020_anonymous_identity.sql`만 추가했고 원격 적용·Worker 배포는 별도 승인 사항이다. `users`의 합성 이메일은 실제 주소로 라우팅되지 않지만 `email` UNIQUE 제약을 공유하므로 충돌 확률은 UUID로 관리한다. `[Assumption]` 닉네임 2자 하한은 기존 계정의 1자 닉네임을 무효화하므로, 그런 계정은 다음 저장 시 거부된다. 로그인/회원가입/둘러보기/관심 분야 화면 코드는 남아 있으나 도달 불가이며 사후 삭제 패스 대상이다. 키체인에 `device-id` 계정을 추가해 재설치 후에도 같은 익명 계정을 유지한다.

### Alternatives (대안)

- 로그인 유지 + 익명 게스트 읽기: 사용자가 "로그인 없음 · 닉네임만 입력"을 확정해 기각.
- `device_key`를 `users` 테이블 재생성으로 UNIQUE 컬럼 추가: SQLite 테이블 재작성이 위험해 부분 UNIQUE 인덱스로 대체.
- 동의를 서버 레코드로 저장: 사용자가 기기 1회 마커를 선택해 기각.
- AI 초안 실패를 오류로 승격: 사용자가 "실패 시 초안 없이 작성기 유지"를 선택해 기각.

## DEC-022 — 이슈 상세는 issue id 직접 조회와 오프셋 상한 10,000을 따른다

- **Date**: 2026-11-03
- **Status**: Active
- **Context**: 사용자 요구("로그인 이후 처음 이슈 피드 화면에서 예전 이슈들도 볼수있게 해야함")에 따라 API(API DEC-005)가 아카이브 pool을 공개하고 `GET /v1/issues/{id}` 상세를 제공했다. 기존 브리핑 화면은 선택 기사 id만으로 `/v1/issues` 목록을 스캔해 이슈 헤더를 맞췄고, 아카이브 이슈는 목록에 없어 헤더 갱신이 불가능했다. 피드 오프셋 상한도 기존 1,000이었다.
- **Decision**: `HomeContext`에 `selected_issue` 신호를 추가하고 홈 이슈 카드 열람 시 이슈 id를 함께 전달한다. 브리핑 화면은 id가 있으면 `GET /v1/issues/{id}`(신설 `api::fetch_issue`, 경로 빌더 단위 테스트)로 헤더·요약·캐시 briefing(본문/미확인/관점/관련)을 채우고, id가 없으면(예: Search의 synthetic id) 기존 목록 스캔 + 기사 perspectives 폴백을 유지한다. briefing이 아직 없는 아카이브 이슈는 기사 perspectives로 관련 기사만 채운다. `pagination::MAX_ITEMS`를 10,000으로 상향해 API 오프셋 상한과 정렬한다. 이슈 비교 화면은 `/v1/issues`를 이슈 단위 150페이지(`ISSUES_PAGE_SIZE=150` — API `ISSUES_PAGE_LIMIT`와 동기)로 load-more 이어 읽어 1페이지 뒤 과거(아카이브) 이슈에도 도달한다. 오프셋은 소비한 이슈 수로 전진하고, 150 미만 페이지 또는 10,000 상한(`ISSUES_MAX_ITEMS`) 도달에서 요청을 중단한다. 홈 피드의 20건 페이지 계약과 `MAX_ITEMS=10,000`은 변경하지 않는다.
- **Consequences**: `Issue`에 `briefing` 필드가 추가되어 목록 응답의 캐시 briefing도 역직렬화된다(기본값 None). 모든 브리핑 진입은 기사와 이슈 id를 쌍으로 기록해야 하며, 이슈 id를 알 수 없는 진입은 반드시 None으로 지운다 — 이 계약이 어기면 이전 이슈의 id가 상세 조회에 새어 들어간다.
- **Alternatives**: 목록 스캔만 유지 — 아카이브 이슈가 목록 페이지에서 벗어나면 조회 불가라 기각. 상세 전용 신규 스키마 — 기존 `Issue` 파싱 회귀 위험이 있어 기존 필드 유지 + `briefing` 추가만 선택. 커서 페이징 전환 — API 측과 동일하게 유보.
## DEC-021 — Settings IA25/IA27/공지사항 범위 확정 (사용자 결정)

- **Date**: 2026-10-30
- **Status**: Superseded by DEC-261123-api-notices-5e1b (scope: 공지사항 소스 결정만. IA25·IA27 결정은 유효)

### Context (배경)

Settings 화면은 IA23 메인 + IA26 차단 목록까지만 구현돼 있었고, IA25(추천 설정)·IA27(계정 관리)·공지사항은 정책 미확정으로 보류 상태였다. 추천 설정이 무엇을 제어하는지(개인화 on/off만인지, 추천 기준 노출·변경까지인지), 계정 관리에 무엇을 넣을지(로그아웃/계정 삭제/이메일 변경), 공지사항 콘텐츠 소스(정적 vs API)가 미정이었다.

### Decision (결정사항)

사용자 결정 원문을 그대로 적용한다: "추천 설정 전체"; "기존 기준 전체"; "개인화만 끄기"; "로그아웃만"; "앱 내 정적 목록"; "초기 빈 목록". IA25는 개인화 on/off 토글(`GET/PUT /v1/me/recommendation`)과 "추천 기준(관심 분야) 변경" 진입(기존 Interests 화면)으로 구성하고, off는 관심 분야 기반 정렬 개인화와 추천 이유만 끄며 `추천순`/`최신순` 정렬 자체는 유지한다. IA27은 로그아웃 진입만 두고 기존 `Logout` 구현을 공유 컨텍스트로 재사용한다(계정 삭제·이메일 변경 없음). 공지사항은 API 없이 앱 내 정적 목록(초기 빈 목록)으로 구현하고 로그인 없이 열람 가능하게 한다.

### Consequences (영향)

Settings 메인은 관심 분야·추천 설정·공개 닉네임·차단 목록·공지사항·계정 관리 6개 항목이 되고, 계정 전용 항목(추천/닉네임/차단/계정)은 토큰 없는 방문자에게 로그인 안내를, 공지사항은 공개 상태로 렌더한다. 공지사항 콘텐츠는 소스가 앱 내 상수라 출시 시점 갱신에 앱 배포가 필요하다(추후 API 전환은 별도 결정). 추천 기준 변경은 Interests 화면을 재사용하므로 새 편집 UI를 만들지 않는다.

### Alternatives (대안)

- IA25를 개인화 on/off만 노출: 사용자가 "추천 설정 전체"+"기존 기준 전체"를 선택해 기각.
- off가 추천순 정렬 자체를 끄게 함: "개인화만 끄기" 결정과 다르므로 기각.
- IA27에 계정 삭제/이메일 변경 포함: "로그아웃만" 결정과 다르고 파괴적 동작 승인이 없어 기각.
- 공지사항을 API로 제공: "앱 내 정적 목록" 결정과 다르고 서버 의존을 늘려 기각.

## DEC-020 — 설정 요청 상태는 셸/세션 소유 + write-aware revision + generation/ticket 소유권

- **Date**: 2026-10-30
- **Status**: Active

### Context (배경)

설정 화면이 처음에는 값·쓰기 슬롯을 컴포넌트 로컬 신호로 소유했다. 독립 리뷰가 실제 결함을 연속 지적했다: (1) 컴포넌트 로컬 슬롯은 화면 이탈/재진입 시 같은 계정의 PUT이 겹치고, (2) 두 번째 `Logout` 인스턴스의 mount Effect가 공유 `pending`/`epoch`를 초기화해 진행 중 revoke를 무효화하며, (3) load 적용 조건이 "쓰기 진행 중인가?"뿐이라 PUT이 settle된 뒤 도착한 stale GET이 저장값을 덮고(재진입 시 이전 `Ready` 값이 남아 있어 실제로 발생), (4) 단일 `Option<i64>` 행 표시가 A 응답에서 B의 진행 상태를 지우며, (5) 완료 판정이 토큰 문자열뿐이라 A→B→A에서 반복 토큰 때문에 이전 완료가 새 pending을 해제할 수 있었다.

### Decision (결정사항)

요청이 만지는 상태는 **셸이 세션당 1개 생성하는 `SettingsState`**로 소유하고 화면은 렌더만 한다(로컬 신호는 sub-page `view`/`reload` 트리거). 쓰기는 설정별 `WriteSlot`(ticket)으로 직렬화하고, load는 시작 시 `LoadRevision` 티켓을 기록해 **"진행 중 쓰기 없음 AND 시작 이후 settle된 쓰기 없음"**일 때만 적용한다. 차단 해제는 행별 ticket을 가진 `BlockPendingSet`으로 소유하고, 완료는 **세션 generation + 요청 ticket**으로 판정한다(토큰 문자열 금지 — A→B→A ABA 차단). 로그아웃은 `pending`/`error`/`epoch`를 공유 컨텍스트로 두고 **셸에 단일 리셋 Effect**만 두며(컴포넌트별 mount Effect 금지), keychain cleanup 실패는 로그아웃 시 캡처한 generation과 일치할 때만 보고한다. 차단 해제는 DELETE 효과가 불명확하므로 성공·실패 모두 이전 목록 load 티켓을 무효화하고 권위 재조회한다(실패 경고 유지).

### Consequences (영향)

화면을 이탈·재진입해도 중복 PUT이 없고, 진행 중 요청이 마운트 해제 후에도 살아있는 세션 신호에 착지한다. 이전 세션 완료는 새 세션의 슬롯·pending을 해제하지 못한다. 순수 소유권 프리미티브는 `settings_slots.rs`에 분리돼 단위 테스트로 고정된다(파일당 <300 LOC). 대가: `error`/`toast`가 세션 소유라 화면 이탈 후에도 남고, 차단 해제 확정 시 세 값이 함께 재조회된다. 새 화면이 같은 종류의 상태를 다룰 때도 이 소유권 패턴을 따르는 것이 기본값이다.

### Alternatives (대안)

- 컴포넌트 로컬 상태 유지 + 슬롯만 세션 소유: 재진입 시 값 유실·마운트별 Effect 중복 문제가 남아 기각.
- 완료 판정을 토큰 문자열로: A→B→A에서 반복되므로 기각(generation 사용).
- load 가드를 "쓰기 진행 중"만으로: settle 후 도착한 stale GET을 통과시켜 기각(revision 사용).
- 행 표시를 단일 `Option<i64>`로: A/B 동시 해제에서 서로 지워 기각(행별 ticket 집합).
- 로그아웃 컴포넌트별 mount 리셋: 인스턴스가 2개(헤더·계정 관리)라 진행 중 revoke를 무효화해 기각(셸 단일 리셋).

## DEC-019 — 공개 닉네임은 계정 이메일과 분리한다

- **Date**: 2026-10-30
- **Status**: Active. The duplicate-allowed rule (“중복 허용”) is superseded by DEC-261124-nickname-unique-a7d2; separation, neutral default, and length decisions remain valid.

### Context (배경)

댓글·답글·프로필 통계·차단 목록의 표시명이 API에서 이메일 local part(`nicknameFromEmail`)로 파생되고 있었다(차단 목록만 비식별 중립 라벨로 임시 수정). 개인정보 경로이면서 표시 정체성 계약이었고, 앱·API 양쪽 계약 변경이 필요해 사용자 결정이 필요했다.

### Decision (결정사항)

사용자 결정 원문: "별도 공개 닉네임"; "중립 기본값 + 변경"; "중복 허용". 공개 닉네임을 계정 이메일과 분리해 API가 `users.nickname`을 직렬화하고(미설정은 중립 기본값 `프리즘 사용자`), 설정 화면에서 조회·수정한다(`GET/PUT /v1/me/profile`). 중복은 허용하며, 값은 trim·1~20 code point·control/format 문자 거부로 검증한다. 차단 목록도 고정 라벨이 아니라 **차단 대상의 공개 닉네임**을 반환한다. 앱은 local part 파생 코드를 두지 않는다.

### Consequences (영향)

이메일 local part가 댓글·답글·프로필·차단 목록 어느 응답에도 나오지 않는다. 기존 계정은 migration 백필로 중립 기본값을 받고, 닉네임을 바꾸면 이후 공개 응답에 즉시 반영된다. 닉네임이 공개 값이므로 사용자가 이메일을 입력할 수 있다는 점을 UI 문구로 정확히 안내한다("계정 이메일은 자동으로 공개되지 않아요"). 차단 목록의 표시명이 사용자 지정 값이 되어 고정 라벨의 비식별 이점은 사라지지만, 공개 닉네임 자체가 공개 정보라 문제되지 않는다. 원격 migration 미적용 시 앱 설정 기능이 실패한다(prism-api TODO).

### Alternatives (대안)

- 이메일 local part 유지: 개인정보 노출 경로이고 사용자가 분리를 선택해 기각.
- 차단 목록만 고정 중립 라벨 유지: 사용자 선택("별도 공개 닉네임")의 차단 목록 적용을 누락시키므로 기각(독립 리뷰 지적).
- 닉네임 유일성 강제: "중복 허용" 결정과 다르고 표시 문자열에 불필요해 기각.
- 이메일과 다른 값이면 자동 생성: "중립 기본값 + 변경" 결정과 다르고 사용자 통제를 줄여 기각.

## DEC-018 — 검색 요청 경로는 단일 발원 빌더에서 만든다

- **Date**: 2026-10-29
- **Status**: Active

### Context (배경)

같은 `/v1/articles` 검색 요청에 경로 작성 로직이 둘 있었다: app.rs 페이지-1은 category&q&sort&offset을 인라인 format으로, api::search_articles는 q&offset만 — 필터링된 검색의 load-more가 무필터 다음 페이지를 가져와 필터링된 1페이지에 이질 행을 병합할 수 있었다(독립 리뷰 no-ship). 또한 load-more 완료가 stale 판정 후에도 `loading_more=false`를 써 늦은 A 응답이 B의 진행 중 spinner를 내리고 더블클릭 창을 열 수 있었다.

### Decision (결정사항)

경로/인자 작성의 발원을 api.rs의 순수 함수 `articles_search_path(filter, term, order, offset)` 하나로 두고(퍼센트 인코더를 home_feed에서 api로 이동해 네이티브 테스트 가능), 페이지-1 Effect와 load-more 모두 `api::search_articles(filter, term, order, offset)`를 호출한다 — 한 검색의 모든 페이지는 offset 숫자 외 동일 문자열이다. load-more 완료는 `classify_load_more_completion(run, generation, key, LoadMoreContext)` 단일 게이트로 소유권(리셋 Effect가 generation을 bump)과 문맥을 판정하며, Discard면 spinner·페이지·경고 포함 **어떤 상태도 쓰지 않는다** — 성공/실패/spinner 해제 전부 소유자만 쓴다.

### Consequences (영향)

필터·정렬이 바뀐 검색의 모든 페이지가 같은 의미를 유지하고(실측: 사회 필터 page-1/offset=20 URL offset 외 동일, 병합 22 사회행·경제 0행), 늦은 완료가 새 요청의 상태를 오염시키지 않는다(실측: A 늦은 완료 후 B spinner 유지·무기록, B 병합 정상). 새 요청 경로가 필요하면 이 발원에 모수를 추가해야 한다 — 호출부의 인라인 경로 format은 회귀 핀이 금지한다.

### Alternatives (대안)

- search_articles에 인자만 추가하고 app.rs 인라인 format 유지 — 발원이 둘이면 다시 갈라져 기각(이번 결함의 원인 그 자체).
- 소유권 없이 stale 값 비교만 — 신호 변경과 완료 사이 배치 창에서 spinner를 잘못 내릴 수 있어 generation 소유권을 선행 판정으로 기각.

## DEC-017 — 댓글 POST 응답은 연결 여부 두 계약으로 분류한다

- **Date**: 2026-10-29
- **Status**: Active

### Context (배경)

앱의 실호 엔드포인트 `POST /v1/articles/:id/comments`(articleCommentsRoute, router.ts:125-166)는 `issue_articles` 연결 여부로 응답이 갈린다: 미연결 기사는 `recordRoute`의 200+`{items:[갱신 목록]}`, 연결 기사는 `createComment`의 201+단일 comment. 263e6fd가 목록 파싱으로 수정했지만 당시 로컬 D1 기사가 전부 미연결이라 연결 분기는 검증되지 않았고, 새 캡처 테스트는 연결 분기의 201 셰이프가 `Comment` 역직렬화에 실패함(`toComment`가 `user_id`와 `author_id`를 둘 다 보내 serde alias가 동일 필드 중복으로 거부 — GET 목록도 함께 깨짐)을 밝혔다.

### Decision (결정사항)

`api.rs`는 응답 본문의 `items` 키 존재로 분기를 분류하는 `CommentPostOutcome{Refreshed, Created}`를 반환하고(`parse_comment_post` 순수 함수 — 양쪽 모두 전체 타입 역직렬화로 검증), `Comment.author_id`의 `alias = "user_id"`는 제거한다(API가 두 필드를 항상 같이 보내므로). 호출부는 양 분기를 성공으로 명시 매치하며, 목록의 권위는 POST 응답 소비가 아니라 기존 GET 재조회(load_comments)로 유지한다 — GET은 양 분기 모두 정상 응답이므로 단일 데이터 흐름이 유지된다. 미연결 기사의 reply는 API가 parent_id를 저장하지 않아 루트로 기록되는데, 앱은 이를 재조회 목록 그대로 렌더하며 오류를 만들지 않는다(API 측 계약, prism-api 과제 후보로 기록).

### Consequences (영향)

연결 기사의 루트/답글 게시가 처음으로 정상 동작하고(실측 4/4, POST 각 1회 — 중복 없음), 연결 기사의 댓글 목록 GET도 파싱된다. 응답 본문을 소비하지 않는 호출부 구조 덕에 마커 변형만으로 충분하다. 미연결 기사 댓글의 작성자 표시 공백은 API 레코드 셰이프 한계로 남는다.

### Alternatives (대안)

- 상태에 POST 응답을 직접 적용(목록 교체/답글 삽입) — GET은 톤 필터·답글 슬라이스·정렬을 서버에서 처리하므로 셰이프 차이가 생기고 데이터 흐름이 둘로 갈라져 기각.
- alias를 유지하고 커스텀 역직렬러 — 표준 파서로 해결되는 문제에 불필요한 복잡도라 기각.

## DEC-016 — 검색 fetch 소유 분리와 요청 키 가드

- **Date**: 2026-10-29
- **Status**: Active

### Context (배경)

app.rs의 검색 fetch Effect가 `offset`을 추적(read)하는 동시에 자기 비동기 완료에서 같은 `offset`에 `accept_page`를 썼다. `accept_page`는 offset 값을 바꾸지 않지만 Leptos 0.8은 동일값 write도 통지하므로 Effect가 스스로 재발화해 ~8ms 간격 offset=0 GET을 무한 반복했다. 격리 재현 실측(2b6b079 워크트리): 3초에 400회 실행, 호출 위치 마커로 396/396이 app.rs 경로(`src=app`), 추적 deps 6종 전부 불변, explore 로컬 fetch는 1회뿐 — writer와 트리거가 모두 실측으로 확정됐다. home 피드는 동일한 Effect+완료-쓰기 구조에서 루프가 없는데, 그 차이는 `last_filter`/`last_request` 요청 키 가드였다.

### Decision (결정사항)

페이지-1 검색 요청의 소유를 app.rs 부모 Effect로 한고 offset 추적/쓰기 채널을 Effect에서 제거한다(page-1은 offset=0 고정). 재발화 차단은 home_feed::connect와 동일한 요청 키 가드(`explore_logic::SearchKey` + `should_refetch` — 동일 키는 몇 번 재실행돼도 재요청하지 않음)로 한다. 오프셋 load-more는 explore.rs 컴포넌트 로컬 소유로 복원한다: 클릭 시 로컬 Pagination 스냅샷을 찍고 전진하며, 실패 시 스냅샷을 복원해 재시도가 페이지를 건너뛰지 않게 하고, 실패를 목록을 지우지 않는 인라인 경고(home의 `cursor_error` 패턴 재사용)로 표시한다. 부모 page-1 재요청(query/filter/sort/refresh)마다 로컬 페이지 상태를 리셋하는 Effect를 둔다. 죽은 신호(`offset`, `previous_feed`)는 제거한다.

### Consequences (영향)

동일 쿼리 재제출은 0 fetch(결과 유지), 쿼리/필터/정렬/재시도 변경은 정확히 1회 page-1 fetch다. 유휴 검색 결과 화면의 fetch는 0이 됐다(수정 전 ~140 req/s). 실브라우저 회귀 16/16으로 고정했다. 남은 미해명 항목: 공통 fetch URL의 후행 `&`(home/articles 공통, API 파싱 무해) — 원인은 미특정이며 기록만 남긴다.

### Alternatives (대안)

- offset 추적을 유지하되 값 변경을 피하기 — 관측된 동일값 통지로는 재발화가 막히지 않아 기각.
- 검색을 Resource로 전환 — classify 상태 머신과의 통합 변경이 이번 결함 수정 범위를 넘어 기각. 필요 시 별도 과제로.

- **Date**: 2026-10-29
- **Status**: Active

### Context (배경)

브리핑 출처 시트가 오버레이 클릭만으로 닫혀 시트 내부 클릭도 닫기를 유발했고, Escape는 시트 요소에 바인딩돼 있었지만 포커스 이동이 없어 열린 직후 동작하지 않았다(독립 리뷰 no-ship). 홈 카테고리 시트의 `SheetFrame`은 opener 캡처·body 스크롤 잠금·닫기 버튼 포커스·복원을 이미 구현하고 있었다.

### Decision (결정사항)

`home_sheet.rs`의 `lock_body`/`restore_sheet`를 `pub(crate)`로 공개하고 모달 시트는 이를 재사용한다. 시트 마크업은 `role="dialog"`+`aria-modal`+`tabindex="-1"`, 내부 클릭 `stop_propagation`, 오버레이 클릭 닫기, Escape `prevent_default`+닫기를 포함한다. 브리핑 출처 시트를 첫 적용처로 삼고, 새 시트는 이 계약을 따른다.

### Consequences (영향)

이 계약을 채택한 시트(홈 `SheetFrame`과 브리핑 출처 시트)는 동일한 포커스/스크롤/Escape 동작을 갖는다. 새 모달 시트도 이를 따른다. 댓글·지도 시트는 아직 미적용이고, `ConfirmDialog`는 등가 계약을 자체 구현해 유지한다 — 이들의 전환은 별도 과제다(TODO 참조).

### Alternatives (대안)

- 시트마다 계약을 인라인 재구현 — 표준화가 깨져 재리뷰에서 반복 지적될 수 있어 제외한다.
- 포커스 트랩 라이브러리 도입 — 현재 요구(포커스 이동·복원·잠금)는 기존 헬퍼로 충족되어 제외한다.

## DEC-014 — Figma 시각 칩은 44px 타깃 안의 30px pill로 구현

- **Date**: 2026-10-29
- **Status**: Active

### Context (배경)

Figma `ReactionChip 4007:418`과 `ToneFilterChip 4007:419`은 시각 높이 30px이지만, 앱 전역 불변량은 44px 최소 터치 타깃이다(README/PLAN 제약). 첫 구현은 44px 버튼 자체를 칩 배경으로 칠해 시각·터치 기하가 모두 어긋났다.

### Decision (결정사항)

시각 칩은 내부 30px pill(컴포넌트 배경·라벨)로 렌더하고, 바깥 버튼은 배경 없는 44px 인터랙션 타깃으로 둔다(`.reaction-chip > .reaction-pill`, `.comments-filter-trigger > .comments-filter-pill`). 접근성 속성(aria-label 개수 포함, aria-pressed, aria-haspopup/expanded)은 버튼에 유지한다.

### Consequences (영향)

마크업에 pill 래퍼 한 단계가 추가되지만 시각·터치·접근성이 동시 충족된다. 같은 패턴을 쓰는 새 칩은 이 구조를 따른다. Figma 시각 높이가 30px 미만으로 더 작아지는 컴포넌트가 나오면 동일 원칙을 적용한다.

### Alternatives (대안)

- Figma대로 30px 버튼으로 축소 — 44px 터치 불변량 위반이라 제외한다.
- 44px를 유지하되 배경만 30px 높이로 칠하는 방식 — 배경이 버튼을 채워 동일 문제가 재발해 제외한다.

## DEC-013 — Figma 충실도 수정은 노드 근거로만 적용한다

- **Date**: 2026-10-29
- **Status**: Active

### Context (배경)

사용자 요청("그림자나 폰트가 너무 단초롭고 조화롭지가 못함")을 계기로 CSS를 Figma와 맞추는 과정에서, 근거 없는 일괄 치환이 다른 화면의 승인된 스타일을 훼손할 위험이 확인됐다. 실제로 Foundations 스케일에 없는 600이 코드 곳곳에 있었고, 전역 치환은 미확정 표면(`.page label`, `.ai-summary a`)을 건드린다.

### Decision (결정사항)

충실도 수정은 (1) Figma 노드 ID(프레임·컴포넌트) 근거를 커밋 메시지/주석에 남기고, (2) 근거 없는 속성(무게·색·포커스)은 바꾸지 않으며, (3) 근거가 있으면 Foundations 토큰/컴포넌트 값을 우선 사용한다. 결정된 예외(DEC-009 대비 예외, 유지된 600 2곳)는 TODO/MEMORY에 기록한다.

### Consequences (영향)

수정 속도는 느려지지만 독립 재검토가 노드 단위로 가능해진다. 회귀 테스트(`tests/test_figma_typography_tokens.py`)가 근거 값을 고정해 재발을 막는다. 노드 근거가 없는 항목은 TODO로 남긴다.

### Alternatives (대안)

- Foundations 토큰으로 일괄 치환 — 근거 없는 화면 변경과 토큰 스케일 밖 값(예: Body/16-Medium) 처리 문제로 제외한다.
- 디자이너 확인 없이 Figma 샘플 카피를 문구로 승격 — README의 샘플 데이터 금지 규정과 충돌해 제외한다.

## DEC-012 — Phase 2 홈 cursor 및 추천 근거 계약

- **Date**: 2026-10-27
- **Status**: Active

### Context

Redesign Phase 2 홈은 회원/게스트 새 이슈 표시와 관심사 기반 추천을 제공한다. 기준시각의 기기 간 일관성 및 실패 시 읽음 상태 보호를 위해 교차 프로젝트 결정이 필요하다.

### Decision

사용자 결정: “계정별 마지막 홈 조회 이후 (권장)”; “전체 이슈, 서버 집계 (권장)”; “피드 로드 성공 후 (권장)”; “관심 분야 일치 시만 (권장)”. 회원 기준시각은 API가 계정별로 저장하고 전체 이슈를 집계한다. 게스트 기준시각은 기기 로컬에 저장한다. 앱은 피드 로드 성공 후에만 해당 기준시각을 갱신하고, 관심사와 카테고리가 일치하는 경우에만 추천 이유를 표시한다.

### Consequences

앱은 기존 home/feed 상태 흐름에 cursor 동기화를 통합하고 게스트 저장소 값을 별도로 관리한다. API response semantics는 sibling API DEC-002를 따른다. 원격 D1 변경이나 배포는 포함하지 않는다.

### Alternatives

- 홈 진입 즉시 cursor 갱신은 피드 로드 실패를 읽은 것으로 기록할 수 있어 제외한다.
- 클라이언트가 현재 페이지를 세는 방식은 전체 이슈 서버 집계 계약과 달라 제외한다.

## DEC-011 — 시작·로그인 이메일 비밀번호 흐름 유지

- **Date**: 2026-10-27
- **Status**: Active

### Context

Figma IA02 `26:2634/2689/2747`는 이메일 입력, 처리 중, 실패 상태를 보여 주며 별도의 비밀번호 입력 화면은 포함하지 않는다. Handoff `25:2885`는 password/auth 다음 화면과 가입 화면은 별도 제작 대상으로 표시한다. 기존 API `POST /v1/auth/login` 및 `/register`는 이메일과 12~128자 비밀번호를 요구하며 이메일 OTP나 OAuth endpoint는 없다. 사용자는 verbatim “기존 비밀번호 API 유지 (권장)” 및 “버튼만 표시 (미동작)”를 선택했다.

### Decision

IA02 이메일 화면 뒤에 같은 Phase 0 토큰을 사용하는 추가 비밀번호 입력 단계를 둬 기존 이메일·비밀번호 API를 호출한다. 가입은 비밀번호 → 약관 동의 → 관심 분야 선택 순으로 유지한다. Kakao, Google, Apple 버튼은 Figma대로 렌더링하고 탭 시 “준비 중” 안내만 표시하며 네트워크 요청을 하지 않는다. 약관에는 저장소/Figma에 있는 문구만 사용하고, 존재하지 않는 법률 본문은 만들지 않는다.

### Consequences

13개 지정 Figma 프레임은 유지되며 로그인 비밀번호/가입 비밀번호 상태는 별도 화면 상태로 추가된다. Debug build에는 `login-password` 및 `register-password` fixture route를 제공한다. SSO는 실제 연동이 아니며 연구용 UI placeholder다. Terms 동의는 기존 local UI state로만 처리하며 법률 본문/동의 API를 추가하지 않는다.

### Alternatives

- Email OTP/magic-link API 추가: Figma email-only appearance와 맞지만 delivery provider, 검증·만료 contract, credentials가 현재 정해져 있지 않아 제외.
- 실제 OAuth provider integration: 기존 API와 credential/callback contract가 없고 사용자가 SSO를 “버튼만 표시”로 선택해 제외.

## DEC-010 — Figma 8개 전체 category 계약으로 교체

- **Date**: 2026-10-27
- **Status**: Active

### Context

사용자는 “Figma 8개로 전체 교체”라고 결정했다. 최종 Figma `tTZI0OhLwdCGmbT7RSi0Si`의 새 taxonomy는 정치, 사회, 경제, 국제, 환경, 과학·기술, 교육, 문화다. 기존 DEC-006의 앱/API 공통 8개는 관심 분야 선택 프레임 `25:2370`, `25:2480`, `25:2601`과 달랐다.

### Decision

DEC-006을 supersede하여 앱/API의 관심 분야, 홈·탐색 선택지, 기사·이슈 category contract를 Figma의 8개 값과 순서로 통일한다. 사용자는 “변환 후 생활·스포츠 제거”라고 결정했다. API migration은 `IT과학→과학·기술` 변환과 `생활`·`스포츠` legacy 제거를 수행하며 로컬 D1에서만 검증한다. 원격/운영 migration 적용은 별도 명시 승인 전 금지한다.

### Consequences

기존 `생활` Daum route는 새 taxonomy에 맞지 않아 제거한다. Daum `/tech`는 `과학·기술`로 분류한다. Daum에서 신뢰할 `환경`·`교육` section source가 확인되지 않아 선택지는 노출하되 ingestion은 하지 않으며, sports는 새 taxonomy에 포함되지 않는다. migration이 종속 사용자 데이터가 참조 중인 비지원 article을 제거하지 못하면 FK 오류로 중단하며 연관 사용자 데이터를 자동 삭제하지 않는다.

### Alternatives

- 이전 DEC-006의 단일 taxonomy 유지: 사용자의 최종 Figma 전체 교체 결정과 충돌한다.
- 근거 없이 Daum section을 `환경` 또는 `교육`으로 분류: 기사 의미를 임의 추정하므로 제외.

## DEC-009 — 사용자 승인 Figma 색상 대비 일괄 예외

- **Date**: 2026-10-27
- **Status**: Active

### Context

최종 Figma는 디자인 상태별 색 조합을 지정하며 일부 일반 크기 텍스트 대비가 WCAG AA 4.5:1에 미달한다. 확인된 예는 Controls Primary `8:10` (`#FFFFFF`/`#6478FF`, 3.70:1), 선택된 InterestChip `9:38` (`#6478FF`/`#DCEBFF`, 3.06:1), 선택된 MapBubble `4044:493` (`#FFFFFF`/`#6478FF`, 3.70:1)이다. 사용자는 정확히 “전부 Figma 그대로 (일괄 예외)”라고 결정했다.

### Decision

모든 Figma UI 상태에서 Figma에 지정된 색상 조합을 그대로 사용한다. 이 결정은 위의 예시와 향후 단계에서 발견되는 그 외 Figma 원본의 sub-AA 텍스트 색 조합에도 포괄적으로 적용되는, 사용자가 승인한 일괄 접근성 예외다. Figma 기반 화면의 색을 접근성 대비만을 이유로 변경하기 위해 추가 승인을 묻지 않는다.

### Consequences

일부 Figma 텍스트 색 조합은 WCAG AA 일반 텍스트 기준을 충족하지 않는다. Figma 색 조합은 변경하지 않는다. 이 예외는 Figma에서 정한 상태·표면의 조합에만 적용하며, Figma에서 지정하지 않은 새 색 조합이나 상호작용/정보구조의 접근성 결함까지 승인하는 것은 아니다. 각 후속 구현/검토 보고서는 확인된 대비 미달 조합을 Gaps에 열거한다.

### Alternatives

- Figma가 지정한 각 색 조합을 WCAG AA에 맞게 개별 조정: “전부 Figma 그대로 (일괄 예외)”와 충돌하므로 제외.
- Figma와 맞는 accessible alternate 색상 세트를 추가: 사용자가 선택한 정확한 Figma fidelity 범위 밖이므로 현재 foundation에는 추가하지 않는다.

## DEC-008 — 최종 Figma 파일과 공용 UI 기반

- **Date**: 2026-10-27
- **Status**: Active

### Context

사용자가 “Prism 디자인_전달용 (최종본) 이거에 맞춰서 해줘야함”이라고 최종 Figma(`tTZI0OhLwdCGmbT7RSi0Si`)를 지정했다. 기존 Figma key `kJ0dQTLBozbP1P5T2S0FQo`는 더 이상 화면 구현 기준이 아니다. 새 파일은 Foundations `10:268`, Brand & System `7:2`, Controls `8:9`, Content `10:135`, Prism UI 9개 섹션을 제공한다.

### Decision

새 Figma를 유일한 디자인 출처로 사용한다. Phase 0은 Foundations의 색상·타이포그래피·간격·반경·그림자 토큰과 재사용 UI primitives를 먼저 마련하고 기존 제품 화면은 보존한다. 9개 섹션의 화면 구현 및 최종 시뮬레이터 비교는 후속 작업이다.

### Consequences

공용 CSS tokens는 `design-system.css`, 재사용 Leptos components는 `src/components.rs`에 둔다. README와 프로젝트 핸드오프는 새 Figma key와 9개 섹션 표를 가리킨다. Phase 0 기반 추가는 전체 화면의 시각적 일치 또는 기기 수용 완료를 의미하지 않는다.

### Alternatives

- 기존 Figma key 사용: 사용자가 지정한 최종본과 충돌하므로 제외.
- 화면 전체를 공용 기반과 동시에 재작성: 사용자가 지정한 Phase 0 foundation 범위를 넘어 후속 섹션 작업과 통합한다.

## DEC-007 — iOS/macOS Keychain 세션 복원

- **Date**: 2026-10-27
- **Status**: Active

### Context

P4 requires restoring authenticated sessions after app restart without placing the token in web storage. The user chose verbatim: “iOS 키체인 직접 저장 (Recommended)”. No secure-store Tauri plugin was already wired.

### Decision

Use the Rust `keyring` crate pinned to exact version `=3.6.3` with its `apple-native` backend, compiled only for macOS/iOS. Narrow Tauri commands store, load, and delete the session token in the platform Keychain. The app restores at launch without a password prompt; tokens are never persisted in localStorage.

### Consequences

The OS Keychain protects the persisted token and the API remains the authority for session expiry. Keychain access failures are surfaced to the user; an invalid API session clears in-memory state and attempts token-matched Keychain deletion. Native store/load/delete calls are serialized within the app process. Browser-only preview explicitly remains memory-only and explains that persistence limit. The keyring dependency is target-specific and its exact version is noted here and in `src-tauri/Cargo.toml`.

### Alternatives

- Tauri Stronghold: not selected because vault access requires a password/key lifecycle and conflicts with automatic no-password restore.
- localStorage or a webview file: excluded because these are not platform secure stores.
- Keep memory-only sessions: excluded by the restart-restore requirement.

## DEC-006 — 본문 수집·OpenRouter 요약 및 공통 8개 카테고리

- **Date**: 2026-10-26
- **Status**: Superseded by DEC-010 (category contract only)

### Context

사용자가 기존 metadata-only 제품 범위를 확장하고 기사 본문을 수집한 뒤 기사와 이슈 단위 요약을 원한다고 확정했다. Figma는 다섯 개가 아닌 여덟 개 분야를 정의한다.

### Decision

직접 Naver News/Daum News 페이지를 크롤링해 목록과 본문을 수집하고 본문은 D1에 저장한다. OpenRouter를 통해 기사 및 이슈 요약을 제공하며 월 비용 상한 `$20` 도달 시 생성을 중단하고 기존 요약/metadata는 유지한다. 카테고리는 정치, 경제, 사회, 국제, IT과학, 문화, 생활, 스포츠 순서로 앱/API에서 동일하게 사용한다. `기술` articles/interests는 신규 migration에서 `IT과학`으로 변환한다.

### Consequences

DEC-002의 metadata-only/5-category 결정은 이 결정으로 대체된다. 크롤링 적법성·robots·prompt injection 및 예산의 동시성 안전성은 구현 전 검증한다. 구현 상태와 단계별 기준은 부모 `.agents/HANDOFF.md`에 기록한다.

### Alternatives

- Metadata-only contract 유지: 새 확정 제품 범위와 충돌하므로 제외.
- 같은 category를 같은 issue로 간주: clustering 없이 이슈 요약이 성립하지 않으므로 제외.
- `$20` 도달 시 기존 요약도 숨김: 사용자 결정에 반하므로 제외.

## DEC-005 — Native scrypt 전환과 운영 CPU 비용 확인

- **Date**: 2026-10-26
- **Status**: Active

### Context

[Fact] 기존 Argon2id 설정의 운영 로그인 smoke에서 `workersInvocationsAdaptive` CPU P99가 1,460,756 µs, wall P99가 약 1.89 s였다. workerd test benchmark는 약 93 ms여서 운영 CPU를 약 15배 낮게 나타냈다. 사용자는 “네이티브 scrypt로 교체 (Recommended)”를 선택했다. 배포 직전 D1 `SELECT COUNT(*) FROM users`는 0이었다.

### Decision

`node:crypto` 네이티브 scrypt를 OWASP 동등 방어 설정 `N=2^15, r=8, p=3`, key length 32 bytes, 16-byte random salt로 사용한다. Node 기본 32 MiB `maxmem`은 `128*N*r`와 같으므로 명시적으로 64 MiB를 전달한다. 해시 형식은 `scrypt$ln=15,r=8,p=3$<salt>$<key>`이며 strict parser는 현재 프로파일과 승인된 OWASP fallback `N=2^14,r=8,p=5`만 허용한다. Workerd의 `DEFAULT_MAX_SCRYPT_COST=2^20`에서 현재 프로파일 cost `786432`는 한도 이하다. D1에 기존 사용자가 없으므로 Argon2id legacy verifier와 `@noble/hashes` 의존성은 제거한다. 기존 전역 `PASSWORD_HASH_LIMITER` 30회/60초/location 설정 및 per-IP D1 제한은 변경하지 않는다.

### Consequences

[Fact] 배포 후 운영 smoke window의 8개 요청 중 nonexistent-email dummy scrypt login 1건을 포함해 CPU P50 746 µs, CPU P99 235,184 µs, wall P99 481,220 µs를 측정했고 login curl `time_total`은 0.971196 s였다. [Fact] 이전 Argon2id CPU P99 대비 약 6.2배 낮은 관측치다. [Risk] p99는 혼합 요청 window의 production proxy이며 개별 KDF CPU span은 제공되지 않았다. 설정 rate cap 기준 계산은 약 7.06 CPU seconds/minute/location이나 Rate Limiting binding은 approximate/eventually consistent여서 초과 가능하다. provider secrets는 여전히 미설정이라 뉴스 feed는 비어 있다.

P5에서 limiter key를 account digest별로 분리하고 per-IP 제한을 유지했다. 현재 결정은 부모 `.agents/DECISION.md`의 DEC-008을 따른다.

### Alternatives

- OWASP fallback `N=2^14,r=8,p=5`: workerd가 선택한 `N=2^15,r=8,p=3`을 실행해 사용하지 않았다.
- Argon2id 유지 또는 비용을 낮춘 해시로 대체: 운영 CPU 비용이 높았지만 동등 방어 native scrypt가 실행되어 둘 다 제외했다.
- 기존 Argon2id hashes를 scrypt로 로그인 시 전환: production user count가 0이어서 migration/legacy code를 둘 이유가 없다.

## DEC-004 — 비밀번호 해시 전역 rate limit 및 계정 열거 위험 수용

- **Date**: 2026-10-26
- **Status**: Superseded by DEC-005

### Context

[Fact] API 계정 보안을 위해 IP별 D1 제한에 더해 Argon2id 실행 전체를 제한하라는 사용자 결정이 있었다: “전역 rate limit 추가 (Recommended)”. 과거 workerd 벤치마크는 해시당 약 93ms였으나 배포 version `f8df1efe-26e7-4e92-9b08-6b0f746d9d9c`의 production GraphQL은 CPU P99 1,460,756µs, wall P99 약 1.89s를 보였다. 따라서 과거 벤치마크는 실제 Argon2id 비용을 약 15배 낮게 나타냈다. [Fact] Cloudflare Rate Limiting binding은 location별로 근사 적용되며 eventual consistency 때문에 설정 임계값을 초과할 수 있다 ([Cloudflare docs](https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/)).

### Decision

고정 키 `password-hash-executions`에 `limit=30`, `period=60`인 `PASSWORD_HASH_LIMITER` Workers binding을 추가한다. D1의 IP 제한을 통과한 뒤 각 Argon2id 실행 직전에 binding을 확인하고 초과 시 기존 `429 {"error":"rate_limited"}` 응답을 사용한다. 사용자 승인에 따라 대규모 공격 시 정상 로그인도 잠시 429를 받을 수 있는 trade-off를 수용한다. 중복 가입은 Python과 같이 한 번 해시한 뒤 409를 반환하며 두 번째 login hash는 수행하지 않는다.

### Consequences

[Fact] 확인한 계정의 10개 기존 Worker 최신 버전 중 `ratelimit` binding은 없었다. namespace ID `2414291535942553`은 양의 고유 정수로 설정했다. [Fact] 과거 Argon2id production CPU P99 1.46s라면 30회 제한에서 약 43.82 CPU seconds/minute/location에 해당했으며, 이는 해시 전환의 동기였다. DEC-005는 native scrypt의 production 결과로 이 추정치를 대체한다. [Risk] 제한은 전 세계 단일 엄격 한도가 아니며 Cloudflare location별 근사치다. [Risk] 중복 이메일의 409는 계정 등록 여부를 드러내는 enumeration 위험이며, 원본 Python 동작 및 사용자 승인에 따라 유지한다.

### Alternatives

- IP별 D1 limiter만 유지: 여러 IP를 사용하는 공격에서 해시 총량을 제한하지 못하므로 제외했다.
- 강한 해시 설정을 낮춰 처리량을 확보: 현재 OWASP Argon2id가 동작하므로 제외했다.
- 전 세계 엄격 한도 저장소를 추가: 새 지출과 강한 일관성 저장소가 필요해 제외했다.

## DEC-003 — Cloudflare Worker 및 D1 API 배포

- **Date**: 2026-10-26
- **Status**: Active

### Context

[Fact] API를 Python/Docker에서 TypeScript Worker와 D1으로 바꾸고 기존 HTTP 동작·보안 계약을 유지해 `https://prism.bdev.io`에 배포한다는 요구사항이 있다. API 프로젝트는 이 앱 Git 저장소 밖에 있다. 사용자는 D1과 이번 배포를 명시적으로 승인했다. 새 데이터베이스로 이전할 기존 데이터는 없다. 제공자 비밀값은 배포 범위에서 제외하기로 했다.

### Decision

유일한 API 구현은 D1을 사용하는 TypeScript Cloudflare Worker로 운영하고, 매시간 Cron 수집과 Wrangler/D1 로컬 개발을 사용한다. 앱 기본 주소를 `https://prism.bdev.io`로 바꾸되 컴파일 시 `PRISM_API_URL` 재정의는 유지한다. 운영 CSP와 로컬 전용 `devCsp`를 분리하고 기사 메타데이터 전용 계약을 유지한다. 별도 승인 없이 제공자 비밀값을 설정하지 않는다.

> DEC-006은 본문의 저장 범위에 관한 이 결정 일부(metadata-only)를 대체한다. Worker/D1, API origin, CSP 및 secret 승인 경계는 계속 유효하다.

### Consequences

[Fact] Python 및 Docker API 원본은 외부 백업을 만든 뒤 삭제했다. [Risk] Naver/Kakao 비밀값을 설정하기 전까지 뉴스 피드는 비어 있다. [Risk] 이번 변경은 이메일 소유 확인·복구나 기기 수용 테스트를 추가하지 않으며 기존 8개 대 5개 분야 불일치도 해결하지 않는다.

### Alternatives

- Python/Docker를 유지해 컨테이너로 배포: 목표 실행 환경이 Workers이고 D1 사용도 승인되어 제외했다.
- Workers 지원을 단순화하려 비밀번호 해시를 약화하거나 무거운 의존성을 추가: OWASP 강도의 Argon2id 매개변수를 유지하기로 해 제외했다.

## DEC-002 — 연구용 기사 링크 메타데이터와 로컬 API 경계

- **Date**: 2026-10-19
- **Status**: Superseded by DEC-006

### Context

[Fact] 사용자는 01~07 전체 구현, `../prism-api`의 Docker 백엔드/DB, 네이버 뉴스·다음 뉴스 수집을 요청하고, 수집 범위를 “메타데이터·링크만”, 다음 검색 방식을 “공식 웹 검색 활용”, 관점을 “출처별 기사 비교”로 결정했다. 이메일 가입에는 소유 확인과 복구를 제외하고 SSO 버튼, 약관·알림·보상은 MockUp으로 지정했다.

### Decision

앱은 타입이 지정된 화면 상태와 HTTP 어댑터를 통해 형제 디렉터리의 단일 Python 표준 라이브러리 API에 연결한다. API는 Docker 내부 SQLite에 사용자·세션·기사 메타데이터·관심사·저장·댓글·생각 기록을 저장하고, 공식 Naver Search 뉴스와 Kakao Daum 웹 검색에서 허용 호스트의 HTTPS 기사 링크·제목·출처·날짜만 수집한다. 관점 화면은 같은 분야의 출처 링크를 비교하며 대립 관계·요약을 생성하지 않는다. 구독형 클라이언트-only Mock 방식은 요청된 백엔드/DB/실데이터 계약을 만족하지 못하므로 기각한다.

### Consequences

[Risk] 실제 키와 네트워크 실행 검증 전에는 기사 표시를 보장할 수 없다. 웹 검색은 다음 뉴스 전용 API가 아니므로 결과 누락·오분류 가능성이 있다. 로그인은 비밀번호를 사용하지만 이메일 소유 확인과 복구가 없어 연구 외 공개 운영에 적합하지 않다. 브라우저의 토큰은 메모리에만 보관되며 재실행하면 재로그인이 필요하다. 01~07 디자인 전체의 개별 상태 및 iOS 검증은 남아 있다.

### Alternatives

- 클라이언트 전용 가상 기사·로그인: 백엔드/출처 요구를 충족하지 못한다.
- 기사 본문 수집·생성 요약: 사용자가 제한한 메타데이터·링크 범위를 위반한다.

## DEC-001 — 최종 디자인 전달 파일을 브랜드·자산 기준으로 사용

- **Date**: 2026-10-19
- **Status**: Active

### Context

[Fact] 사용자가 새 [Prism 디자인 전달용 Figma](https://www.figma.com/design/kJ0dQTLBozbP1P5T2S0FQo/Prism-%EB%94%94%EC%9E%90%EC%9D%B8_%EC%A0%84%EB%8B%AC%EC%9A%A9)를 갱신 기준으로 지정했다. 파일에는 Handoff, component, Prism UI 3개 페이지가 있으며 Handoff `36:4403`에 블루/그레이 토큰, component `7:2`에 새 `Logo/*`와 `Character/*`, `6:2`에 `Icon/*`이 있다. 기존 환영 화면은 이전 brand-kit의 세 색 삼각형을 사용했다.

### Decision

새 Figma 파일을 브랜드와 자산의 단일 디자인 기준으로 사용한다. 로고를 임의로 다시 그리지 않고 Figma 컴포넌트를 직접 추출한다. 기존 화면의 브랜드, 번들 아이콘, 프로젝트 문서를 동기화한다. **전체 제품 화면 구현은 별도 후속 작업**으로 구분한다.

### Consequences

[Fact] 로고가 세 색 삼각형에서 파란 그라디언트 방사형 심볼/워드마크로 바뀌고, 앱 번들 아이콘도 이를 사용한다. [Risk] 로고 원본은 흰 배경의 래스터여서 투명 배경과 무한 확대를 지원하지 않는다. [Risk] 디자인의 예시 콘텐츠/미완성 인증·알림·보상 흐름과 외부 이미지 사용권은 별도 확정이 필요하다. iOS 실화면 및 01~07 화면·상태 구현은 후속 검증 대상으로 남는다.

### Alternatives

- 기존 삼각형 SVG의 색만 바꾸기: 새 원본의 형태와 그라디언트를 보존하지 못하므로 기각.
- 임의로 벡터 경로를 추정해 재제작하기: 원본과의 시각적 편차, 출처 혼동의 위험이 있어 기각. 디자이너가 벡터 마스터를 제공하면 추후 대체한다.
