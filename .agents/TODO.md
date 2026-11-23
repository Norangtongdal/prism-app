---
project: prism-ui
created: 2026-10-08
updated: 2026-11-19
---

# TODO

## Spec alignment (2026-11-24) — 명세서·QA 후속 항목

- [ ] Playwright E2E로 QA 테스트 케이스(A·B·C·D·E·F·G·K·X·H·N)를 구현한다. 다음 세션 범위. / DEC-261124-kept-excluded-features-c4f1.
- [ ] 4-10 초안 생성 실패 시 “빈 입력창 + 오류 토스트”: 현재는 실패해도 댓글 탭으로 이동만 하고 토스트가 없다. 교차 화면 토스트 채널이 필요하다. / 명세서 4-10, QA D-12.
- [ ] 6-9 “내 의견으로 지도 앞당기기” 후 입력창 바로 포커스(QA K-05): 현재는 댓글 탭만 열린다. / 명세서 6-9.
- [ ] 4-1 댓글 목록·의견 지도 데이터는 탭을 바꿀 때 여전히 다시 불러온다(이슈 데이터만 공유, QA C-02 부분). / 명세서 4-1.
- [ ] 문의하기 URL 확정 후 `SUPPORT_URL` 설정 (사용자 답변 대기). / DEC-261124-kept-excluded-features-c4f1 (기존 문의하기 결정).
- [ ] 슬로건·온보딩 멘트·약관 전문 교체(내용 작성 필요). / 명세서 1-1, 1-2, 1-7.
- [ ] 명세서 “빼기” 목록 해석 확인: 홈 정렬·분야 필터·추천 이유 등 나열되지 않은 항목을 유지하는 것이 사용자 의도인지 확인. / DEC-261124-kept-excluded-features-c4f1.
- [ ] 닉네임 중복 검사는 API 유일성 배포 후 실제로 동작한다. 배포 전에는 409가 오지 않는다. / DEC-261124-nickname-unique-a7d2.

## Round 12 (2026-11-19) — 실기기·정합 확인 대기 항목

- [ ] 댓글 입력 바 키보드 추적(`visualViewport`) 실기기 확인: 키보드가 열리면 입력 바가 키보드 바로 위에 붙고, 닫히면 안전 영역 하단으로 돌아가는지. / DEC-261119-keyboard-chip-9e2a.
- [ ] 홈 카드 대표 사진 실기기 확인: 이미지가 있는 카드에만 76px 썸네일이 보이고, 없는 카드에는 빈 자리가 없는지. / DEC-261119-article-image-change-note-6a4e.
- [ ] 의견 지도 버블 가로 오프셋: 캔버스 353px, Figma 좌표 393px 기준. 실기기에서 버블 가로 위치를 확인하고 필요하면 캔버스 여백을 조정한다. / DEC-261119-figma-micro-geometry-5a8c.
- [ ] 182 로딩 행 위치: 카드 높이를 아직 재측정하지 않았다. 실기기에서 로딩 행 위치를 확인한다. / DEC-261119-figma-micro-geometry-5a8c.
- [ ] ASC/TestFlight 처리 상태 확인(0.2.12–0.2.15): 우리 쪽에서 확인하지 않았다. 사용자 확인은 0.2.11(12)만 있다.
- [ ] 문의하기 URL 대기: `SUPPORT_URL`(`src/screens/settings_logic.rs`)은 `None`이고 행은 비활성이다. URL이 오면 이 상수만 바꾼다.
- [ ] 파이썬 테스트 기존 실패 24건(develop 기준선) 해소: 이번 범위 밖. 신규 실패는 0을 유지한다.
- [x] B 변경 내용과 기사 대표 이미지 실시간 검증 완료(2026-11-19 14:00 UTC 실행 후). API 쪽 기록은 prism-api TODO Round 12 참조.

## Current Session

