---
project: prism-ui
created: 2026-10-08
updated: 2026-12-08
---

# TODO

> 다음 번호: 068

TODO↔Issue 모드: `balanced` (사용자가 지정, 아직 저장소 루트 `AGENTS.md`에는 기록하지 않음). 새 이슈 생성은 승인받고, 여기에는 기존 이슈 번호를 추측해 붙이지 않는다. 2026-10-29 신규 TODO 9건(아래 High Priority)은 `/ticket` 연동이 아직 이뤄지지 않았다 — balanced 모드에서는 신규 TODO가 티켓 절차를 거쳐야 하므로, 승인 후 `/ticket`로 연동하기 전까지 이 항목들은 미연결 상태임을 명시한다.

## 진행 대상

- [ ] 067 앱 전체를 부스의 색·크기·굵기·간격에 맞춘다(사용자: "앱 전체를 역할별로") — 부스 대응 화면은 부스 값을, 대응 없는 화면은 역할이 같으면 부스 스타일을 쓴다. 배치 1~5는 대응 화면, 배치 6+는 역할 표를 받은 뒤 대응 없는 화면. 공통 토큰·Figma 기준 테스트·DEC도 함께 갱신 / spec: [067.todo.spec.md](067.todo.spec.md)

## Backlog

- [ ] 001 Playwright E2E로 QA 테스트 케이스(A·B·C·D·E·F·G·K·X·H·N)를 구현한다. 다음 세션 범위. / DEC-261124-kept-excluded-features-c4f1.
- [ ] 002 4-10 초안 생성 실패 시 “빈 입력창 + 오류 토스트”: 현재는 실패해도 댓글 탭으로 이동만 하고 토스트가 없다. 교차 화면 토스트 채널이 필요하다. / 명세서 4-10, QA D-12.
- [ ] 003 6-9 “내 의견으로 지도 앞당기기” 후 입력창 바로 포커스(QA K-05): 현재는 댓글 탭만 열린다. / 명세서 6-9.
- [ ] 004 4-1 댓글 목록·의견 지도 데이터는 탭을 바꿀 때 여전히 다시 불러온다(이슈 데이터만 공유, QA C-02 부분). / 명세서 4-1.
- [ ] 005 문의하기 URL 확정 후 `SUPPORT_URL` 설정 (사용자 답변 대기). / DEC-261124-kept-excluded-features-c4f1 (기존 문의하기 결정).
- [ ] 006 약관 전문 교체 — 확정한 내용을 약관 화면에 반영한다. / 명세서 1-7.
- [ ] 007 명세서 “빼기” 목록 해석 확인: 홈 정렬·분야 필터·추천 이유 등 나열되지 않은 항목을 유지하는 것이 사용자 의도인지 확인. / DEC-261124-kept-excluded-features-c4f1.
- [ ] 008 닉네임 중복 검사는 API 유일성 배포 후 실제로 동작한다. 배포 전에는 409가 오지 않는다. / DEC-261124-nickname-unique-a7d2.
- [ ] 009 댓글 입력 바 키보드 추적(`visualViewport`) 실기기 확인: 키보드가 열리면 입력 바가 키보드 바로 위에 붙고, 닫히면 안전 영역 하단으로 돌아가는지. / DEC-261119-keyboard-chip-9e2a.
- [ ] 010 홈 카드 대표 사진 실기기 확인: 이미지가 있는 카드에만 76px 썸네일이 보이고, 없는 카드에는 빈 자리가 없는지. / DEC-261119-article-image-change-note-6a4e.
- [ ] 011 의견 지도 버블 가로 오프셋: 캔버스 353px, Figma 좌표 393px 기준. 실기기에서 버블 가로 위치를 확인하고 필요하면 캔버스 여백을 조정한다. / DEC-261119-figma-micro-geometry-5a8c.
- [ ] 012 182 로딩 행 위치: 카드 높이를 아직 재측정하지 않았다. 실기기에서 로딩 행 위치를 확인한다. / DEC-261119-figma-micro-geometry-5a8c.
- [ ] 013 ASC/TestFlight 처리 상태 확인(0.2.12–0.2.15): 우리 쪽에서 확인하지 않았다. 사용자 확인은 0.2.11(12)만 있다.
- [ ] 014 문의하기 URL 대기: `SUPPORT_URL`(`src/screens/settings_logic.rs`)은 `None`이고 행은 비활성이다. URL이 오면 이 상수만 바꾼다.
- [ ] 015 파이썬 테스트 기존 실패 24건(develop 기준선) 해소: 이번 범위 밖. 신규 실패는 0을 유지한다.
- [ ] 016 (2026-11-19) TestFlight 0.2.9(10) 처리 상태 read-only 확인 불가: `xcrun altool --list-apps -t ios`가 자격 증명 없이 `Either JWT (--api-issuer and --api-key) or username and app password ... is required. (30)`로 실패. 릴리스 스크립트는 Xcode 로그인 계정으로 업로드하며 저장소에 API 키 경로가 없다. 자격 증명 제공 또는 ASC 웹 확인 필요 / DEC-261119-visual-pass-3-4c7a.
- [ ] 017 (2026-11-19) 8010:182 홈 카드의 `AI 생성 요약` 표시 제거 여부 — 프레임에는 없고 카드 높이·로딩 위치에 영향. 사용자 결정 대기 / DEC-261119-fixture-gaps-5d2e.
- [ ] 018 (2026-11-19) 8010:698 composer 위치(키보드 대비)는 픽셀 수준으로 검증하지 않음 / DEC-261119-fixture-gaps-5d2e.
- [ ] 019 (2026-11-19) 키보드 상승 실기기(WKWebView) 확인 / DEC-261119-keyboard-chip-9e2a.
- [ ] 020 (2026-11-19) 5497·182 실기기 확인: 캔버스 가로 여백(353 vs 393) 차이와 카드 높이에 따른 로더 위치 / DEC-261119-figma-micro-geometry-5a8c.
- [ ] 021 (2026-11-19) 운영 `SUMMARY_MONTHLY_CAP_MICROS` 설정 여부 확인: 미설정이면 요약·변경 내용 모두 무제한 / 사용자 확인 필요.
- [ ] 022 (2026-11-19) 기사 대표 이미지(og:image 수집, https 검증, 이슈 대표 이미지 규칙, CSP img-src 최소 확장, [Risk] 기록): 미구현 / DEC-261119-keyboard-chip-9e2a.
- [ ] 023 (2026-11-19) 5497 버블 기하, 182 로더 위치 재측정: 미구현.
- [ ] 024 (2026-11-19) 4-6 변경 내용 AI 문장(한 이슈당 한 번, 기존 summary 상한 안, 실패 시 줄 없음): 미구현 / 사용자 결정 "둘 다 Figma대로".
- [ ] 025 (2026-11-19) 5497 버블 기하, 온보딩 슬라이드 2 칩 크기: 미구현(micro-size).
- [ ] 026 (2026-11-19) 156 썸네일: API에 이미지 필드 없음. 플레이스홀더를 모든 카드에 두면 실제 없는 사진을 표시하게 되어 보류. 실제 이미지 소스 결정 필요(Gap).
- [ ] 027 (2026-11-19) 문의하기 URL은 나중에 제공 예정. `SUPPORT_URL`(`settings_logic.rs`)만 설정하면 된다 / DEC-261119-support-config-and-composer-order-7b1f.
- [ ] 028 (2026-11-19) 4-6 변경 내용 문장(사용자 "둘 다 Figma대로")과 Round 8 남은 Figma 정합 항목(5497 버블 기하, 698 composer 위치, 156 썸네일 데이터, 온보딩 칩 크기, 946 진입 규칙)은 이번 라운드에서 구현하지 않았다 / DEC-261119-support-config-and-composer-order-7b1f.
- [ ] 029 (2026-11-19) 5-16 강조 fixture 부재: `reply-empty` fixture가 목록을 렌더하지 않아 `#DCEBFF`를 캡처하지 못함. 라이브 경로는 구현됨 / DEC-261119-visual-pass-factual-sources-5f3a.
- [ ] 030 (2026-11-19) 6-4 결과 시트(두 버블 선택 후): fixture에 pair 선택 상태가 없어 결과 패널 시각 대조 미수행 / DEC-261119-visual-pass-factual-sources-5f3a.
- [ ] 031 (2026-11-19) 설정의 `Screen::Login` 리다이렉트 두 곳(`settings_actions.rs` 연결·차단 해제 경로) 사후 삭제 패스 대상 / DEC-261116-mvp-rework-anonymous-identity-4db0.
- [ ] 032 (2026-11-19) 릴리스마다 prism-api `wrangler.jsonc` `LATEST_APP_VERSION`을 앱 버전에 맞춰 올리고 Worker를 재배포해야 8-14 최신 여부가 정확하다 / DEC-261119-mvp-tier2-4-7c2e.
- [ ] 033 로그인·회원가입·둘러보기·관심 분야 화면과 로그인 필요 팝업의 사후 삭제 패스(마감 후) / 같은 DEC.
- [ ] 034 기존 버전/릴리스 python 테스트가 현재 빌드 번호에서 기대값을 계산하도록 정비(develop HEAD에서도 25건 실패) / DEC 없음.
- [ ] 035 실기기/시뮬레이터 수용 확인: 온보딩→닉네임→동의→홈 흐름, 키체인 device-id 유지, 무한 스크롤 자동 로딩, 작성기 키보드 동작 / 같은 DEC.
- [ ] 036 실기기/시뮬레이터에서 아카이브 이슈 탭·상세·stale 선택 제거 동작(홈 카드 → 상세, Search 카드 → 폴백, 저장/생각 기록 진입)과 이슈 비교 화면의 150페이지 load-more(1페이지 뒤 과거 이슈 도달, 상한 중단)을 수용 확인한다 — API 통합·배포 후. DEC-022.
- [ ] 037 Xcode 계정의 Team `SVRJUE76G4` App Store Connect 접근 오류를 해결한 뒤 기존 0.1.6 archive 업로드를 재시도한다 — `xcodebuild -exportArchive`에서 `Failed to Use Accounts`로 중단; version bump/rebuild 없이 업로드 성공 확인 후 ASC processing·Export Compliance·TestFlight 가용성을 별도 확인.
- [ ] 038 `fix/figma-sheet-shadow`(3caa9ea..f533094) 독립 재검토를 통과시킨 뒤 사용자 승인을 받아 develop에 fast-forward-only 병합한다 — 재검토 범위 전체 hunk 분류와 병합 후 5가지 앱 체크 재실행 / DEC-013.
- [ ] 039 활동 화면(IA19 `31:2859`)의 저장 목록을 IssuePost(Saved=Yes) 카드 구조로 교체한다 — 타이틀 크기(`.activity h1` Title/20-Bold)는 2026-10-29 수정 완료; 남은 부분은 기존 article-card 소비처(saved-item) 정리와 저장 해제/빈 상태 흐름 보존이다. Figma 도구 재접근 후 행 노드 세부를 먼저 확인한다 / DEC-013.
- [ ] 040 IA20(내 댓글)·IA21(생각 기록) 프레임과 구현을 노드 단위로 대조한다 — ThoughtItem `30:2846`, ActivityComment 변형 라인 대조 포함.
- [ ] 041 형제 API 저장소 문서 불일치를 정리권한자에게 전달한다 — `../prism-api/README.md:57`의 "원격 미적용" 목록이 `:98`(0014 운영 적용, pending 없음)과 모순된다(API 소유 문서).
- [ ] 042 `lightbulb-filled.svg`를 선택 상태의 brand 아이콘으로 재익스포트를 디자이너에게 요청한다 — 현재 fill이 #262626이라 4007:384와 다르다.
- [ ] 043 `.page h1`(28px)와 전역 `h1`(32px)의 Figma 출처를 확인한다 — 출처가 확인되면 스케일 값으로 정렬, 없으면 현행 유지 / DEC-013.
- [ ] 044 `.page label`/`.ai-summary a`의 font-weight 600에 대한 Figma 프레임 근거를 확인한다 — 근거가 생기면 스케일 값으로 정렬, 없으면 유지 / DEC-013.
- [ ] 045 Decide unsafe-link allowed domains, accumulated-report auto-hide criteria, and report-result notifications; current Figma policy is unspecified.
- [ ] 046 설정 화면 재진입 경합·동시 차단 해제·로그아웃 세대 전환을 실브라우저/기기에서 수용 검증한다 — 현재 순수 상태 기계 단위 테스트·구조 pin으로만 고정(하네스 부재) / DEC-020.
- [ ] 047 Implement Opinion Map group generation/contract in Phase 6; diverse-comment sort currently falls back to latest order when no groups exist.
- [ ] 048 Review Comments README's frame table against simulator screenshots; no simulator/device visual acceptance was run.
- [ ] 049 App Store Connect 0.1.3 processing·Export Compliance·TestFlight availability를 확인한다 — upload 성공과 실제 테스트 배포 가능 상태를 구분해 기록.
- [ ] 050 App Store Connect 0.1.2 processing·Export Compliance와 TestFlight 접근 상태를 확인한다 — 업로드 성공과 처리·배포 가능 여부를 별도로 기록.
- [ ] 051 App Store Connect의 0.1.1 processing 및 Export Compliance 상태를 확인하고 TestFlight 접근 가능 여부를 확인한다 — ASC 처리/준수 상태와 빌드 접근을 기록.
- [ ] 052 iPhone TestFlight에서 0.1.1 설치 후 `https://prism.bdev.io` 피드 성공·네트워크 실패 경로를 smoke-test한다 — 0.1.1 기기 결과 기록(0.1.0 로그인 성공은 사용자 확인, 0.1.1은 미확인).
- [ ] 053 Figma `Prism UI`의 01~07 개별 상태·성공/실패 흐름을 완성한다 — 섹션별 화면·공통 상태·다이얼로그는 연결; 실제 기기에서 화면별 재시도·출처 비교·탐색 맥락과 접근성 확인 / DEC-002.
- [ ] 054 Activity·M01·Briefing을 실제 iOS 기기에서 Figma와 픽셀/접근성 비교한다 — 저장·댓글·비공개 생각 조회/편집/삭제, 3단계 버퍼 성공·실패, 스크롤·안전 영역을 기기에서 확인; 현재는 fixture matrix와 코드/빌드만 검증.
- [ ] 055 네이버·카카오 API 자격증명을 별도 승인 후 설정한다 — 실제 제공자 메타데이터 적재 및 네트워크 실패 검증 / DEC-003.
- [ ] 056 iOS 시뮬레이터/기기에서 번들 아이콘·Pretendard·안전 영역과 44px 터치 타깃을 검증한다 — 성공·실패 화면 포함 증거 확보 / DEC-001.
- [ ] 057 래스터 로고의 벡터 원본과 배경 없는 심볼 제공 여부를 디자이너에게 확인한다 — 원본을 확보하거나 래스터 사용을 승인받음 / DEC-001.
- [ ] 058 소셜 브랜드 심볼과 예시 사진의 사용 권한·실제 콘텐츠 출처를 확인한다 — 서비스 데이터 및 배포 권리 확인 / DEC-001.
- [ ] 059 TODO↔Issue `balanced` 정책을 프로젝트 규칙에 기록하고 결정 문서 동기화 워크플로를 확인한다 — 루트 규칙 문서 또는 팀 정책에 명시 / DEC-001.
- [ ] 060 사용하지 않는 Tauri/Leptos 템플릿 SVG의 참조를 확인하고 별도 정리한다 — 참조 없음 검증 후 제거 / DEC-001.