- [x] (2026-11-19) MVP 2순위: 답글 인라인(오래된 순 2개)·답글 더 보기·답글 입력 모드, 6-4 공통 교차점 토글 재노출, 4-6 출처 시트를 홈 출처 수·브리핑 헤더에서 열기(8010:5292/5441/5443/5497/5359) / DEC-261119-mvp-tier2-4-7c2e.
- [x] (2026-11-19) MVP 3순위: 4-11 비공개 기록 저장(토스트, 현재 탭 유지), 5-10 AI 생각 질문 바(기존 suggest bar 재사용), 6-5 지도 읽는 법(ⓘ 시트 기존), 6-9 지도 앞당기기(기존 insufficient 상태), 8-6 닉네임 수정 시트(2~10자) (8010:5538/5621/5715/5717/5791) / DEC-261119-mvp-tier2-4-7c2e.
- [x] (2026-11-19) MVP 4순위: 5-4 AI 톤 필터 토글 재노출(정렬은 숨김 유지), 차단 관리 링크 제거, 숨긴 댓글 '허용 범위 내 보기'→순화 문장·'다시 숨기기'(8010:5796/5842/5875) / DEC-261119-mvp-tier2-4-7c2e.
- [x] (2026-11-19) MVP G 8-14 버전 정보: `GET /v1/app/version`(LATEST_APP_VERSION vars) + 앱 비교 라벨, 실패 시 현재 버전만 / DEC-261119-mvp-tier2-4-7c2e (DEC-261116 버전 조항 대체).
- [x] (2026-11-19) 1순위 A–G 프레임별 재대조: 텍스트 추출(`get_figma_data`)로 8010:26·58·75·101·114·133·156·182·214·254·260·299·309·375·436·501·558·601·632·653·677·698·734·773·807·842·874·905·946·977·1028·1063·1088 및 메모 154·212·307·599·944·1061·1168 대조. 수정: 6-4 결과 시트의 프레임에 없는 제목·설명 제거(`opinion_map.rs`). 의도적 차이: 문의하기 비활성(Q1), 버전 라벨 `최신 버전이에요`/`업데이트가 있어요`(사용자 Q2 결정, 프레임은 `최신 버전`) / DEC-261116-mvp-rework-anonymous-identity-4db0, DEC-261119-mvp-tier2-4-7c2e.
- [x] (2026-11-19) 5-7 답글 전체 보기: 기존 reply thread(`reply_parent_id`)에 진입점 연결(`답글 N개 더 보기` → `open_thread`), 삭제된 원댓글은 '삭제된 댓글이에요' + 답글 유지(8010:5377), 숨김·없음은 '볼 수 없는 댓글이에요'(8010:5393). 6-4 결과 시트 문구는 5497과 대조 완료 / DEC-261119-mvp-tier2-4-7c2e.
- [x] (2026-11-19) 시각 검증 1차(Chrome headless, 디버그 fixture, 393×852): 5-7 스레드 헤더 아이콘·제목 정렬(`comments.css` `.comments-replies-header`), 스레드에서 이슈 헤더·탭 제거, 답글 입력 placeholder(prefill 제거), 5-16 목록 유지 + 대상 강조 `#DCEBFF`(`is-reply-target`), 메인 composer 숨김(reply 모드), 홈 출처 수 버튼 평문화(`home.css`), 4-6 출처 행 구조(매체·제목·시각) 정렬(`styles.css`). 출처별 시각 `오늘 HH:MM`/`어제 HH:MM` 추가 / DEC-261119-visual-pass-factual-sources-5f3a.
- [x] (2026-11-19) Figma 래스터 대조: `download_figma_images`로 프레임 PNG를 받아(`.figma-scratch`, 저장소 밖, 대조 후 삭제) Chrome 렌더와 나란히 비교. 수정: 6-4 시트 오버레이·✕·제목색, 하단 메뉴 `피드`, 5393 unavailable을 EmptyState(중앙·아웃라인 버튼), 4-6 hero 크레딧 `사진 · 샘플 이미지` / DEC-261119-visual-pass-2-9e41.
- [x] (2026-11-19) 웹 프리뷰 54px 오프셋 원인 확정: Chrome headless 최소 창 폭 500px → `innerWidth 500`, `.home-shell` 53.5px 가운데 정렬, 393px 크롭이 왼쪽을 잘랐다. DevTools `setDeviceMetricsOverride(393)`에서 해소(`innerWidth` 393, `scrollWidth` 393). 제품 CSS 변경 없음 / DEC-261119-visual-pass-3-4c7a.
- [x] (2026-11-19) 설정 `Screen::Login` 리다이렉트 두 곳 제거(중립 오류 문구), `save_nickname`을 `settings_nickname.rs`로 분리해 `settings_actions.rs` 269줄 / DEC-261119-visual-pass-3-4c7a.
- [ ] (2026-11-19) TestFlight 0.2.9(10) 처리 상태 read-only 확인 불가: `xcrun altool --list-apps -t ios`가 자격 증명 없이 `Either JWT (--api-issuer and --api-key) or username and app password ... is required. (30)`로 실패. 릴리스 스크립트는 Xcode 로그인 계정으로 업로드하며 저장소에 API 키 경로가 없다. 자격 증명 제공 또는 ASC 웹 확인 필요 / DEC-261119-visual-pass-3-4c7a.
- [x] (2026-11-19) fixture 잔여 보정: 8010:698(목록+입력), 8010:874(삭제된 루트+전체 목록), 8010:5584(목록+AI 질문 바), 8010:5292(업데이트 행·4번째 출처) 재현. 5584 질문 바를 입력 아래로 이동(`comments_interactions.rs`), 출처 행 외부 링크 아이콘·이슈 제목(`briefing.rs`, `styles.css`) / DEC-261119-fixture-gaps-5d2e.
- [x] (2026-11-19) 8010:5717 닉네임 시트 상단 여백: 상단 패딩 20px(`styles.css` `.settings-sheet`), 프레임과 위치 일치 확인 / DEC-261119-fixture-gaps-5d2e.
- [ ] (2026-11-19) 8010:182 홈 카드의 `AI 생성 요약` 표시 제거 여부 — 프레임에는 없고 카드 높이·로딩 위치에 영향. 사용자 결정 대기 / DEC-261119-fixture-gaps-5d2e.
- [ ] (2026-11-19) 8010:698 composer 위치(키보드 대비)는 픽셀 수준으로 검증하지 않음 / DEC-261119-fixture-gaps-5d2e.
- [x] (2026-11-19) TestFlight 0.2.11(12) 배포 완료: 사용자 확인 "0.2.11(12) 배포되었음". 재확인하지 않는다 / DEC-261119-visual-pass-3-4c7a.
- [x] (2026-11-19) 댓글 입력 바 하단 고정: 래퍼 sticky + bottom safe-area, 회귀 테스트 `CommentComposerOrderTest` 확장 / DEC-261119-sticky-entry-9c3d.
- [x] (2026-11-19) 6-4 쌍 상태 제목·안내 문장 복원, 토글 진입 규칙(버블 선택 후) / DEC-261119-sticky-entry-9c3d.
- [x] (2026-11-19) 키보드 상승: `visualViewport` 기반 `--comments-keyboard-inset` 구현 / DEC-261119-keyboard-chip-9e2a. 실기기 확인은 남음(아래).
- [ ] (2026-11-19) 키보드 상승 실기기(WKWebView) 확인 / DEC-261119-keyboard-chip-9e2a.
- [x] (2026-11-19) 4-6 변경 내용 AI 문장: migration 0022 `issue_change_notes`, 정기 패스, 예산 상한 공유, 실패 시 줄 없음 / DEC-261119-article-image-change-note-6a4e.
- [x] (2026-11-19) 5497 버블 기하(지름 보간, 순위별 슬롯, 이슈 중심)와 182 로더 행 높이(20px): get_figma_data 측정값으로 맞춤, 회귀 테스트 추가 / DEC-261119-figma-micro-geometry-5a8c.
- [ ] (2026-11-19) 5497·182 실기기 확인: 캔버스 가로 여백(353 vs 393) 차이와 카드 높이에 따른 로더 위치 / DEC-261119-figma-micro-geometry-5a8c.
- [ ] (2026-11-19) 운영 `SUMMARY_MONTHLY_CAP_MICROS` 설정 여부 확인: 미설정이면 요약·변경 내용 모두 무제한 / 사용자 확인 필요.
- [ ] (2026-11-19) 기사 대표 이미지(og:image 수집, https 검증, 이슈 대표 이미지 규칙, CSP img-src 최소 확장, [Risk] 기록): 미구현 / DEC-261119-keyboard-chip-9e2a.
- [ ] (2026-11-19) 5497 버블 기하, 182 로더 위치 재측정: 미구현.
- [ ] (2026-11-19) 4-6 변경 내용 AI 문장(한 이슈당 한 번, 기존 summary 상한 안, 실패 시 줄 없음): 미구현 / 사용자 결정 "둘 다 Figma대로".
- [ ] (2026-11-19) 5497 버블 기하, 온보딩 슬라이드 2 칩 크기: 미구현(micro-size).
- [ ] (2026-11-19) 156 썸네일: API에 이미지 필드 없음. 플레이스홀더를 모든 카드에 두면 실제 없는 사진을 표시하게 되어 보류. 실제 이미지 소스 결정 필요(Gap).
- [ ] (2026-11-19) 문의하기 URL은 나중에 제공 예정. `SUPPORT_URL`(`settings_logic.rs`)만 설정하면 된다 / DEC-261119-support-config-and-composer-order-7b1f.
- [ ] (2026-11-19) 4-6 변경 내용 문장(사용자 "둘 다 Figma대로")과 Round 8 남은 Figma 정합 항목(5497 버블 기하, 698 composer 위치, 156 썸네일 데이터, 온보딩 칩 크기, 946 진입 규칙)은 이번 라운드에서 구현하지 않았다 / DEC-261119-support-config-and-composer-order-7b1f.
- [ ] (2026-11-19) 5-16 강조 fixture 부재: `reply-empty` fixture가 목록을 렌더하지 않아 `#DCEBFF`를 캡처하지 못함. 라이브 경로는 구현됨 / DEC-261119-visual-pass-factual-sources-5f3a.
- [ ] (2026-11-19) 6-4 결과 시트(두 버블 선택 후): fixture에 pair 선택 상태가 없어 결과 패널 시각 대조 미수행 / DEC-261119-visual-pass-factual-sources-5f3a.
- [x] (2026-11-19) 4-6 출처 시트 업데이트 이력: `updates`(API 출처 수집 시각 기준)를 `업데이트` 섹션에 표시, 빈 상태 `아직 업데이트 기록이 없어요`. 차이: 프레임의 '변경 내용' 생성 문장과 출처별 시각은 미구현(Gap) / DEC-261119-mvp-tier2-4-7c2e, prism-api DEC-261119-issue-update-history-5e1a.
- [ ] (2026-11-19) 설정의 `Screen::Login` 리다이렉트 두 곳(`settings_actions.rs` 연결·차단 해제 경로) 사후 삭제 패스 대상 / DEC-261116-mvp-rework-anonymous-identity-4db0.
- [ ] (2026-11-19) 릴리스마다 prism-api `wrangler.jsonc` `LATEST_APP_VERSION`을 앱 버전에 맞춰 올리고 Worker를 재배포해야 8-14 최신 여부가 정확하다 / DEC-261119-mvp-tier2-4-7c2e.

- [x] (2026-11-16) MVP 1순위 C: 브리핑 3탭(브리핑/댓글/의견 지도 — 기존 IssueTabs 계약), 저장 토글 숨김, 대표 사진(있을 때만)→핵심 요약→본문 순서, 고정 CTA '내 생각 정리하기', 사진 로드 실패 섹션 격리(8010:214/260/299) / DEC-261116-mvp-rework-anonymous-identity-4db0.
- [x] (2026-11-16) MVP 1순위 D: 생각 버퍼 3단계 유지 + `POST /v1/ai/comment-draft` 연결, 실패 시 초안 없이 작성기 유지, 초안 안내 문구(8010:309/375/436/558) / 같은 DEC.
- [x] (2026-11-16) MVP 1순위 E: 댓글 최신순 고정(정렬·톤 필터 숨김), 5줄 확장, 게시 완료 시 내 댓글 최상단 + '의견을 남겼어요' 토스트, 내 댓글 ⋯ → 즉시 삭제 확인 → 토스트, 삭제 자리 문구, 반응 버튼 숨김(8010:601~905) / 같은 DEC.
- [x] (2026-11-16) MVP 1순위 F: 의견 지도 푸터 상시 표시(Ready·Loading), 버블 크기=비중, 중앙 버블=이슈 제목, 묶음 상세·로딩 상태, M14 공통 교차점 숨김(8010:946/977/1028) / 같은 DEC.
- [x] (2026-11-16) B 빼기 항목 진입점 제거: 새 이슈 pill·알림 벨·출석 배너·필터/정렬 시트·추천 이유·카드 저장(hidden 처리, 코드 보존) / 같은 DEC.
- [ ] 로그인·회원가입·둘러보기·관심 분야 화면과 로그인 필요 팝업의 사후 삭제 패스(마감 후) / 같은 DEC.
- [ ] 기존 버전/릴리스 python 테스트가 현재 빌드 번호에서 기대값을 계산하도록 정비(develop HEAD에서도 25건 실패) / DEC 없음.
- [ ] 실기기/시뮬레이터 수용 확인: 온보딩→닉네임→동의→홈 흐름, 키체인 device-id 유지, 무한 스크롤 자동 로딩, 작성기 키보드 동작 / 같은 DEC.
- [ ] 실기기/시뮬레이터에서 아카이브 이슈 탭·상세·stale 선택 제거 동작(홈 카드 → 상세, Search 카드 → 폴백, 저장/생각 기록 진입)과 이슈 비교 화면의 150페이지 load-more(1페이지 뒤 과거 이슈 도달, 상한 중단)을 수용 확인한다 — API 통합·배포 후. DEC-022.
- [x] 2026-11-03 — 이슈 비교 화면 `/v1/issues` 150페이지 load-more 구현(offset 인자·경로 빌더·경계 상수·단위 테스트), 홈 20건 계약 미변경; clippy/test(120)/trunk/diff-check 통과 / DEC-022.
- [x] 2026-11-03 — 리뷰 결함 수정: `selected_issue` 앱 수준 일원화, `carries_issue_id` prop으로 synthetic 카드 차단, 기사 전용 진입 클리어, thought issue-target 직접 조회, `detail_issue_id` 계약 테스트; activity 브랜치 rebase 통합(원격 없음); clippy/test(118)/trunk/diff-check 통과 on `feat/issue-archive` / DEC-022.
- [x] 2026-10-27 — Phase 2 Home Figma states, account/guest cursors, server-wide issue count, successful-load cursor update, interest-match reasons, API/app tests, and local-only migration complete; merged to develop / DEC-012.
- [x] 2026-10-27 — Phase 3 Search section 4091:13925 implemented: recent/empty/typing/results/no-results frames, Home IssuePost card reuse, 5 debug fixtures, API q tests; clippy warning-free follow-up (SORTS/sort_label/pagination dead code removed) on develop.
- [x] 2026-10-27 — Phase 4 Briefing section 4091:13928 implemented: collapsed/expanded/loading/related-error/unavailable/sources-sheet frames, tabs, perspectives, related cards, sources sheet; 6 debug fixtures; clippy warning-free.
- [x] 2026-10-28 — Phase 5 Comments live screen, API integration, AI budget/fallback, `edited_at`, draft flow, and 38 debug fixtures implemented on `feat/comments-live`; local migration only. Local develop fast-forward is part of this documentation rollout.
- [x] 2026-10-27 — Complete Phase 0 shared UI foundation on `feat/design-system`, run all five app checks, merge to `develop`, and return checkout to `develop`.
- [x] 2026-10-27 — Replace app/API category contract with Figma taxonomy, validate local migration, and merge both repos; no remote D1 migration / DEC-010.
- [x] 2026-10-27 — Implemented 13 Phase 1 frame states and debug fixtures on `feat/onboarding-auth`; feature commit `386beac` and aspect-ratio fix `eecb4d7` fast-forward merged, all five app checks pass on `develop` / DEC-011.

TODO↔Issue 모드: `balanced` (사용자가 지정, 아직 저장소 루트 `AGENTS.md`에는 기록하지 않음). 새 이슈 생성은 승인받고, 여기에는 기존 이슈 번호를 추측해 붙이지 않는다. 2026-10-29 신규 TODO 9건(아래 High Priority)은 `/ticket` 연동이 아직 이뤄지지 않았다 — balanced 모드에서는 신규 TODO가 티켓 절차를 거쳐야 하므로, 승인 후 `/ticket`로 연동하기 전까지 이 항목들은 미연결 상태임을 명시한다.

## High Priority

- [ ] Xcode 계정의 Team `SVRJUE76G4` App Store Connect 접근 오류를 해결한 뒤 기존 0.1.6 archive 업로드를 재시도한다 — `xcodebuild -exportArchive`에서 `Failed to Use Accounts`로 중단; version bump/rebuild 없이 업로드 성공 확인 후 ASC processing·Export Compliance·TestFlight 가용성을 별도 확인.

- [ ] `fix/figma-sheet-shadow`(3caa9ea..f533094) 독립 재검토를 통과시킨 뒤 사용자 승인을 받아 develop에 fast-forward-only 병합한다 — 재검토 범위 전체 hunk 분류와 병합 후 5가지 앱 체크 재실행 / DEC-013.
- [x] 2026-10-29 — 댓글 작성 바를 Figma CommentComposer 4009:539 구조로 재구성 완료(40px pill 성장형 필드+생각/전송 44px 타깃·36px 시각 pill, 다중 줄·제안·답글 흐름 보존, a4676e8) / DEC-014.
- [ ] 활동 화면(IA19 `31:2859`)의 저장 목록을 IssuePost(Saved=Yes) 카드 구조로 교체한다 — 타이틀 크기(`.activity h1` Title/20-Bold)는 2026-10-29 수정 완료; 남은 부분은 기존 article-card 소비처(saved-item) 정리와 저장 해제/빈 상태 흐름 보존이다. Figma 도구 재접근 후 행 노드 세부를 먼저 확인한다 / DEC-013.
- [ ] IA20(내 댓글)·IA21(생각 기록) 프레임과 구현을 노드 단위로 대조한다 — ThoughtItem `30:2846`, ActivityComment 변형 라인 대조 포함.
- [x] 2026-10-30 — 브리핑 출처 시트와 댓글 계열 시트에 Figma Sheet/Header(`10:260`) 핸들+44px 닫기를 공유 `.prism-sheet-*` 클래스로 통일 적용 완료(사용자 결정 "통일 적용") / DEC-015.
- [x] 2026-10-30 — 검색 필터 행(Figma `15:1522`, `category-filter`)을 구현 완료: `category_filter_label` + 기존 `home_context.category`/HomeOverlay 재사용.
- [x] 2026-10-29 — 라이브 댓글 플로우 전 경로 실브라우저 검증 완료(성공/실패/재시도/thought, 12/12, 고유 body로 이번 실행 직접 증명): 검증 중 live Composer `retryable` prop 누락(51e5064)과 댓글 POST 응답 파싱 결함(263e6fd)을 근원 수정.
- [x] 2026-10-29 — 검색 offset load-more 무한 GET 루프 근원 규명·수정 완료: 격리 재현 실측으로 writer=app.rs 전역 Effect(자기 완료의 offset 동일값 write가 재발화, src=app 마커 396/396)를 확정했고, 수정은 offset 채널 제거+요청 키 가드(DEC-016)다. load-more는 explore 로컬 소유로 복원(스냅샷 복원·실패 인라인 경고·fixture API 차단). 실브라우저 16/16(유휴 0 fetch, 20→23, 중복 제출 0회, 양 실패 경로 회복).
- [ ] 형제 API 저장소 문서 불일치를 정리권한자에게 전달한다 — `../prism-api/README.md:57`의 "원격 미적용" 목록이 `:98`(0014 운영 적용, pending 없음)과 모순된다(API 소유 문서).
- [ ] `lightbulb-filled.svg`를 선택 상태의 brand 아이콘으로 재익스포트를 디자이너에게 요청한다 — 현재 fill이 #262626이라 4007:384와 다르다.
- [x] 2026-10-30 — 데드 CSS 5건(`.chips` 3규칙, `.pill-button`, `.briefing-head`, `.briefing-header h1`, `.sources-updates`)을 src 사용처 0건 재감사 후 제거 완료.
- [ ] `.page h1`(28px)와 전역 `h1`(32px)의 Figma 출처를 확인한다 — 출처가 확인되면 스케일 값으로 정렬, 없으면 현행 유지 / DEC-013.
- [ ] `.page label`/`.ai-summary a`의 font-weight 600에 대한 Figma 프레임 근거를 확인한다 — 근거가 생기면 스케일 값으로 정렬, 없으면 유지 / DEC-013.
- [x] 2026-10-29 — 운영 D1 migration 상태 갱신: API 기록 기준 0009–0014가 운영에 적용됐다(0014는 승인·검증 백업·리허설 후 적용, `wrangler d1 migrations list --remote` pending 없음 — `../prism-api/README.md:98`, `../prism-api/.agents/PROGRESS.md:14`). 이전 "none applied remotely" 기록은 폐기된 과거 기록이었다. 이후 원격 작업은 개별 승인을 유지한다.
- [ ] Decide unsafe-link allowed domains, accumulated-report auto-hide criteria, and report-result notifications; current Figma policy is unspecified.
- [x] 2026-10-30 — Settings 08 + 차단 목록 진입 구현 완료: 설정 화면(IA23 설정 메인 + IA26 차단 목록 조회/해제), BottomNav 설정 버튼 실제 이동, 댓글 필터 시트 "차단한 사용자 관리" 행 연결. 잔여는 IA25 추천 설정·IA27 계정 관리·공지사항(정책 확정 필요).
- [x] 2026-10-30 — Settings IA25(추천 설정) 구현 완료: 사용자 결정 "추천 설정 전체"/"기존 기준 전체"/"개인화만 끄기"로 범위 확정 — 개인화 on/off 토글(`GET/PUT /v1/me/recommendation`)과 관심 분야 기준 변경 진입(기존 Interests 화면), Home 복귀 시 피드 재조회 / DEC-021.
- [x] 2026-10-30 — Settings IA27(계정 관리) 구현 완료: 사용자 결정 "로그아웃만" — 계정 삭제·이메일 변경은 범위 밖, 기존 `Logout` 서버 revoke·실패 처리를 공유 `LogoutContext`로 재사용(헤더 진입과 동일 상태) / DEC-021.
- [x] 2026-10-30 — 공지사항 구현 완료: 사용자 결정 "앱 내 정적 목록"+"초기 빈 목록" — API 없이 앱 내 정적 `NOTICES`(초기 `&[]`)와 빈 상태, 로그인 없이 열람 가능 / DEC-021.
- [x] 2026-10-30 — Briefing 저장/해제를 공유 `HomeState.saved`에 전파 완료(`spawn_issue_save` 사용, 자체 `fetch_saved_issues` 제거).
- [x] 2026-10-30 — 보안 갭(이전) 해소: 사용자 결정 "별도 공개 닉네임"/"중립 기본값 + 변경"/"중복 허용"으로 공개 닉네임을 이메일과 분리했다 — 댓글·답글·프로필·차단 목록이 `users.nickname`을 직렬화하고 이메일 local part 파생이 제거됐으며, control/format 문자는 서버에서 거부한다. 잔여: 원격 migration 필요(아래 항목) / prism-api DEC-011, 앱 DEC-019.
- [x] (2026-11-19 정정) API `0015_public_profile.sql`은 원격 D1에 적용돼 있다(probe: `d1_migrations` 0001–0020, `users.nickname` 존재). 기존 "원격 미적용" 항목은 stale이었다. 추천 설정·공개 닉네임·차단 목록의 운영 동작은 이 probe로 확인 / prism-api TODO.
- [ ] 설정 화면 재진입 경합·동시 차단 해제·로그아웃 세대 전환을 실브라우저/기기에서 수용 검증한다 — 현재 순수 상태 기계 단위 테스트·구조 pin으로만 고정(하네스 부재) / DEC-020.
- [ ] Implement Opinion Map group generation/contract in Phase 6; diverse-comment sort currently falls back to latest order when no groups exist.
- [ ] Review Comments README's frame table against simulator screenshots; no simulator/device visual acceptance was run.

- [ ] App Store Connect 0.1.3 processing·Export Compliance·TestFlight availability를 확인한다 — upload 성공과 실제 테스트 배포 가능 상태를 구분해 기록.
- [ ] App Store Connect 0.1.2 processing·Export Compliance와 TestFlight 접근 상태를 확인한다 — 업로드 성공과 처리·배포 가능 여부를 별도로 기록.
- [ ] App Store Connect의 0.1.1 processing 및 Export Compliance 상태를 확인하고 TestFlight 접근 가능 여부를 확인한다 — ASC 처리/준수 상태와 빌드 접근을 기록.
- [ ] iPhone TestFlight에서 0.1.1 설치 후 `https://prism.bdev.io` 피드 성공·네트워크 실패 경로를 smoke-test한다 — 0.1.1 기기 결과 기록(0.1.0 로그인 성공은 사용자 확인, 0.1.1은 미확인).
- [ ] Figma `Prism UI`의 01~07 개별 상태·성공/실패 흐름을 완성한다 — 섹션별 화면·공통 상태·다이얼로그는 연결; 실제 기기에서 화면별 재시도·출처 비교·탐색 맥락과 접근성 확인 / DEC-002.
- [ ] Activity·M01·Briefing을 실제 iOS 기기에서 Figma와 픽셀/접근성 비교한다 — 저장·댓글·비공개 생각 조회/편집/삭제, 3단계 버퍼 성공·실패, 스크롤·안전 영역을 기기에서 확인; 현재는 fixture matrix와 코드/빌드만 검증.
- [ ] 네이버·카카오 API 자격증명을 별도 승인 후 설정한다 — 실제 제공자 메타데이터 적재 및 네트워크 실패 검증 / DEC-003.
- [ ] iOS 시뮬레이터/기기에서 번들 아이콘·Pretendard·안전 영역과 44px 터치 타깃을 검증한다 — 성공·실패 화면 포함 증거 확보 / DEC-001.

## Medium Priority

- [ ] 래스터 로고의 벡터 원본과 배경 없는 심볼 제공 여부를 디자이너에게 확인한다 — 원본을 확보하거나 래스터 사용을 승인받음 / DEC-001.
- [ ] 소셜 브랜드 심볼과 예시 사진의 사용 권한·실제 콘텐츠 출처를 확인한다 — 서비스 데이터 및 배포 권리 확인 / DEC-001.
- [ ] TODO↔Issue `balanced` 정책을 프로젝트 규칙에 기록하고 결정 문서 동기화 워크플로를 확인한다 — 루트 규칙 문서 또는 팀 정책에 명시 / DEC-001.
- [x] 2026-10-26 — Worker 운영 origin `https://prism.bdev.io`, Tauri production/dev CSP, Worker CORS origin을 구성했다. 실제 기기 검증은 별도 / DEC-003.
- [x] 2026-10-27 — Figma category contract를 정치·사회·경제·국제·환경·과학·기술·교육·문화로 교체하고 legacy `IT과학`·`생활`·`스포츠` 변환/제거 local migration을 추가했다. 원격 적용은 별도 승인 전 금지 / DEC-010.
- [x] 2026-10-27 — 새 이슈 개수 계약을 확정했다: account별 last-home-view, 전체 이슈 서버 집계, 피드 로드 성공 후 갱신 / DEC-012.
- [x] 2026-10-27 — 공통 확인 다이얼로그에 닫힘 시 opener 포커스 복귀와 열린 동안 body 스크롤 잠금을 구현했다 — 실기기 키보드/모바일 검증은 미완료.

## Low Priority

- [ ] 사용하지 않는 Tauri/Leptos 템플릿 SVG의 참조를 확인하고 별도 정리한다 — 참조 없음 검증 후 제거 / DEC-001.

## Completed

- [x] 2026-10-29 — Activity/M01/Briefing을 issue-level 저장·생각으로 연결하고, Activity 댓글/생각 편집·삭제, legacy article API 호환, Briefing 캐시 출처 일치 검증을 구현했다. 관련 app/API 테스트 및 로컬 migration 검증 통과; 실제 기기 수용/배포는 미실행.

- [x] 2026-10-27 — 앱 0.1.2 / iOS `CFBundleVersion` 0.1.2로 archive를 생성하고 기존 Xcode 인증으로 App Store Connect에 업로드했다(`Upload succeeded`); 기존 `origin/feat/basic`에 `77af374..1042e1d` push, processing/기기 확인은 별도.
- [x] 2026-10-27 — P5 앱 CI workflow를 추가하고 release profile을 workspace root로 옮겼다. workspace 26 tests, wasm check/Clippy 및 Python 8 tests 통과; 기기 수용 검증은 별도 잔여.
- [x] 2026-10-27 — P4 앱 요약/이슈 비교, 20개 단위 피드 pagination, Keychain session restore/401 처리, API 오류 매핑을 구현하고 workspace/WASM/Python 검증과 보안 재리뷰를 통과했다. iOS/macOS 기기·시뮬레이터 Keychain 및 접근성 수용 검증은 잔여 / DEC-007.

- [x] 2026-10-26 — 승인된 가상 샘플 기사 6개를 production D1에 넣고 `https://prism.bdev.io` API에서 확인했다. 별도 승인 전까지 공개 샘플을 유지한다.
- [x] 2026-10-26 — 0.1.1 Apple Distribution archive를 App Store Connect로 전송했다(Team `SVRJUE76G4`, UUID `299e0b39-5334-4812-8ee6-17eebf17c559`); ASC processing/TestFlight 접근은 별도 확인.
- [x] 2026-10-26 — 전역 hash-execution rate limit을 유지하고 Argon2id를 OWASP 동등 설정 native scrypt로 교체했다. 운영 CPU telemetry와 location별 제한 trade-off를 기록했다 / DEC-005.
- [x] 2026-10-19 — 01~07 화면을 각각 서브에이전트가 작성한 컴포넌트로 연결하고 공통 로딩·오류·빈 상태·다이얼로그, 분야 단독 탐색·검색 길이 계약·관심사 요청 경합을 점검했다 / DEC-002.
- [x] 2026-10-19 — 이메일/비밀번호 가입·로그인(이메일 인증·복구 제외), 네이버 뉴스·카카오 웹 검색 기반 다음 링크 메타데이터, 출처별 링크 비교, 약관·알림·보상 MockUp의 계약을 사용자와 확정했다 / DEC-002.
- [x] 2026-10-19 — 01~07의 기초 화면/API, 로컬 SQLite·Docker 구성을 추가하고 Rust/백엔드 단위·HTTP 테스트를 실행했다(기기·실제 공급자 실행은 별도) / DEC-002.
- [x] 2026-10-19 — 전달용 Figma의 세 페이지와 7개 화면/상태 섹션을 조사하고 로고·캐릭터·아이콘 원본을 내보냈다 / DEC-001.
- [x] 2026-10-19 — 자산·앱 이미지 경로·SVG 안전성·iOS 아이콘 슬롯의 자동 검증 4개를 추가하고 빌드·진단을 통과했다 / DEC-001.
