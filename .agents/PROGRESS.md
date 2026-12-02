---
project: prism-ui
created: 2026-10-08
updated: 2026-11-28
---

# Progress

## 2026-12-02 — 화면 점검 수정 배포

### Completed

- 393×852에서 화면 107개를 자동 점검하고 주요 화면을 직접 확인했다. 그 결과로 네 가지를 고쳤다(`39cd732`).
  - 설정 화면의 가로 스크롤.
  - 짧은 제목 카드의 가운데 정렬.
  - 관심 분야 2+1 배치.
  - 내 댓글·생각 기록 빈 화면 레이아웃.
- 재점검(57개) 결과 문제 0건, 앱 테스트 183건 통과, Python은 기존과 같은 39건 실패.
- prism-web `05e54978-2510-45a8-836a-35188f15af51`를 배포했다. 운영 CSS에 세 가지 CSS 수정이 들어간 것을 확인했다. 빈 화면 수정은 wasm 번들에 들어 있다.

## 2026-12-02 — 피드백 수정 배포 (DEC-261202-feedback-round)

### Completed

- 태그라인과 온보딩 그림, 분야 3개(사회·과학·기술·교육), 관리자 질문 흐름, AI 질문 품질 규칙, 자기 언어 초안(뼈대 + 왜냐하면 + 선택 다듬기), 의견 지도 공통 동의점을 구현했다.
- 배포 전 다관점 검토 워크플로를 돌렸다(55개 에이전트, 발견 16건 중 12건 다수 확인). 확인된 문제는 모두 고쳤다.
  - 구 관리자의 PUT이 흐름을 지우던 문제, 띄어쓰기 다듬기를 거부하던 문제.
  - 다듬기 실패를 "고칠 곳 없음"으로 표시하던 문제, 500자에서 조용히 잘리던 문제, 늦게 온 다듬기 응답이 덮어쓰던 문제.
  - 제외된 분야의 관심사, 관리자 검증 불일치, 새 이슈 수 집계, e2e 사양.
- prism-api(279b953), prism-app(66ec7d1), prism-admin(1e3cb3d)을 각 `develop`에 fast-forward했다.
  - 테스트: API 270, 앱 183, 관리자 17 모두 통과. Python은 기존과 같은 39건 실패.
  - e2e는 생각 정리·부스 사양 중 19건 통과. D-17·X-04는 깨끗한 develop에서도 실패하는 기존 실패이고, D-15는 재실행 시 통과했다.
- 운영 D1 export를 SQLite 복원으로 확인한 뒤 `0030_team_thought_flow.sql`을 원격에 적용했다.
- 배포: prism-api `34b5125a-59d4-41f7-9b5c-c81801d3cd8f`, prism-web `d7fafa9c-c258-4c26-bede-70308fe05bd6`, prism-admin `fd0e2448-21d3-491c-b0a7-2a5869cdccf8`.
  - 관리자는 11/23 이후 첫 배포다. 사용자 결정에 따라 확장 관리 화면과 QR 화면도 함께 공개했다.
- 운영 smoke: health 200, `/v1/categories`는 세 분야, thought-why/polish 무인증 401, 웹 200(새 제목·번들), 관리자 200·API 무인증 401, 의견 지도 `common_ground` 필드 확인.

### Blockers

- None. 이슈별 질문 흐름 입력과 콘텐츠 3개 등록은 팀 작업이다.

## 2026-12-02 — 내 활동 목록 수정 배포

### Completed

- 저장한 이슈와 내 댓글 탭이 로딩 스켈레톤에서 멈추던 문제를 고쳤다. `33e7c71`의 `ActivityScrollPane`이 목록 클로저 대신 한 번 호출한 결과를 받고 있었다(`f75a296`).
- `/v1/me/comments`의 `reacted`가 SQLite `0/1`로 나가 앱 파싱이 실패하던 문제를 고쳤다. API는 boolean으로 보내고(prism-api `a461a76`), 앱은 `0/1`도 받는다.
- 두 fix 브랜치를 각 `develop`에 fast-forward했다. prism-api Worker `8fa9a23f-2609-42df-8881-a4ab88140af2`와 prism-web Worker `63bbc27a-7571-4774-9017-f0f36e8d9d71`를 배포했다.
- 로컬에서는 세 탭의 목록과 저장 해제, 댓글 수정, 생각 기록 상세를 확인했다. 운영 smoke는 API health 200, `/v1/me/comments` 무인증 401, 웹 200(새 wasm)이다. 운영 계정으로는 확인하지 않았다.

### Blockers

- None.

## 2026-12-02 — 부스 모드 배포 (DEC-261202-booth-mode)

### Completed

- prism-app `feat/booth-mode`(02367ed)와 prism-api `feat/booth-mode`(8bd96fb)를 각 `develop`에 fast-forward 통합하고 원격에 반영했다.
- 운영 D1 export를 받아 SQLite 복원으로 확인했다(integrity ok, 마지막 0028). 그 뒤 `0029_booth_mode.sql`을 원격에 적용했고 `booth_surveys`·`booth_events` 테이블을 확인했다.
- prism-api Worker `22fefa8c-6da4-4d62-b234-b7d48553eb94`와 prism-web Worker `6e4b489e-b5ed-4658-b0ce-d3f61accf1f4`를 배포했다.
- 공개 smoke: API health 200, `/v1/app/version` 0.3.11, `/v1/booth/1/me` 무인증 401, 웹 200(`booth.css` 포함). `?issue=1&booth=1`은 닉네임 화면까지 렌더링됐다. 운영 계정은 만들지 않았다.

### Blockers

- None. 부스에서 쓸 실제 이슈 id와 의견 지도용 댓글 15개 준비는 운영 측 작업이다.

### Notes

- iOS 릴리스와 `LATEST_APP_VERSION` 변경은 이번 범위가 아니다(웹·API만 배포).

## 2026-11-28 — 0.3.11 패치 릴리스

### Completed

- `fix/remove-applies-to-briefing`을 `develop`에 fast-forward 통합하고 원격에 반영했다.
- iOS 버전 0.3.11 (build 29)을 TestFlight에 업로드했고 업로드 성공을 확인했다.
- prism-web Worker `6c8cea0d-090d-4e01-92ea-0533143e0aa6`와 prism-api Worker `427be64f-0628-42a7-9742-87204f67e418` 배포 성공.
- 공개 smoke: API health 200, 앱 버전 0.3.11, 웹 200, 이슈 8708 상세 브리핑에 `applies_to` 키 없음.

### Blockers

- None. App Store Connect 처리·TestFlight 배포 가능 상태 확인은 범위 밖이다.

### Notes

- 문서화된 Python 테스트 및 브리핑 Playwright의 무관한 기존 실패는 baseline에서도 동일하다. 수정하지 않았다.

### Next

- None

## 2026-11-28 — 브리핑의 '나도 해당될까?' 제거 (DEC-261128-remove-applies-to-ce2f)

### Completed

- prism-api의 생성·검증·조회 응답에서 `applies_to`를 제거하고, 기존 캐시의 해당 키는 무시하도록 변경했다.
- 앱 데이터 모델·영향 카드 UI·CSS와 C-13 테스트를 제거하고, 기존 캐시 폴백 검증을 유지했다.
- 영향 칩과 세 가지 설명 상자, 다른 브리핑 필드는 유지했다.

### Blockers

- 앱의 문서화된 Python 검증에서 현재 작업과 무관한 기존 테스트 실패가 39건 발생했다. Playwright `c-briefing`도 기존 브리핑 미생성 테스트 1건이 `Response has been disposed`로 실패한다.

### Notes

- 저장된 D1 캐시는 변경하지 않았다. Rust 단위 테스트, WASM check, Clippy와 C-briefing의 나머지 20개 테스트는 통과했다.

### Next

- 해당 변경은 0.3.11 패치 릴리스에 포함되어 완료했다.

## 2026-11-26 — 브리핑 '누구에게' 문구·이해관계자 칩 (DEC-261126-briefing-stakeholder-copy-7e2a, 로컬 브랜치 feat/briefing-stakeholder-copy)

### Completed
- 영향 카드 제목·안내·칩 그룹 접근 이름 변경, 세 칸은 이해관계자 입장 문장 계약으로 정리.
- 디버그 샘플과 prism-api e2e 시드 브리핑을 새 모양(두 문단, 이해관계자 칩)으로 갱신. E2E C-11·C-12·C-14 조정.
- 검증: `cargo test -p prism-ui` 169, wasm check, wasm clippy `-D warnings`, `trunk build` 통과.

### Notes
- 서버 20개 한정 갱신은 비용 없는 편집 패치로 준비(prism-api `scripts/briefing-patches/`), 적용·배포는 미승인. 기존 캐시는 갱신 전까지 예전 문구로 보인다.

## 2026-11-24 — 하단 메뉴 '내 활동' 탭 (DEC-261124-activity-nav-5b3c, 로컬 브랜치 feat/activity-nav)

### Completed
- 하단 메뉴 피드 · 내 활동 · 설정. 내 활동은 저장한 이슈(기본 탭)를 열고 활동 화면 전체에서 선택 표시.
- E2E U-01~U-04 추가, B-11 조정. 스크린샷 1장.

### Notes
- 로컬 전용. 0.3.6 릴리스와 push는 미승인.

## 2026-11-24 — 저장된 v2 생각 기록 편집기 (DEC-261124-thought-v2-edit-7d1b, 로컬 브랜치 feat/thought-v2)

### Completed
- v2 기록 읽기·수정 화면, 완전한 v2 PATCH payload, v1 편집기 유지. 디버그 활동 프레임 토큰 자리표시자.
- 테스트: cargo test 165, wasm·host clippy -D warnings 0, E2E T-01~T-05 추가.

### Notes
- 활동 화면 진입점이 릴리스 빌드에 없음(Gaps). 편집기는 디버그 프레임으로만 검증.

## 2026-11-24 — 내 생각 정리 v2 (DEC-261124-thought-v2-3f8a, 로컬 브랜치 feat/thought-v2)

### Completed
- 시트: 1단계 쟁점 칩(thought_start), 2·3단계 실시간 질문(thought-next)과 키워드·글·단서, 완료 초안(thought-draft, 실패 시 이어 붙인 초안), 댓글 초안 handoff, 비공개 저장(thought_v2).
- 예전 캐시(thought_start 없음) 폴백, 로딩 상태, 이전 답변 유지, 시트 내부 스크롤과 고정 액션 바.
- E2E: D-03~D-17 조정·추가, X-01/X-02/K-01 조정. 스크린샷 4장(01, 04, 05, 06).

### Notes
- 로컬 전용. push·릴리스·배포 미승인. prism-api 변경 없음.
- 활동 탭 편집기는 v2 기록을 저장하면 `thought_v2`를 지운다(Gaps 참고).

## 2026-11-24 — 브리핑 탭 시안 재구성 (DEC-261124-briefing-redesign-4a1c, 로컬 브랜치 feat/briefing-redesign)

### Completed
- 브리핑 화면: 질문 카드, 30초 상황 정리(facts, 없으면 body 앞 두 문단), 영향 칩 + 세 칸 + 나도 해당될까?, 관련 기사·영상 행 재구성, CTA 캡션. 사진·뉴스 본문·핵심 요약·확인 안 된 내용·관점 비교 렌더 제거.
- `BriefingData`에 `question`, `facts`, `impacts`, `applies_to` 추가(누락·null 허용). `BriefingImpact` 신설.
- E2E: C-03/C-04/C-08 조정, C-10~C-15 추가, H-01/H-02 선택자 조정. 스크린샷 두 장 확보.

### Notes
- 로컬 전용. push·릴리스 미승인. prism-api 변경 없음(`feat/briefing-screen-schema` 체크아웃 그대로).
- 간헐적 blank-page 온보딩 플레이크(E-17, K-07 등) 관찰. 깨끗한 서버에서 전체 실행 1회는 115 pass / 1 flaky.

## 2026-11-24 — 키보드 위 이어 쓸 표현 바 제거 (DEC-261124-remove-phrase-bar-6a2e, 로컬 브랜치 feat/remove-phrase-bar)

### Completed
- 입력창 위 '이어 쓸 표현' 칩 바, ⌃ 시트(`phrase_sheet`), `phrases`/`m07` 파서·상태·픽스처·타입·CSS 제거. AI 생각 질문 바는 유지.
- `cargo check` (wasm), `cargo test` 153 passed, `cargo clippy` (wasm) 0 warnings.

### Notes
- 로컬 전용. push·릴리스 미승인.

## 2026-11-24 — 팀 기능명세서·QA 정렬 (DEC-261124-*, 로컬 브랜치 feat/spec-alignment)

### Completed
- 닉네임 중복: `409 nickname_taken` → “이미 사용 중인 닉네임이에요”. 1-3은 거절된 이름을 막고, 8-6은 시트를 닫지 않고 입력칸 아래에 표시한다 (`src/api.rs`, `src/core.rs`, `src/screens/nickname.rs`, `src/screens/settings.rs`, `src/screens/settings_nickname.rs`).
- 설정 공지사항 줄 추가(다섯 줄, DEC-261124-settings-notices-row-b3e9).
- 2-11: 실패한 추가 로딩 뒤에는 센티널이 자동으로 다음 페이지를 요청하지 않는다 (`src/pagination.rs` `may_auto_load`, `src/screens/home_feed.rs`).
- 9-4: 토스트 2.5초 후 자동 소멸 (`src/components/toast.rs`), 설정·활동 토스트에도 적용.
- 5-14: 댓글 게시 실패 배너를 입력 바 위로, 다시 시도 유지 (`src/components/comments_interactions.rs`).
- 4-10: 초안 안내 배너에 닫기.
- 4-9: 1/3 건너뛰기 → 기록 없이 댓글 탭 (`src/screens/thought_buffer.rs` `skip_to_comments`).
- 4-8·9-3: 답변이 있을 때 X·딤 탭 → 작성 중 나가기 확인 (`src/screens/thought_buffer.rs` `request_close`).
- 6-3: 묶음 상세에 묶음 이름 표시, × 닫기와 분류 수정 요청 유지 (`src/screens/opinion_map_detail.rs`).
- 4-1: 브리핑·댓글·의견 지도가 한 이슈 피드를 공유, 홈 방문 때 초기화 (`src/screens/issue_share.rs`, `src/app.rs`).

### Open
- 4-10 초안 실패 토스트, 6-9 입력 포커스, 댓글·지도 데이터 탭 재조회, 문의하기 URL, 콘텐츠 문구 (TODO 참조).
- 검증: wasm `cargo check`/`cargo test`/`clippy` 통과. Python 24건은 기존과 동일(새 실패 없음). 새 파일 `tests/test_spec_alignment.py` 9건 통과.
- 명세서 행별 매트릭스는 이 세션 보고에 있다. Playwright E2E는 다음 세션.

## 2026-11-23 — 설정 공지사항 API 전환 (DEC-261123-api-notices-5e1b, 로컬 브랜치 feat/api-notices)

### Completed
- 설정 → 공지사항이 `GET /v1/notices`를 가져온다. 로딩·빈 목록·오류(재시도)·펼쳐 보기 상태를 구현했다 (`src/screens/settings.rs`).
- `src/api.rs`: `request_detailed`(상태 보존)와 `fetch_notices`/`notices_or_empty`(404 → 빈 목록). `user_suspended` 403은 “운영 정책에 따라 작성이 제한된 계정이에요.”로 매핑한다.
- `src/types.rs`: `Notice`(알 수 없는 필드 무시, `pinned` 0/1). 단위 테스트 추가.

### Open
- 실제 목록은 prism-api 배포(migration 0024 적용 후)가 끝나야 보인다. 배포 전에는 빈 목록 또는 404 처리로 동작한다.
- 기기·시뮬레이터 확인 없음. 버전 bump·TestFlight·push 없음.

## 2026-11-23 — SSO 버튼 제거 (DEC-261123-hide-sso-buttons-3c7e)

### Completed
- 로그인 화면에서 Kakao·Google·Apple 버튼, “또는” 구분선, “준비 중” 안내를 제거했다 (`src/screens/auth.rs`, `src/screens/account_data.rs`, `auth.css`, `styles.css`).
- 이메일·비밀번호 로그인과 회원가입 전환은 변경하지 않았다.

### Open
- ClickUp 항목 z8q7hbwtvb는 구현 완료 후 상태 변경이 필요하다(사용자 요청). 이 기록은 로컬 커밋 기준이며 push 전이다.

## 2026-11-19 — 실시간 검증 결과 반영 (Round 12, docs only)

- 변경 내용(B)과 기사 대표 이미지(A)가 14:00 UTC 실행 이후 실시간으로 동작한다. 앱 쪽 표시는 실기기 확인이 남아 있다.
- 0.2.15(16) 배포 상태 유지: develop `d643165`, live `{"latest":"0.2.15"}`, API Worker `351428b8-56c3-404f-a28b-595e654e26af`.
- 열린 항목: 키보드 실기기, 썸네일 실기기, 버블 가로 오프셋, 182 로더 카드 높이, ASC 처리 상태 0.2.12–0.2.15, 문의하기 URL, 기존 파이썬 실패 24건.
## 2026-11-19 — 0.2.14(15) 배포 기록과 운영 예산 결정

### Completed
- 0.2.14(15) TestFlight 업로드 성공(`target/release-ios/20261119T134316888071Z-patch`). ASC 처리 상태는 확인하지 않았다.
- API 배포: `dc1cd7ba-f993-4377-9b5e-95a89f454cad`(이미지·변경 내용), `7acff453-7081-45d4-b02a-0cbb91464c5e`(LATEST 0.2.14). 원격 migration 0021·0022 적용, 백업은 prism-api PROGRESS 참조.
- 운영 월 예산 상한은 미설정 유지(사용자 "ㄱㅊ 그대로놔둬"). 2026-11 누적 $118.59. API DEC-261119-no-monthly-cap-7d3b [Risk].

## 2026-11-19 — 4-6 변경 내용과 기사 대표 이미지 (Round 10 A·B 완료, 0.2.14 준비)

### Completed
- A) 기사 대표 이미지: API `safeImageUrl`(관측 호스트 img1·t1.daumcdn.net), migration 0021, `earliestImage` 규칙; 앱 홈 카드 76px 썸네일; CSP `img-src` 최소 확장(`src-tauri/tauri.conf.json`).
- B) 4-6 변경 내용: migration 0022 `issue_change_notes`(사용자 요청 `issues` 열 대신 별도 테이블, 사유는 API DEC §Change note), `generatePendingChangeNotes`(정기 패스, `summary_budget` 원장 공유), `issue_change_note` AI 종류와 엄격 스키마, API `change_note`, 앱 4-6 시트 `변경 내용` 행.
- 검증: prism-api typecheck clean, vitest 182 pass; prism-app cargo test 135, clippy 0, Python 24(기준선 동일).
- DEC: 두 저장소 `DEC-261119-article-image-change-note-6a4e`가 DEC-261119-visual-pass-factual-sources-5f3a를 대체한다(사용자 "둘 다 Figma대로").
- 문의하기: `SUPPORT_URL` 단일 설정 지점, URL 대기(비활성).

### Open
- D) 5497 버블 기하, 182 로더 위치: 이번 라운드 예산 부족으로 미측정(Gap).
- 저장된 이슈 응답의 `image_url`·`change_note`는 `null`(빼기 목록, 제외 확정).
- `SUMMARY_MONTHLY_CAP_MICROS`가 운영에서 설정되지 않으면 기존 요약과 같이 상한 없음(무제한). 변경 내용도 같은 원장을 따른다.

## 2026-11-19 — 기사 대표 이미지 (Round 10 A, 0.2.14 보류)

### Completed
- 0.2.13(14) 업로드 완료, 배포 Worker `95015e04-949b-41ed-adcb-d72e120076af`, `LATEST_APP_VERSION` 0.2.13.
- A) 기사 대표 이미지: API(`daum-html.ts`, `validation.ts` `safeImageUrl`, `daum-crawler.ts`, `issues.ts` `earliestImage`, migration `0021_article_image.sql`), 앱(`home_issue.rs`, `home.css`, `types.rs` `image_url`), CSP `img-src`(`src-tauri/tauri.conf.json`). 관측 호스트 근거: 실제 Daum 기사 og:image, DEC-261119-article-image-change-note-6a4e.
- 검증: prism-api typecheck clean, vitest 178 pass(신규 3건 `article-image.test.ts`). prism-app `cargo test` 135, clippy 0, Python 24(기준선 동일), CSP 회귀 테스트 `ArticleImageCspTest` 통과.

### Not completed — release held
- B) 4-6 변경 내용 AI 문장: 미구현. 남은 단계: `issues` 컬럼(`change_note`, `change_note_model`, 대상 업데이트 표식) 마이그레이션, `summaries.ts`에 `generateIssueChangeNote`(예산 예약·정산은 `reserveSummaryBudget`/`settleSummaryBudget` 패턴), `openrouter.ts`의 새 `AIRequestKind`와 프롬프트·스키마, API 필드, 4-6 시트 `변경 내용` 행, 테스트, DEC 최종 작성.
- D) 5497 버블 기하, 182 로더 위치: B 이후.
- 0.2.14 릴리스는 A와 B가 모두 끝난 뒤에만 한다. 현재 `develop`은 0.2.13과 일치한다.

## 2026-11-19 — 키보드 상승과 선택 칩 라벨 (Round 9, 0.2.13 준비)

### Completed
- 0.2.12(13) 배포됨. Worker `672dba31-1994-4208-a586-16435e45ad8a`, 스모크 `{"latest":"0.2.12"}`.
- 댓글 입력 바: `visualViewport`로 키보드 위에 붙도록 구현(`src/screens/comments_keyboard.rs`, `comments.css`). 회귀 테스트 `test_keyboard_inset_is_tracked_and_cleaned_up_on_the_comments_screen`.
- 선택 칩: 라벨 14px medium, 미선택 1px 테두리(`styles.css`).
- 검증: `cargo test` 135 pass, clippy 0 warnings, Python 24 실패(기준선 동일), prism-api vitest 175 pass.

### Not completed (Round 9 scope)
- 4-6 변경 내용 AI 문장(사용자 "둘 다 Figma대로"): 미구현. 마이그레이션·OpenRouter 생성·예산 연결이 필요해 이번 라운드에서 시작하지 않았다.
- 기사 대표 이미지(og:image): 미구현. CSP `img-src` 확장과 `[Risk]` 기록이 함께 필요하다.
- 5497 버블 기하, 182 로더 위치 재측정: 미구현.
- 키보드 상승 실기기 확인: 미확인.

## 2026-11-19 — 댓글 입력 바 하단 고정과 6-4 정합 (Round 8 계속, 0.2.12 준비)

### Completed
- 사용자 Q1 답변 원문: "아 캡쳐없이 진행해도되는데, 댓글 입력 창 (키보드 입력 창) 이 Sticky로 하단에 고정하도록 해야함". 시뮬레이터 스크린샷 수용은 이번 라운드에서 면제되었다. 탭 주입 도구는 설치하지 않았다.
- 댓글 입력 바: 래퍼 sticky + bottom safe-area로 고정(`comments.css`). 회귀 테스트 `CommentComposerOrderTest`를 sticky 검사로 확장했다(이전 CSS에서 실패 확인).
- 6-4: 쌍 상태 제목·안내 문장 복원, 토글 진입 규칙 적용(`opinion_map.rs`, `opinion-map.css`).
- 문의하기: `SUPPORT_URL` 단일 설정 지점, URL 없음 → 비활성 유지.
- 홈 카드 `AI 생성 요약` 라벨 제거.

### Not completed (this round)
- 4-6 변경 내용 AI 문장: 미구현(사용자가 "둘 다 Figma대로"로 요청했으나 구현 전).
- 온보딩 칩 크기, 5497 버블 기하: 미구현.
- 156 썸네일: API 이미지 필드 없음(보류 사유 TODO 참조).
- 키보드 상승 실기기 검증: 미검증.

## 2026-11-19 — 댓글 composer 회귀 수정 (Round 8, 0.2.12 대기)

### Completed
- 0.2.11(12) 배포 완료: 사용자 확인 원문 "0.2.11(12) 배포되었음". TestFlight 상태는 이 기록으로 해결된 것으로 보고 재확인하지 않는다.
- 회귀(TestFlight 0.2.11, `/Users/hacker/Desktop/x.jpg`): 댓글 탭에서 composer가 헤더 위 상단에 렌더링됐다. 원인은 `comments.css`의 `.comments-section > .comment-composer { order: 5 }` 규칙이 직접 자식에만 맞는 점이다. `comments_view.rs`가 composer를 `.comments-main-composer`(reply 모드에서 숨김)로, reply composer를 `.reply-composer-wrapper`로 감싸면서 두 래퍼가 order 0이 되어 맨 위에 그려졌다. Round 7 commit 07c3c50의 질문 바 이동은 입력 행 위치만 바꿨고 이 규칙 누락과 무관하다.
- 수정: `comments.css`에서 두 래퍼에도 `order: 5`를 준다. 회귀 테스트 `CommentComposerOrderTest`(`tests/test_ui_regressions.py`)를 추가했다. 수정 전 CSS에 대해 실패함을 확인했다.
- 문의하기: 단일 설정 지점 `SUPPORT_URL`(`src/screens/settings_logic.rs`). 사용자 결정 "나중에"에 따라 URL이 없으므로 행은 비활성으로 유지된다.
- 4-6 샘플 "AI 생성 요약" 표시 제거(`src/screens/home_issue.rs`).

### Blocked
- 0.2.12 업로드는 보류. 시뮬레이터 수용 확인이 필요하다. iPhone 17e 시뮬레이터는 부팅됐지만(`xcrun simctl boot` → Booted), 댓글 탭은 실제 이슈에서 탭으로 진입해야 하고 탭 주입 도구(cliclick, idb, Quartz)가 없다. 디버그 fixture는 regress된 `comments_view.rs` 경로를 우회한다.

### Next
- 탭 주입 방법을 정하면 시뮬레이터에서 empty·list·typing·reply 스크린샷을 찍고, 확인 후 0.2.12를 올린다.

## 2026-11-19 — 0.2.11(12) TestFlight 업로드 (develop, fixture 보정과 질문 바 위치)

### Completed
- PR #10 `fix/fixture-gaps-round7`(`07c3c50`, `267e3c0`): 5-10 질문 바를 입력 아래로(메모 8010:5621), 출처 행 외부 링크 아이콘·이슈 제목(8010:5292), fixture 보정(698·874·5584·5292).
- `python3 scripts/release_ios.py patch --dry-run` 통과 → `patch` 종료 코드 0: `0.2.11 (12): 업로드 성공`. 실행 기록 `target/release-ios/20261119T125550156507Z-patch`.
- 업로드 성공 ≠ ASC 처리 완료 ≠ TestFlight 가능. 처리 상태는 자격 증명 대기 중(read-only 확인 불가).
- API `LATEST_APP_VERSION`을 0.2.11로 올리고 재배포(prism-api PR).

## 2026-11-19 — 0.2.10(11) TestFlight 업로드와 설정 리다이렉트 제거 (develop)

### Completed
- 설정 연결·차단 해제·개인화의 `Screen::Login` 리다이렉트 제거, `save_nickname`을 `settings_nickname.rs`로 분리(PR #8 `fix/settings-login-redirects`, `fb1599a`). DEC-261119-visual-pass-3-4c7a.
- `python3 scripts/release_ios.py patch --dry-run` 통과 → `patch` 종료 코드 0: `0.2.10 (11): 업로드 성공`. 실행 기록 `target/release-ios/20261119T123817301305Z-patch`(PR #9 `chore/version-0.2.10`, `5b18b15`).
- API `LATEST_APP_VERSION` 0.2.10 재배포: Current Version ID `40b41245-2f91-4c6d-87c2-c5856e9ba262`. 스모크: `/v1/app/version` 200 `{"latest":"0.2.10"}`, `/health` 200, `/v1/issues` 200(150건, `updates` 포함).
- 원격 D1: `No migrations to apply!`(배포 전 확인).
- TestFlight 처리 상태: 자격 증명이 없어 read-only 확인 불가(`altool` 인증 오류). 다음 라운드에서 사용자 답변 대기.

### Next
- 0.2.11 릴리스 대상: fixture 보정과 AI 생각 질문 바 위치(입력 바 아래), 출처 시트 외부 링크 아이콘·이슈 제목.

## 2026-11-19 — 0.2.9(10) TestFlight 업로드 (develop, 시각 대조 2차 포함)

### Completed
- 시각 대조 2차(PR #6, `a64a47f`): 5-16 강조·목록, 6-4 하단 시트, 5-7 unavailable EmptyState, 하단 메뉴 `피드`. DEC-261119-visual-pass-2-9e41.
- `python3 scripts/release_ios.py patch --dry-run` 통과 → `patch` 종료 코드 0: `0.2.9 (10): 업로드 성공`. 실행 기록 `target/release-ios/20261119T120130064465Z-patch`.
- 업로드 성공 ≠ ASC 처리 완료 ≠ TestFlight 가능. 처리 상태는 App Store Connect에서 별도 확인 필요.
- API `LATEST_APP_VERSION`을 `0.2.9`로 올리고 재배포(prism-api PR).

### Next
- ASC 처리·TestFlight 확인. 시뮬레이터 확인(54px 오프셋 computed-style 점검).

## 2026-11-19 — 0.2.8(9) TestFlight 업로드 (develop, 시각 검증 보완 포함)

### Completed
- 시각 검증 보완(PR #4, `483b970`): 4-6 출처 시각, 5-7/5-16 스레드·강조, 홈 출처 버튼. DEC-261119-visual-pass-factual-sources-5f3a.
- `python3 scripts/release_ios.py patch --dry-run` 통과 → `patch` 종료 코드 0: `0.2.8 (9): 업로드 성공`. 실행 기록 `target/release-ios/20261119T114512234159Z-patch`.
- 업로드 성공 ≠ ASC 처리 완료 ≠ TestFlight 가능. 처리 상태는 App Store Connect에서 별도 확인 필요.
- API `LATEST_APP_VERSION`을 `0.2.8`로 올리고 재배포(prism-api PR).

### Next
- ASC 처리 완료와 TestFlight 상태 확인. 시뮬레이터 시각 확인(웹 프리뷰 오프셋 잔여 항목).

## 2026-11-19 — 0.2.7(8) TestFlight 업로드 (develop)

### Completed
- `python3 scripts/release_ios.py patch --dry-run` 통과(서명 `Apple Distribution (SVRJUE76G4)` 1개, 커밋 안 된 변경 0개, 0.2.6→0.2.7, build 7→8).
- `python3 scripts/release_ios.py patch` 종료 코드 0: archive → 로컬 export·IPA 검증 → ASC 업로드 1회. 결과 `0.2.7 (8): 업로드 성공`. 실행 기록 `target/release-ios/20261119T112701516025Z-patch`.
- 업로드 성공 ≠ ASC 처리 완료 ≠ TestFlight 가능. 처리·TestFlight 상태는 App Store Connect에서 확인해야 한다(이 기록에서는 미확인).
- 버전 bump(`Cargo.toml`, `src-tauri/Cargo.toml`, `Info.plist`, `project.yml`, `tauri.conf.json`)를 `chore<version>` 커밋으로 남겼다. API `LATEST_APP_VERSION`은 `0.2.7`로 올렸다(prism-api 별도 PR).

### Next
- ASC 처리 완료와 TestFlight 상태 확인.

## 2026-11-19 — MVP 2~4순위 + 8-14 버전 최신 여부 (feat/mvp-tier2-4)

### Completed
- 2순위: 답글 인라인·더 보기·답글 입력 모드(5-6/5-16), 6-4 공통 교차점 토글 재노출, 4-6 출처 시트 진입(홈 출처 수, 브리핑 헤더).
- 3순위: 4-11 비공개 기록 저장(토스트, 현재 탭 유지), 5-10 질문 바 확인, 6-5 ⓘ 시트·6-9 앞당기기 확인, 8-6 닉네임 시트.
- 4순위: 5-4 톤 필터 토글 재노출(정렬 숨김 유지, 차단 관리 링크 제거), '허용 범위 내 보기'→순화 문장.
- G 8-14: `GET /v1/app/version` + 설정 버전 라벨(실패 시 현재 버전만).
- 검증: `cargo test` 134/0, `cargo check --target wasm32-unknown-unknown` clean, `cargo clippy` no warnings; prism-api typecheck clean, vitest 172/0.

### Blockers
- 1순위 A–G 프레임별 재대조는 이번 라운드에 수행하지 못했다(TODO 참조).
- 6-4 결과 시트·답글 전체 보기 별도 화면은 Figma 프레임과 대조하지 않았다.

### Notes
- DEC-261119-mvp-tier2-4-7c2e. 문의하기는 URL 확정 전까지 비활성.
- 정정: API `0015_public_profile.sql`과 `0020_anonymous_identity.sql`은 원격 D1에 적용돼 있다(2026-11-19 probe). 이 PROGRESS의 2026-10/11 항목에 남은 "로컬·테스트 D1에만"/"원격 미적용" 문구는 당시 기록이며 현재 상태가 아니다.

### Next
- 1순위 프레임 재대조, 별도 답글 전체 보기 화면 여부 결정.

## 2026-11-16 — 0.2.6(7) TestFlight 업로드 (develop)

### Completed
- `develop`을 `feat/mvp-rework`로 `--ff-only` 병합 후 push: origin `develop` `33e7c71` → `124554a`.
- 버전 bump commit `df90e46` (`chore<version>: patch 0.2.6 (7)`), 0.2.5(6) → 0.2.6(7).
- `python3 scripts/release_ios.py patch`: archive → 로컬 export·IPA 검증 → ASC 업로드 1회. 결과 `0.2.6 (7): 업로드 성공`. 실행 기록 `target/release-ios/20261116T152937338620Z-patch`.

### Blockers
- none at upload. ASC 처리 완료·Export Compliance·TestFlight 가용성은 아직 확인하지 않았다(업로드 성공 ≠ 처리 완료).

### Notes
- 업로드 전 `--dry-run` 계획과 실행 결과가 일치했다(0.2.5 → 0.2.6, build 6 → 7).

### Next
- App Store Connect에서 0.2.6(7) 처리 상태와 TestFlight 가용성을 확인한다.

## 2026-11-16 — D2 hidden 진입점이 실제로 숨겨지도록 `[hidden]` 전역 규칙 추가 (feat/mvp-rework)

### Completed

- 결함: `hidden=true`만으로는 숨겨지지 않았다. `styles.css`의 전역 `button { display: inline-flex; … }`와 클래스별 `display` 규칙(`.home-bell`, `.detail-topbar-button`, `.comments-controls-row`, `.more-replies`, `.reaction-chip`, `.home-issue-action`, `.home-reason-trigger`, `.home-new-issues-pill`, `.map-common-toggle-row` 등)이 UA `[hidden] { display: none }`을 덮어써 숨김 진입점이 계속 보였다.
- 수정: `styles.css:76`에 `[hidden] { display: none !important; }`를 base 규칙으로 추가하고 이유를 주석으로 남겼다. `index.html:7`에서 `styles.css`가 가장 먼저 로드된다.
- 감사: `src/`의 `hidden=` 사용은 전부 정적 `hidden=true`이며, `hidden=move`·`hidden=false`·`hidden="false"`는 0건 — 표시되어야 하는 요소가 `hidden`에 의존하지 않는다. (`aria-hidden`은 별개.)
- 회귀 pin: `tests/test_ui_regressions.py`에 `MvpHiddenEntryPointTest` 4건 추가 — 전역 규칙 존재, `styles.css` 선로드, 8개 숨김 진입점의 `hidden=true` 유지, 동적/false `hidden` 부재.
- 검증: `cargo test` 127 passed, wasm check clean, wasm clippy `-D warnings` clean, `trunk build` success(dist `styles-*.css`에 `[hidden] { display: none !important; }` 1건 확인), python 213 tests / 실패 25건(베이스라인 동일, 신규 0).

### Blockers

- None.

### Notes

- `!important`가 필요한 이유는 전역 `button` 규칙과 클래스 규칙이 UA 기본값보다 우선하기 때문이며, 로드 순서만으로는 해결되지 않는다.

### Next

- 실기기 수용 확인 시 숨김 진입점이 실제로 보이지 않는지 확인.

## 2026-11-16 — MVP 1순위 Figma 정합 수정 7건 (feat/mvp-rework)

### Completed

- 이슈 저장(책갈피) 진입점을 전 탭에서 숨김: `IssueTabs`의 `SaveButton` 루트에 `hidden`(`src/screens/issue_tabs.rs:177`) → 댓글·의견 지도·데모 fixture가 모두 이 경로를 쓰므로 한 곳에서 해결(8010:21 빼기, 8010:305 "저장 토글은 뺌").
- 닉네임 화면 문구를 8010:101과 일치: 제목 "Prism에서 쓸 / 닉네임을 정해 주세요", 설명 2줄, 헬퍼 "2~10자 · N/10" 실시간 카운터, CTA "시작하기"(`src/screens/nickname.rs:80-101`).
- 홈 인사말을 "{닉네임} 님 반가워요!"로 정정(`src/screens/home.rs:366`, 8010:156).
- 동의 항목 라벨을 8010:133과 일치: "[필수] 베타 댓글 수집·활용 동의"(`src/screens/account_data.rs:15`).
- 설정 프로필 행을 8010:1063대로 비대화형으로 변경: 닉네임 + "닉네임으로 참여 중", chevron·이동 없음(`src/screens/settings.rs:204-213`). 닉네임 수정 뷰 코드는 보존(P3).
- 생각 버퍼 "비공개로 기록하기" 버튼 숨김(P3, 8010:597 메모) — 저장 배선 보존(`src/screens/thought_buffer.rs:267`).
- 답글 UI 숨김(P2): 댓글 카드의 답글 버튼 3종과 "답글 N개 더 보기" 컨트롤에 `hidden`(`src/components/comments.rs:203,253,297`, `src/screens/comments_render.rs:161`). 기존 답글 데이터 표시·조회 배선은 보존.
- 테스트: 동의 라벨 pin만 갱신(`tests/test_ui_regressions.py:268`).
- 검증: `cargo test` 127 passed, wasm check clean, wasm clippy `-D warnings` clean, `trunk build` success, python 209 tests / 실패 25건(베이스라인 동일, 신규 0), `git diff --check` clean.

### Blockers

- None.

### Notes

- 모두 D2 원칙대로 삭제 대신 `hidden` + `// HIDDEN (MVP ...)` 주석으로 처리했다.
- 설정의 "문의하기 (카카오톡 채널)"·버전 "최신 버전" 표기는 이번 수정 항목에 없어 변경하지 않았다.

### Next

- 실기기 수용 확인, 사후 삭제 패스.

## 2026-11-16 — MVP 피벗 우선순위 1 B~F 완료 (feat/mvp-rework)

### Completed

- **B 마무리**: 빼기 항목 진입점을 숨김 처리했다 — 알림 벨(`home.rs:331`), 새 이슈 pill(`home.rs:341`), 출석 배너(`fixture_attendance_banner` 호출 제거 + `#[allow(dead_code)]`), 분야 필터·정렬 시트(`HomeFilters`/`HomeSheet` 미렌더 + 보존), 카드 추천 이유·카드 저장(`home_issue.rs` `hidden=true`). 상태·요청 배선(`new_issue_count`, `overlay`, `saved`, `on_save`)은 그대로 보존.
- **C 완료**: 브리핑 상단은 뒤로가기만 남기고 저장 토글을 `hidden` 처리(`briefing.rs:320`). 3탭(브리핑/댓글/의견 지도)은 기존 `IssueTabs`가 이미 계약대로 렌더. 순서는 헤더 → 대표 사진(있을 때만) → 핵심 요약 → 본문 → 고정 CTA로 정렬. 사진 로드 실패는 `hero_failed`로 격리해 "대표 사진을 불러오지 못했어요" + "다시 시도"만 표시하고 나머지 섹션은 유지(Figma 8010:260). 이용 불가 문구는 8010:299와 일치 확인.
- **D 완료**: 3단계 문항·선택지·CTA가 MVP 프레임(8010:309/375/436)과 일치함을 확인하고, 로컬 문장 조합 대신 `api::comment_draft` 호출로 교체(`thought_buffer.rs:178`). 실패·빈 결과는 초안 없이 작성기로 이동하며 대체 문구를 만들지 않는다. 적용 시 작성기 위에 "생각 정리로 초안을 만들었어요. 자유롭게 고쳐 주세요" 안내(8010:558, `comments.rs:159`). `src/api.rs`의 TODO 제거.
- **E 완료**: 정렬·톤 필터 트리거를 숨겨 최신순 고정(`comments_controls.rs`), 반응(전구) 버튼 숨김(`feedback.rs`), 내 댓글 ⋯는 메뉴 없이 삭제 확인으로 직행(`comments_render.rs`), 삭제 확인 문구는 8010:807과 일치, 삭제 자리 문구 "삭제된 댓글이에요" 확인. 게시 성공 시 최신순 재조회로 내 댓글이 최상단 + "의견을 남겼어요" 토스트. 작성기 40~120px(5줄) 확장·빈 값 전송 비활성은 기존 계약 유지.
- **F 완료**: 의견 지도 푸터를 Ready·Loading 양쪽에 상시 표시(`opinion_map.rs`), 중앙 버블을 하드코딩 문구에서 실제 이슈 제목으로 교체, 버블 지름은 비중 기반(72 + 2×%) 유지, 묶음 상세 문구(댓글 N개·이슈 댓글의 M%·핵심 주장·주요 이유·묶음 댓글 보기)가 8010:977과 일치, M14 공통 교차점 토글은 숨김(비교 시트·API 보존). 저댓글 상태는 화면 유지(D12) — MVP 프레임에 대체 문구가 없어 현행 문구를 유지했다.
- **G 공통 팝업/토스트**: 작성 중 나가기 확인을 삭제 확인과 같은 `ActionConfirm`으로 통일(`comments_view_sheets.rs:85`), 화면별로 흩어져 있던 토스트를 `src/components/toast.rs` 하나로 통합(댓글 게시/삭제/신고/차단, 생각 저장, 의견 지도 수정 요청).
- 검증: `cargo test` 127 passed, `cargo check --target wasm32-unknown-unknown` clean, wasm clippy `-D warnings` clean, `trunk build` success, `python3 -m unittest discover -s tests` 209 tests / 실패 25건(develop HEAD 베이스라인과 동일, 신규 0).

### Blockers

- None.

### Notes

- 모든 빼기 항목은 삭제 대신 `hidden`/미렌더 + `// HIDDEN (MVP ...)` 주석으로 보존했다(사후 삭제 패스 대상).
- 저댓글(insufficient) 상태는 D12에 따라 레이아웃을 유지했다. MVP 프레임이 문구 대체안을 지정하지 않아 기존 문구를 그대로 두었다.
- 원격 D1 migration·배포·push·커밋은 하지 않았다.

### Next

- 실기기/시뮬레이터 수용 확인(온보딩 흐름, 키보드 동작, 무한 스크롤).
- 사후 삭제 패스: 로그인/회원가입/둘러보기/관심 분야 화면, 저장·필터·정렬·반응·공통 교차점 UI.

## 2026-11-16 — MVP 피벗 우선순위 1: 기기 익명 계정·온보딩 재구성·설정 간소화 (feat/mvp-rework)

### Completed

- 기준 전환: Figma `495qN4sBhMZJT9Uooy7LUf`의 `MVP 구현 기준` 페이지(`8010:2`) 1순위(A~G)를 기준으로 재작업 시작. 사용자 결정 D1~D12 확정(DEC-261116-mvp-rework-anonymous-identity-4db0).
- 버전 범프 커밋: `964b878 chore<version>: patch`(0.2.4→0.2.5, iOS build 5→6, 6파일) 후 `feat/mvp-rework` 분기.
- **A 완료**: 스플래시 1.2초 → `core::splash_destination(onboarded, has_nickname, consented)` 라우팅(첫 실행→온보딩 / 닉네임 없음→닉네임 / 동의 없음→동의 / 전부→홈). 신규 `src/screens/nickname.rs`(2~10자 실시간 검증, 기기 id 확보 → `POST /v1/auth/anonymous` → 토큰 키체인 저장 → 동의로 이동). 온보딩 `AFTER_ONBOARDING = Screen::Nickname`(로그인·둘러보기 화면 도달 불가). 동의 화면은 마케팅 제거 + 베타 테스터 댓글 수집·활용 추가(4개 모두 필수), 수락 시 `prism-consented` 마커 기록. `core::valid_nickname`(2~10 코드포인트, 제어·포맷 문자 거부, ZWJ/ZWNJ 허용) 추가.
- **식별**: `src/session.rs`에 `device_id` 키체인 어댑터(`device_id_load`/`device_id_store`, `src-tauri/src/lib.rs`)와 `prism-nickname`/`prism-consented` 로컬 저장, base64url 기기 id 생성(32바이트 → 43자) 추가. 세션 만료 시 로그인 화면 대신 같은 기기로 익명 세션 재발급.
- **로그인 제거(D2)**: `core::require_account` 삭제, 하단 내비게이션 홈·설정 2개로 축소(`token` prop 제거), 앱 헤더 로그아웃 제거, 브리핑·댓글의 로그인 게이트/프롬프트를 도달 불가로 만들고 비로그인 쓰기는 오류 문구로 대체. `Screen::Start/Login/Register/Interests`는 `#[allow(dead_code)]`로 보존(사후 삭제 패스).
- **B 부분**: 홈 인사말이 저장된 닉네임을 사용(`HomeContext.nickname`), 더 불러오기 버튼을 `IntersectionObserver` 자동 로딩(`InfiniteScroll`, sentinel)으로 대체(관찰자/콜백은 `on_cleanup`에서 disconnect). 목록 위치 복원은 기존 동작 유지.
- **G 완료**: 설정 메인을 닉네임 / 약관·정책 / 문의하기(비활성, D7) / 버전 정보(앱 버전만, D8)로 축소. `SettingsView::Policy` + `Screen::Document(DocKind)`로 서비스 이용약관·개인정보 처리방침·오픈소스 라이선스 정적 문서(시행일 + 조항 공통 틀, "운영·법무 검토 중" 명시) 추가. 하위 뷰(차단·추천·공지·계정)는 코드 보존, 진입점만 제거.
- **D9 API 클라이언트**: `api::anonymous_login`, `api::comment_draft`(null 초안 = 정상) 추가.
- 검증: `cargo test` 127 passed, `cargo check --target wasm32-unknown-unknown` clean, wasm clippy `-D warnings` clean, `trunk build` success, `python3 -m unittest discover -s tests` 209 tests(신규 6 포함) — 실패 25건은 develop HEAD(247d2c0)에서도 동일하게 실패하는 기존 결함으로 교차 확인.

### Blockers

- None (이번 라운드 범위 내).

### Notes

- **미완료(1순위 잔여)**: C(브리핑 3탭·저장 토글 제거·섹션 오류 처리), D(생각 버퍼 3단계 + AI 초안 연결), E(댓글 최신순 전용·작성기 5줄·게시/삭제/토스트/삭제 자리), F(의견 지도 푸터·묶음 상세·로딩), 그리고 B의 빼기 항목(새 이슈 pill·벨·출석 배너·필터/정렬 시트·추천 이유·저장) 진입점 제거.
- `[Fact]` `tests/test_ios_build_number.py`·`test_app_version_bump.py`·`test_release_*` 계열 25건은 develop HEAD에서도 실패한다(빌드 번호 1을 전제). 이번 변경이 만든 실패는 0건.
- 원격 D1 migration·Worker 배포·push·PR은 하지 않았다. 기능 작업은 `feat/mvp-rework`에 미커밋으로 남겼다.

### Next

- C → E 순서로 진행(공유 초안 계약 D를 E보다 먼저). 빼기 항목 진입점 제거 후 사후 삭제 패스.
- 기존 빌드 번호 테스트를 현재 값에서 기대값을 계산하도록 수정(별도 정비).

## 2026-11-04 — 메인 피드 1페이지 고정 수정과 version patch (develop)

### Completed

- `33e7c71` fix<app>: 메인화면 이슈 목록이 1페이지에서 고정되는 문제 수정(`src-tauri/src/lib.rs` 리프레시 경로 + rustfmt 설정 추가).
- `35315d2` chore<version>: version patch 0.2.2 → 0.2.3(tauri.conf.json, Cargo, iOS plist/project.yml).
- 작업 트리: 0.2.5 bump 파일세트가 미커밋으로 진행 중(같은 5파일 세트).

### Blockers

- None

### Next

- 0.2.5 bump 커밋 후, API provider 근본 원인 수정과 함께 iOS/TestFlight 수용 이어서 진행.


## 2026-11-03 — develop fast-forward 통합 (feat/issue-archive → develop)

### Completed

- `feat/issue-archive`(089f45f)를 `develop`으로 fast-forward 통합했다: develop@fdfb49d → 089f45f(본 브랜치는 feat/activity 726f1f5 위 재구성 — A0 릴리스 커밋 포함 버전 0.2.2/build 3·session ticket binding a67a0b0·activity 작업 전부 포함, ff-only 성공). 통합 결과 게이트 재실행: `cargo test -p prism-ui` 120 passed, wasm clippy `-D warnings` clean, `trunk build` success, `git diff --check` clean.
- 원격: 승인된 `origin develop` push를 이 커밋 직후 실행한다. 운영 백필·Worker 배포는 별도 승인 대기다.

### Blockers

- None

### Next

- API 원격 D1 0016·0017 apply(승인됨) 이후 배포 시 실기기 수용 항목을 이어서 진행한다.

## 2026-11-03 — 이슈 비교 화면 150페이지 load-more on `feat/issue-archive`

### Completed

- 이슈 비교 화면(`issues.rs`)이 `/v1/issues`의 150건 이슈 페이지를 load-more로 이어 읽어 1페이지 뒤 과거(아카이브) 이슈에도 도달한다. 오프셋은 소비한 이슈 수로 전진, 150 미만 페이지·10,000 상한에서 중단(`pagination.rs` `ISSUES_PAGE_SIZE`/`ISSUES_MAX_ITEMS`/`issues_next_offset` — 단위 테스트). 실패 시 `merge_page`의 truncate-first 재시도 의미론으로 중복 없이 같은 페이지 재요청.
- `api.rs` `fetch_issues`에 offset 인자 추가(`issues_list_path` 경로 빌더 + 테스트); 기존 호출부(briefing 폴백·opinion map·comments·thought buffer)는 offset 0으로 기존 동작 유지. 홈 피드 20건 계약·`MAX_ITEMS` 미변경.
- 검증: wasm clippy `-D warnings` 통과, `cargo test -p prism-ui` 120 passed, `trunk build` success, `git diff --check` clean.
- 문서: DEC-022에 이슈 페이지 계약 추가.

### Blockers

- None

### Next

- API 통합·배포 후 실기기에서 1페이지 뒤 과거 이슈 도달을 확인한다.

## 2026-11-03 — 이슈 상세 issue-id 조회·stale 선택 제거·activity 통합 on `feat/issue-archive`

### Completed

- A0 정리: 기존 dirty 7파일(`Cargo.toml`, `home.css`, `scripts/release_ios.py`, `src-tauri/Cargo.toml`, `Info.plist`, `project.yml`, `tauri.conf.json`)을 전수 검토 후 `feat/activity`에 3개 분리 커밋으로 기록했다(578e133 버전 0.2.2/build 3, deac52d release preflight unittest 게이트 보류, 726f1f5 홈 새 이슈 pill 하단 고정). 커밋 후 트리 clean.
- 로컬 통합을 저장소 정책대로 정리했다: `feat/issue-archive`를 `feat/activity`(726f1f5 — session ticket binding a67a0b0 보안 수정과 issue-lookup·save-control 작업 포함) 위로 rebase해 activity 작업을 잃지 않고 한 브랜치에 모았다. per-issue 브리핑 경로는 activity 브리핑 Effect 구조(retry·generation·disposed 처리)에 통합됐다. develop이 feat/activity를 fast-forward하면 본 브랜치도 fast-forward로 통합된다(원격 작업 없음).
- 리뷰 결함(stale selection) 근본 수정: `selected_issue`를 앱 수준 단일 신호로 두고, 모든 브리핑 진입이 쌍으로 기록한다. `HomeIssueCard`에 `carries_issue_id` prop을 추가해 실제 이슈 카드(홈·저장)만 id를 전달하고 Search의 synthetic 카드(`article_to_issue`)는 None으로 지운다(explore는 로컬 신호가 아닌 앱 신호를 받는다). 기사 전용 진입(saved 기사 행, comment 행, thought 기록)도 id를 지운다. thought 기록의 `IssueTarget::Issue`는 목록 스캔 없이 바로 id로 연다. `briefing_data.rs`의 `detail_issue_id` 순수 계약 함수로 카드 경로 결정을 일원화하고 계약 테스트를 추가했다.
- 브리핑 화면: id가 있으면 `GET /v1/issues/{id}`(api.rs `fetch_issue`+경로 빌더 테스트)로 헤더·요약·캐시 briefing을 채우고, briefing이 없는 아카이브 이슈는 기사 perspectives로 관련 기사만 채운다. id 없으면 기존 목록 스캔 폴백. per-issue 조회 실패는 related 오류가 아니라 "이 이슈를 볼 수 없어요" 상태로 처리한다. `pagination.rs` `MAX_ITEMS` 10,000, `Issue.briefing` 타입과 역직렬화 테스트 유지.
- 검증: `CARGO_INCREMENTAL=0 cargo clippy -p prism-ui --all-targets --target wasm32-unknown-unknown -- -D warnings` 통과, `cargo test -p prism-ui` 118 passed, `trunk build` success, `git diff --check` clean.
- 문서: DEC-022 신설(activity 트리 번호 관례상 다음 번호; 계획 문서의 "DEC-013"은 구 develop 기준 번호였음).

### Blockers

- None

### Notes

- 통합은 로컬 rebase로 완료됐고 원격 작업은 수행하지 않았다. `/v1/issues/{id}` 응답은 기존 `Issue` 필드에 `briefing` 추가만 있어 파싱 회귀가 없음을 테스트로 고정했다.
- 완전한 런타임 와이어링 검증(실제 네비게이션 시나리오)은 이 저장소의 순수 로직 테스트 하네스 범위 밖이다 — 실기기/시뮬레이터 수용 단계에서 확인 항목으로 남긴다.

### Next

- API 브랜치 통합·배포 후 실기기에서 아카이브 이슈 탭·상세 동작을 확인한다.

## 2026-10-28 — Phase 5 Comments completion on `feat/comments-live`

### Completed

- Replaced the comments placeholder with an API-backed Comments tab: issue-resolved list, threaded replies, lightbulb reactions, edit/delete, report/block, profile stats, tone filter/reveal, AI tone/rewrite/SuggestBar, caret insertion, leave guard, and in-memory M01 draft handoff.
- Added all 38 `?prism-frame=` query mappings and the frame→fixture→renderer table in `README.md`; fixture sample data is debug-only.
- App commits on `feat/comments-live`: `8b0517c`, `53afe74`, `828b2ce`, `4137ae3`, `6ea80de`, `d43a2a1`, `f99af90`, `3a7305b`, `a34c4a3`, `6d7788e`, `7b95f53`. API contract/edited timestamp commits are listed in sibling `../prism-api/.agents/PROGRESS.md`.
- Verification on the current feature tree: `cargo check --target wasm32-unknown-unknown`, `cargo clippy --target wasm32-unknown-unknown -- -D warnings`, 44 Rust tests, `trunk build`, and 8 Python tests passed. Local D1 migration `0012_comments_edited_at.sql` was applied; remote migration/deploy was not.

### Blockers

- Remote D1 migrations `0009`–`0012` remain unapplied.
- Unsafe-link allowed-domain policy, accumulated-report auto-hide criteria, and report-result notification behavior are undecided in the Figma/product contract.
- Settings block-list navigation remains deferred. Diverse-opinion groups are an Opinion Map Phase 6 dependency and sort falls back to latest order without groups.
- Pixel-perfect simulator acceptance was not run.

### Notes

- Parent commit `8dfbe8c` had described the earlier placeholder as complete; the parent history is corrected by a later documentation commit without rewriting that commit.

### Next

- Add the documentation commits, run the required feature-branch checks, then fast-forward-only merge to local `develop`; no push or remote migration.

## 2026-10-27 — Phase 2 Figma Home 구현

### Completed

- Figma Home section `4091:13920`의 7개 화면 상태 및 IA05/M02/M03 sheet를 실제 node tree와 인계 메모에 맞춰 구현했다. Notification bell/reward 정책은 미정이므로 live 동작은 inert이고, issue save/comment/opinion-map 액션은 후속 section으로 남겼다.
- API `0009_home_view_cursors.sql`, `GET /v1/home`, authenticated `POST /v1/me/home-view`를 구현했다. 전체 active-generation 이슈 수는 페이지/카테고리와 무관하게 집계하고, interest match인 경우에만 추천 근거를 제공한다. Migration은 local D1에서만 적용했다.
- App Home feed runner에서 회원의 서버 cursor, guest-local cursor, 첫 페이지 성공 후 cursor advance, Figma filters/sheets/states와 debug-only fixtures를 연결했다. Sample copy/counts는 release WASM에서 제외됨을 검사했다.
- App checks: WASM check, Clippy, 39 Rust tests, Trunk build, Python 8 tests 통과. API typecheck 및 8 files/84 tests 통과. `cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings`는 기존 `src/screens/terms.rs` lint 때문에 실패했으나 기본 Clippy command는 통과했다.
- Commits: API `TBD`; App `TBD`; local feature branches fast-forward to each `develop`. No push, remote D1 apply, or Worker deploy.

### Blockers

- Figma memo leaves notification and attendance rewards behavior unspecified; Home does not activate them. Issue-level save target remains undecided because current API saves articles, and comments/opinion-map routes are later sections.
- Screenshot/simulator acceptance is out of scope and still pending.

### Notes

- The 393×852 iPhone Home frame uses final Figma semantic tokens. Debug fixtures are reachable via `?prism-frame=home-*` only in debug builds.

### Next

- Start Search section `4091:13925` as the next independent feature phase; keep the unresolved Home actions inactive until policy is decided.

## 2026-10-27 — 0.1.3 release preparation

### Completed

- Set app package, Tauri config, generated iOS Info.plist and XcodeGen project version/build metadata to `0.1.3`.
- Pre-commit validation passed: `cargo check --target wasm32-unknown-unknown`, `cargo clippy`, `cargo test` (31), `trunk build`, Python tests (8), `cargo check --workspace`, `cargo test --workspace` and `git diff --check`.
- The approved API category migration and Worker deployment are recorded in sibling `../prism-api/.agents/PROGRESS.md`.
- The first archive attempt hit the documented `memory.copy` wasm-opt limitation. For the retry, temporarily added `data-wasm-opt-params="--enable-bulk-memory-opt"` to the Rust link in `index.html`; the archive succeeded and the original file was restored.
- Archive: `src-tauri/gen/apple/build/prism_iOS.xcarchive`; bundle ID `com.norangtongdal.prism`; `CFBundleShortVersionString=0.1.3`, `CFBundleVersion=0.1.3`. `codesign --verify --deep --strict` reported the app valid on disk and satisfying its designated requirement.
- `xcodebuild -exportArchive` completed the App Store Connect upload: `Upload succeeded` / `** EXPORT SUCCEEDED **`. The final upload output said `Uploaded package is processing.`

### Blockers

- App Store Connect processing completion, Export Compliance, and TestFlight availability have not been independently confirmed. Upload acceptance alone does not establish release availability.

### Notes

- App version metadata is aligned at `0.1.3` and pushed. The temporary `index.html` parameter was restored; no persistent source/version change was made for the wasm-opt workaround. API migration/deployment completed separately.

### Next

- Check App Store Connect for 0.1.3 processing completion, Export Compliance, and TestFlight availability; then perform device acceptance before claiming the release is available.

## 2026-10-27 — Phase 2 홈 결정 및 준비

### Completed

- Phase 2 계약을 사용자 문구 그대로 기록했다: 계정별 서버 cursor, 전체 이슈 서버 집계, 성공한 피드 로드 후 cursor 갱신, 관심사 일치 시에만 추천 이유 (DEC-012; parent DEC-010, API DEC-002).
- Release build가 debug-only failure fixture를 참조하지 않도록 `#[cfg(debug_assertions)]`를 fixture 주입부에 적용하고 Release 경고도 제거했다.

### Blockers

- Phase 2 구현은 시작하지 않았다. UI·API·migration 및 계약 테스트가 후속이다.

### Notes

- 원격 D1 및 Worker 배포는 범위 밖이다.

### Next

- `feat/home`에서 Figma 홈 구현, API cursor contract 연동, 게스트 로컬 cursor를 구현하고 오류·성공 경로를 테스트한다.

## 2026-10-27 — Final Figma category contract (category-contract)

### Completed

- Replaced the app category constants and contract test with `정치, 사회, 경제, 국제, 환경, 과학·기술, 교육, 문화` (DEC-010; cross-project parent DEC-009).
- Updated the API source mapping and local D1 migration `0008_figma_categories.sql`: `/tech`→`과학·기술`; `환경`/`교육` stay selectable but unmapped; legacy `IT과학` is converted and `생활`/`스포츠` values/articles are removed where no user FK dependents prevent it.
- Applied migrations through `0008` to local D1 only. Migration tests verify conversion, legacy removal, and atomic failure preserving comments/interests when a retired article has user references.
- API `npm run typecheck`, `npm test` (79), local-only Wrangler migration and post-migration category query passed. App `cargo check`, `cargo clippy`, `cargo test` (26) passed on `feat/category-contract`; commit `cb0e8e2` was fast-forward merged into `develop`, where all five required app checks passed.

### Blockers

- No category-code blocker. `환경` and `교육` remain unmapped to Daum sources; old referenced unsupported articles cause the migration to fail atomically instead of deleting user data. Remote apply is not approved or performed.

### Notes

- The category contract was isolated on matching `feat/category-contract` branches in app and API; API merge commit is `2385d95`, app merge commit is `cb0e8e2`, and parent decision commit `01bc3b7` is separate.

### Next

- Phase 1 is blocked before implementation by the email-only/SSO Figma login controls versus the existing email+password API contract. Resolve that flow before creating `feat/onboarding-auth`.

## 2026-10-27 — Phase 1 start/login frames (feature branch)

### Completed

- Implemented the 13 section `4091:13913` screen states, added the IA01 screen, and routed first-run/returning users through Start. Onboarding copy and its Figma 1/3–3/3 sequence are updated to the final handoff.
- Reused the existing email/password API after an email-first login screen and additional password step; signup uses password → terms → interests. Kakao/Google/Apple buttons display Figma labels and show `준비 중` without making a request.
- Rebuilt the terms and interests surfaces with final Figma copy/layout and the shared primitives. Agreement rows remain research/mock labels already present in the repo; no legal terms are invented. Interests persist through existing GET/PUT endpoints.
- Added debug-only `?prism-frame=` entry points for all 13 Figma frame states plus password-step fixtures; local debug fixtures bypass auth/session/interest network requests. Release WASM build completed and a string check found the fixture route tokens absent.
- Feature commit `386beac` was fast-forward merged into `develop`; follow-up fix `eecb4d7` corrects Figma character aspect ratios and was also fast-forward merged. All five app checks passed on final merged `develop`: wasm check, Clippy, 31 Rust tests, Trunk build, 8 Python tests. Release target check/build passed; a string scan confirms debug fixture tokens are absent from optimized WASM.

### Blockers

- No product/API decision blocker. Actual social sign-in is a user-approved nonfunctional placeholder. Legal-text/detail navigation remains unavailable in Figma/repo; no legal copy was invented. Final visual 393×852 screenshot comparison remains a later phase.

### Notes

- Figma-specified sub-AA combinations remain per user blanket exception DEC-009; known extra disabled-state examples include tertiary `#A9A7B1` on white `2.37:1` / disabled fill `#E6E6E9` `1.91:1`, danger `#E5484D` on white `3.91:1`, and brand `#6478FF` on white `3.70:1`.
- `cargo fmt -- --check` was separately inspected; stable rustfmt cannot honor existing nightly-only repository settings and reports formatting differences in older sources. Only newly added helper files were formatted; no broad repository reformat was applied.

### Next

- Screenshot acceptance for this and remaining sections is scheduled for the final phase. Both feature and develop branches are local; no push was performed.

## 2026-10-27 — Phase 0 shared design foundation

### Completed

- Replaced the superseded Figma reference with final file `tTZI0OhLwdCGmbT7RSi0Si`, recorded the 9 UI sections, and added semantic tokens for Figma colors, Pretendard type sizes/line heights, spacing, radii, and shadows.
- Added reusable button, card, chip, comment/reply/activity, reaction/suggestion, opinion-map bubble, and settings row/toggle Leptos components. The onboarding Primary CTA uses the shared button primitive; other screens remain unchanged.
- Phase 1 on `feat/onboarding-auth`: added Start, final onboarding copy/illustration states, Figma-layout email login and API-backed password step, signup password→terms→interests, Figma SSO buttons with notice-only behavior, terms all-required checkbox state, and interests GET/PUT UI.
- Added all 13 debug-only query fixtures (`?prism-frame=<id>`); release wasm build succeeds and has none of the fixture route tokens in its strings.
- Pre-merge checks passed on the feature branch: wasm check, Clippy, 30 Rust tests, Trunk build, and 8 Python tests. Release check/build also passed.
- The user approved retaining every Figma-specified color combination verbatim (“전부 Figma 그대로 (일괄 예외)”). Known sub-AA examples and blanket policy are recorded in DEC-009.
- Commits `c6161f7`, `ca6eae8`, and `781f8e0` are on `develop` after a fast-forward merge from `feat/design-system`. Final `develop` verification passed: WASM check, Clippy, 26 Rust tests, Trunk build, and 8 Python tests.

### Blockers

- No code blocker. Full 393×852 simulator screenshot comparison remains deferred to the final design acceptance round.

### Notes

- `cargo fmt -- --check` was separately attempted; existing repository-wide formatting differences and stable-rustfmt warnings make it fail. No broad reformat was applied. The separate initial Info.plist commit used `chore(app):` per the user instruction; later work follows repository `type<scope>:` history.

### Next

- The 393×852 iOS simulator visual comparison remains scheduled with the other section acceptance checks. The checkout is `develop`; no remote push was performed.

## 2026-10-27 — 0.1.2 iOS archive 및 App Store Connect 업로드

### Completed

- 기존 0.1.1보다 높은 앱 버전/`CFBundleVersion` 0.1.2를 설정하고 `b3c6088 chore<app>: bump iOS release to 0.1.2`로 커밋했다.
- 기존 `origin/feat/basic`의 `77af374`에서 앱 업로드 기록 `1042e1d`까지 push했다. API `main`도 `d692824..ff747da`로 기존 origin에 push됐다.
- `cargo check --workspace`, `cargo test --workspace` (26 tests), `git diff --check`를 통과했다. `cargo tauri ios build --ci --archive-only --export-method app-store-connect`로 0.1.2 archive를 생성하고 `xcodebuild -exportArchive`의 App Store Connect 업로드가 `Upload succeeded` / `** EXPORT SUCCEEDED **`를 보고했다.

### Blockers

- App Store Connect processing 완료, Export Compliance, TestFlight 설치·기기 수용 검증은 확인하지 않았다. 업로드 성공만 확인했다.

### Notes

- Trunk `wasm-opt` 123/126이 Rust 출력의 `memory.copy`를 기본 설정에서 거부했다. Archive 시에만 `index.html`에 `data-wasm-opt-params="--enable-bulk-memory-opt"`를 임시 지정해 최적화를 유지했고, 성공 후 원본으로 복원했다. 현재 저장소 기본 설정으로 같은 archive를 재생성하면 오류가 재현될 수 있다.
- 첫 export는 `rsync`의 서로 다른 버전(`/usr/bin/rsync`와 Homebrew 3.5.1)이 충돌해 `Copy failed`였다. 재시도에서 system binaries가 먼저 선택되도록 `PATH`를 설정해 업로드했다. 새 인증정보를 생성하거나 읽지 않았다.

### Next

- App Store Connect의 0.1.2 processing·준수 상태를 확인하고 publisher 권리 재확인 및 iOS 기기 수용 검증을 마친 뒤 배포 범위를 결정한다.

## 2026-10-27 — P5 운영 검증 및 CI

### Completed

- 앱 GitHub Actions에서 workspace 테스트, wasm32 check, `prism-ui` wasm Clippy deny warnings, Python unittest를 실행하도록 구성했다. CI에는 secret을 사용하지 않는다.
- 변경 없이 release profile 설정을 non-root `src-tauri/Cargo.toml`에서 workspace root `Cargo.toml`로 옮겼다. `cargo test --workspace`에서 무시되는 profile 경고가 사라졌다.
- 검증: workspace tests 26개, wasm check, wasm Clippy `-D warnings`, Python tests 8개, `git diff --check` 통과.

### Blockers

- CI/profile 차단 사항은 없다. iOS/macOS 기기의 Keychain·접근성 수용 검증은 P4 잔여다.

### Notes

- API 소유 session cleanup, database index, auth limiter, cron metrics는 부모 handoff와 API 저장소에 기록한다. 앱 commit에는 앱 소유 파일만 포함한다.

### Next

- 배포 전 simulator/device에서 iOS/macOS Keychain 복원, 만료 세션 로그인 라우팅, modal focus/scroll 동작을 확인한다.

## 2026-10-27 — P4 앱 요약·이슈·세션·접근성

### Completed

- Article and issue summaries now render only when text is present and `ai_generated` is true; text is ordinary escaped Leptos text, with explicit AI labels, safe source links, and metadata fallback. Added the public multi-outlet issue comparison screen using `GET /v1/issues`.
- Added 20-item home/explore pagination with a 1000-item cap, load-more/end states, page replacement on retry, and `RequestEpoch` stale-response protection.
- Added iOS/macOS Keychain token persistence through exact-pinned `keyring = 3.6.3` (`apple-native`), launch restore, compensating logout if storage fails, generation-bound 401 handling, and token-matched Keychain deletion. No token enters localStorage. DEC-007 records the user's choice.
- Mapped API error codes to distinct Korean copy, added pure tests for error mapping, summary visibility, pagination, and session restore/expiry. Confirmed `greet` had no remaining references and removed it.
- Added dialog focus restoration to opener and body scroll lock/unlock including component cleanup. Added progress and decision records; parent P4 status is coordinated in `../.agents/HANDOFF.md`.
- Automated verification: workspace Rust tests, wasm target check, prism-ui wasm Clippy with `-D warnings`, Python tests and `git diff --check` passed. Device/simulator accessibility and Keychain tests were not run.

### Blockers

- No code blocker. iOS/macOS Keychain behavior and visual/keyboard/VoiceOver accessibility still require a device or simulator acceptance check.

### Notes

- Browser-only Trunk preview explicitly reports that its session lasts only for that run; no browser storage fallback is used. Native iOS/macOS Tauri mode requires the Keychain command to succeed before accepting the session.
- Reviews found and the implementation fixed stale 401/session-generation, browser-preview persistence ambiguity, server-session compensation after Keychain write failure, saved-list account-generation checks, URL authority validation, same-process Keychain deletion races, and a forgeable page-event session-expiry boundary. Final focused security re-review found no remaining Critical/High/Medium finding. Process-local serialization does not claim cross-process atomicity.
- P4 당시 non-root Cargo profile 경고는 P5에서 workspace root로 옮겨 해결했다.

### Next

- Verify iOS/macOS Keychain persistence, expired-session route to login, and modal focus/scroll behavior on simulator/device before distribution.

## 2026-10-26 — 8개 공통 카테고리 계약 (DEC-006)

### Completed

- API와 앱의 카테고리를 정치·경제·사회·국제·IT과학·문화·생활·스포츠 순으로 통일하고 `src/types.rs` 계약 테스트를 추가했다.
- 부모 `.agents/HANDOFF.md`에 제품 방향/구현 단계/위험을 기록했다. API 쪽에서는 legacy `기술` rows를 옮기는 신규 migration을 작성하고 로컬 test DB에서 articles/interests 및 중복 관심사 병합을 검증했다.
- 검증: API Vitest 30개와 TypeScript typecheck 통과, workspace Rust tests 18개 통과.

### Blockers

- API의 `0002_eight_categories.sql`은 운영 D1에 적용하지 않았다. 원격 migration은 별도 승인 전 금지한다.
- 직접 크롤러·본문 저장·clustering·OpenRouter summaries는 다음 구현 단계다. 크롤링 권리/robots/약관도 미확정이다.

### Notes

- API Git 저장소는 이미 독립 `.git`과 기존 commit/`origin` remote가 확인되어 재초기화 또는 원격 작업하지 않았다.

### Next

- `.agents/HANDOFF.md`의 P1에서 법적/robots/host allowlist 조건을 확인한 후 크롤러를 구현한다.

## 2026-10-26 — 공개 샘플 피드 및 iOS 0.1.1 업로드

### Completed

- Production D1에 승인된 가상 샘플 기사 6개(id 1–6)를 넣었고 `https://prism.bdev.io` API에서 확인했다. 공개 클라이언트에도 보인다. 별도 승인이 있기 전까지 유지하며 삭제하거나 재시드하지 않는다.
- `src-tauri/tauri.conf.json`의 0.1.1 설정으로 Apple Distribution 서명 Team `SVRJUE76G4`의 archive를 App Store Connect 전송 단계까지 업로드했다(업로드 UUID `299e0b39-5334-4812-8ee6-17eebf17c559`).
- 앱 검증: Rust 테스트 17개 및 wasm Clippy 통과. API 검증: 테스트 29개 통과. iPhone 0.1.0 로그인이 사용자 확인으로 성공했다.

### Blockers

- App Store Connect의 처리 완료, TestFlight 제공 여부/접근 및 Export Compliance 상태는 확인되지 않았다. 업로드 성공은 처리 완료나 배포 가능 상태를 뜻하지 않는다.
- iPhone에서 0.1.1 설치 및 운영 API 피드 smoke는 아직 확인되지 않았다. 사용자 확인은 0.1.0 로그인에 한정된다.

### Notes

- 앱의 기본 API host는 이미 `https://prism.bdev.io`이며 Tauri production CSP도 이를 허용한다. 이전 네트워크 실패 원인은 확인되지 않았으므로 추측성 API 변경은 하지 않았다.
- `cargo audit`의 Tokio 경고가 현재 코드에서 도달 가능한 경로인지 검증되지 않았다.

### Next

- App Store Connect processing 상태와 Export Compliance를 확인하고, TestFlight에서 0.1.1 설치 후 iPhone 피드/API 성공 및 실패 경로를 smoke-test한다.

## 2026-10-26 — production native scrypt 교체

### Completed

- Production D1에서 deploy 직전 사용자 수 0을 확인했다. `node:crypto` scrypt `N=2^15,r=8,p=3`, key 32 bytes, salt 16 bytes, `maxmem=64 MiB`로 바꾸고 Argon2id legacy code 및 `@noble/hashes`를 제거했다. hash format은 `scrypt$ln=15,r=8,p=3$...`이며 입력 파라미터는 승인된 OWASP 프로파일만 허용한다.
- Vitest workerd에서 scrypt hash는 98ms wall time으로 성공했다. `npm run typecheck`, 전체 테스트 23개, `npm audit`, `npm audit --omit=dev`가 통과했다.
- Worker version `91d64e39-0202-4936-b8fb-c8182e2ae638`를 기존 D1·Rate Limit binding·`prism.bdev.io`·cron 설정으로 재배포했다.
- Production GraphQL window `2026-10-26T06:31:00Z`–`06:32:00Z`: requests 8, CPU P50 746µs, CPU P99 235,184µs, wall P99 481,220µs. Nonexistent-email login 401, curl total 0.971196s. Window에는 그 login 한 건과 일반 smoke 요청 7건이 있었다.

### Blockers

- GraphQL P99는 혼합된 8개 production requests의 percentile이며 KDF 단일 span은 제공하지 않는다. 따라서 235,184µs는 dummy scrypt login의 production CPU proxy다.
- Rate Limit binding은 location별 approximate/eventually consistent이다. Provider keys는 미설정이며 실제 ingestion은 확인하지 않았다.

### Notes

- 93ms/hash 기존 Argon2id test benchmark는 production CPU P99 1,460,756µs를 약 15배 과소평가했다. Current scrypt limiter 30/min을 production P99 proxy로 계산하면 약 7.06 CPU seconds/minute/location이다.
- Test runtime의 예전 `2025-09-02` compatibility fallback warning은 Vitest plugin upgrade 이후 재현되지 않았다.

### Next

- Provider secrets는 별도 승인 후 설정한다. 만료된 session row 정리 및 실제 기기 흐름은 별도 범위다.

## 2026-10-26 — Worker 보안 검토 후속 및 전역 해시 제한

### Completed

- 리뷰·보안 지적을 반영해 interests 교체를 D1 batch transaction으로 묶고, 요청 body를 Content-Length 없이 스트리밍 제한하며, Bearer token 형식을 엄격히 검증했다. Python `html.unescape`와 일치하도록 HTML5 named/numeric entity decoding을 추가했다. 중복 가입은 Python과 같이 409를 반환하되 해시는 한 번만 수행한다.
- D1 IP 제한 뒤 고정 키 Workers Rate Limiting binding(`PASSWORD_HASH_LIMITER`, namespace `2414291535942553`, 30회/60초/location)을 추가했다. 사용자 승인 trade-off: 대규모 공격 중 정상 사용도 잠시 429를 받을 수 있다.
- Vitest plugin을 `@cloudflare/vitest-plugin` 1.4.7 / Vitest 5.0.5로 올리고 의존성 보안 업데이트를 적용했다. Vitest 22개, typecheck 및 npm audit 모두 통과했다.
- Worker version `f8df1efe-26e7-4e92-9b08-6b0f746d9d9c`를 `prism.bdev.io`에 재배포했다. Production smoke: health 200 + 보안 헤더, saved 401, Tauri preflight 204, evil origin 403, categories 200, 존재하지 않는 계정 login 401 (`time_total=2.135820s`), 잘못된 Bearer 401.

### Blockers

- Cloudflare Rate Limiting은 location별 근사·eventually consistent 제한이므로 임계값을 넘길 수 있다. 별도 KDF CPU span은 없고 GraphQL 결과는 혼합 요청 percentile이다.
- 제공자 키는 여전히 승인 범위 밖이며 live ingestion은 확인하지 않았다.

### Notes

- 10개 기존 Worker의 최신 version bindings를 Cloudflare API로 read-only 확인했고 `ratelimit` binding은 발견하지 않았다. 이전 Argon2id production CPU P99는 약 1.46s/hash였고, scrypt 교체 결과 및 현재 rate cap 추정치는 이 파일 상단의 최신 entry를 따른다.
- duplicate registration은 HTTP 409로 이메일 등록 여부를 노출한다. Python API와 동작 일치를 유지하기 위해 이 enumeration risk를 수용했다.
- npm 보안 검사는 `npm audit` 및 `npm audit --omit=dev` 모두 취약점 0건. 현재 vitest 실행에서 compatibility-date fallback warning은 재현되지 않았다.

### Next

- 제공자 secret은 별도 승인 후 설정한다. iOS/실기기 앱 흐름은 별도 검증한다.

## 2026-10-26 — Cloudflare Worker API 전환

### Completed

- 형제 프로젝트의 Python/Docker API를 TypeScript Cloudflare Worker, D1 스키마, 매시간 Cron Trigger 및 Worker API 테스트로 대체했다. 앱 기본 API는 `https://prism.bdev.io`이며 운영·개발 CSP에서 배포 API와 로컬 Wrangler 주소를 분리했다.
- 제공자 자격증명은 명시된 범위에 따라 배포하지 않았다. 키를 설정할 때까지 API는 빈 피드를 반환한다.

### Blockers

- 실제 자격증명을 통한 제공자 수집은 검증하지 않았다. 승인된 범위에서 키를 설정하지 않았다.
- 당시 workerd test benchmark의 Argon2id wall time은 약 92ms였으나 이후 production GraphQL CPU P99는 약 1.46s였고, 해당 test benchmark는 운영 비용을 과소평가했다. 당시 테스트에서 보인 `2025-09-02` compatibility-date fallback은 Vitest plugin upgrade 후 해소됐다.

### Notes

- API 원본은 `/private/var/folders/dc/jl2vnvjx7wg294hnm6lfxj7c0000gn/T/opencode/prism-api-python-backup.tgz`에 백업했다.
- D1 `prism-api` (`151a6c19-76ee-4203-bf0c-7ca23c2eb26d`)와 Worker 버전 `ee160ed7-8b6c-46f9-8245-65be8a12a893`를 사용자 지정 도메인 `prism.bdev.io`, cron `0 * * * *`로 배포했다. Smoke test: health 200 + 보안 헤더, 비인증 저장 목록 401, 허용 preflight 204, 거부 preflight 403, categories 200.
- 검증 당시: `npm ci`, `npx tsc --noEmit`, `npx vitest run`(10개), 앱 `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(17개), `trunk build`, 앱 Python 테스트(8개)가 통과했다. Argon2id의 92ms workerd 결과는 이후 production 측정으로 대체되었다.

### Next

- 제공자 키는 별도 사용자 승인을 받은 뒤 Worker secret으로 설정하고 실제 데스크톱/iOS 사용자 흐름을 별도로 확인한다.

## 2026-10-26 — 앱·API 경계 점검 및 로그아웃 연결

### Completed

- 앱·API를 함께 점검하고 서버에 이미 있던 세션 폐기 경로를 앱의 로그아웃 화면에 연결했다. 서버 확인 후에만 계정 토큰·검색 기록·선택 기사·필터를 지우며, 실패 시 서버 세션이 남을 수 있음을 밝히는 기기 전용 종료를 제공한다.
- 요청 세대와 토큰을 함께 확인하여 로그아웃 응답이 교체된 계정에 적용되지 않도록 하고, API 통합 검사에 미인증·중복 로그아웃 실패를 추가했다.
- wasm 검사·Clippy·Trunk 빌드와 Rust 테스트 17개, 앱 Python 테스트 7개, 백엔드 테스트 5개 및 Compose 설정 검사를 통과했다.
- 별도 임시 Docker 컨테이너에서 `/health` 200 및 미인증 저장 목록 401을 확인하고 컨테이너를 정리했다.

### Blockers

- 실제 브라우저/iOS 사용자 여정, Compose 기본 호스트 포트 구동·공급자 데이터, 운영 HTTPS API 주소는 아직 검증하지 못했다. 기본 `127.0.0.1:8000`은 기존 `pll-svc-graph` 컨테이너와 충돌하므로 해당 서비스는 건드리지 않았다. 인증 시도 제한은 현재 서버 프로세스 내 IP별 카운터라 다중 IP·재시작에 취약하다.

### Notes

- `cargo audit`의 `glib`·`tokio` unsoundness 경고 및 비유지보수 의존성은 별도 영향 분석이 필요하다. 계정 자동 복원 정책은 미정이므로 메모리 토큰만 유지한다.
- 실패한 Compose 기동이 빈 `prism-api_prism-data` 이름 붙은 볼륨을 생성했다. 사용자 승인 없이 삭제하지 않았다.

### Next

- 브라우저 및 iOS에서 로그인→로그아웃 성공·네트워크 실패·기기 전용 종료를 확인하고, 운영 API origin과 인증 시도 제한 정책을 확정한다.

## 2026-10-26 — Figma 진입 경로와 최근 검색어 재확인

### Completed

- Figma의 01 스플래시 인계와 03 최근 검색어 상태를 다시 확인하고, 완료 표시가 정확히 `yes`일 때만 재방문으로 판정하도록 수정했다. 첫 실행은 온보딩, 로그인하지 않은 재방문은 시작/로그인, 활성 세션은 홈으로 가도록 순수 전이와 테스트를 추가했다.
- 최근 검색어를 앱 실행 동안 공유하여 탐색 화면을 나갔다 돌아와도 유지하고, 기기 저장소에는 기록하지 않도록 했다. wasm 검사·Clippy·Trunk 빌드, Rust 테스트 15개, 앱 Python 테스트 7개, 백엔드 테스트 5개, Compose 설정 검사를 통과했다.

### Blockers

- 인증 토큰이 메모리에만 있으므로 앱을 재시작한 뒤 인증 세션 복원은 제공하지 않는다. Docker 실행·공급자 실데이터·iOS 실화면은 이번 검증에 포함되지 않았다.

### Notes

- 확인한 공개 Figma 파일의 최종 수정 시각은 2026-10-19로, 이후 새 디자인 개정이 확인된 것은 아니다. 기존 인계와 구현 사이의 차이를 바로잡았다.

### Next

- 세션 복원 여부를 제품·보안 계약으로 결정하고, 남은 화면별 Figma 상태 및 실제 iOS 동작을 검증한다.

## 2026-10-19 — 01~07 화면별 서브에이전트 구현·통합

### Completed

- 7개 Figma 섹션을 개별 `src/screens/{onboarding,home,explore,briefing,account,saved,states}.rs`로 구현하고 `app.rs`의 화면 전환·공통 상태·CSS에 연결했다. 기존 기록 화면은 `src/records.rs`에서 확장했다.
- 리뷰에서 확인한 분야만 선택했을 때의 조회 누락, API보다 긴 검색어 허용, 관심 분야 응답 경합을 수정했다. Rust 테스트 14개, 앱 자산 검사 4개, 백엔드 테스트 5개와 Clippy·Trunk 빌드를 통과했다.

### Blockers

- Docker 데몬·실제 네이버/카카오 API 자격증명·iOS 기기 검증 환경을 확보하지 못했다. 전체 Figma 상태와 사용자 여정의 실기기 수용 검증은 남았다.

### Notes

- 기사 제목·언론사·링크만 표시하며 약관·알림·보상은 MockUp이다. 출처 링크만으로 검증된 논점·기사 요약을 만들지 않는다.
- 전체 기사에 걸친 내 댓글, 생각 기록 수정·삭제, 답글·좋아요는 백엔드 계약이 없어 미구현이다. Figma 관심 분야 8개와 서버 5개도 아직 다르다.
- 온보딩 원문 중 지원하지 않는 요약·입장 주장 문구와 장식용 선택 표시를 제거했다. 기존 미커밋 자산은 보존했다.

### Next

- API 미지원 활동 기능의 계약을 확정하고 화면별 통합/기기 테스트를 수행한다. 운영 HTTPS API origin이 정해지면 CSP/CORS를 검증한다.

## 2026-10-19 — 01~07 연구용 기본 흐름

### Completed

- 사용자 결정에 따라 01~07 기초 탐색, 이메일 가입·로그인, 저장·댓글·생각 기록, 오류·빈 상태와 연구용 MockUp을 연결하고 `../prism-api`에 Docker·SQLite·제공자별 메타데이터 수집을 추가했다(DEC-002).
- 백엔드 HTTP 통합 테스트 5개, Rust 정적 분석·테스트 3개, Trunk 번들, 자산 검사 4개를 통과했다. 실제 공급자 API 키는 제공되지 않았다.

### Blockers

- Docker 데몬 소켓이 없어 컨테이너 실행을 검증하지 못했다. iOS 시뮬레이터/실기기 탐색, 실제 제공자 키로 기사 적재 및 전체 디자인 상태 수용 테스트는 미완료다.
- 실기기/운영 HTTPS API 주소와 CSP/CORS 연동은 환경 정보를 받은 뒤 검증해야 한다.

### Notes

- 기존 브랜드·번들 아이콘의 미커밋 변경을 유지했다. 새 형제 디렉터리는 기존 앱 Git 저장소에 포함되지 않는다.
- 기사 요약/본문·자동 주장 분류는 제공하지 않는다. 이메일 소유 확인·복구도 사용자 결정상 제공하지 않는다.
- 화면 간 검색 요청 세대 검증으로 오래된 응답의 상태 덮어쓰기를 방지했고, 로그인 후 관심사 조회 실패를 명시적으로 표시한다.

### Next

- Docker 엔진과 제공자 키를 준비해 실제 기사 유입과 네트워크 실패를 검증하고 iOS 기기에서 01~07의 개별 화면·디자인·성공/실패를 확인한다.

## 2026-10-19

### Completed

- 최종 Figma 파일의 `Handoff`, `component`, `Prism UI` 세 페이지와 7개 UI 섹션을 확인했다.
- `Logo/*`, 11종 `Character/*`, 68종 outline + 6종 filled `Icon/*` 자산을 전달용 Figma에서 확보하고 기존 삼각형 로고를 대체했다.
- 환영 화면에 새 브랜드 블루와 원본 이미지를 적용하고, 데스크톱/iOS 번들 아이콘 슬롯을 새 심볼로 재생성했다.
- README 및 6개 프로젝트 문서에 최신 범위·방향·미정 항목을 반영했다.
- `cargo check --target wasm32-unknown-unknown`, `cargo clippy --all-targets --target wasm32-unknown-unknown -- -D warnings`, `cargo test`(Rust 테스트 0개), `trunk build` 및 자산 검증용 Python 단위 테스트 4개가 통과했다. 비루트 Cargo 패키지의 profile 무시 경고는 유지된다.

### Blockers

- iOS 시뮬레이터/실기기 시각 검증과 최종 제품 화면 구현은 아직 완료되지 않았다.
- Figma에서 제공된 심볼은 흰 배경의 래스터 이미지다. 배경 없는 벡터 원본은 확보되지 않았다.
- 알림·보상/로그인·약관/데이터 출처 등 일부 서비스 계약과 외부 이미지 사용 권리는 미확정이다.

### Notes

- 예전 brand-kit의 A/B/C 세 색 로고는 새 전달용 Figma의 방사형 블루 심볼과 다르다(DEC-001).
- Figma Handoff는 화면 샘플 데이터를 가상으로 명시하고 로고·아이콘 SVG/PNG 선행 내보내기를 완료하지 않은 상태였다. 이번 자산은 해당 컴포넌트에서 직접 추출했다.
- 기존 환영 화면의 버튼 문구를 실제 인사말 동작에 맞춰 변경했다. 기존 `greet` 명령의 실패 처리와 Tauri의 비활성 CSP는 별도 후속 보안 점검이 필요하다.
- 빌드/테스트 결과는 이번 작업 종료 보고에 따르며, 기기 검증으로 대체할 수 없다.

### Next

- 개발자 핸드오프의 미정 내용을 제품 담당자와 확정하고 전체 화면 구현을 계획한다.
- iOS 시뮬레이터/기기 화면에서 실제 앱 아이콘, 색상, 서체, 로고를 확인한다.

## 2026-10-08

### Completed

- 최초 브랜드 키트의 Pretendard와 구형 삼각형 로고를 환영 화면에 연결하고 6개 프로젝트 문서를 생성했다. 2026-10-19 최종 전달용 디자인으로 대체했다.

### Blockers

- 최초 작업 당시 iOS 실화면은 검증하지 않았다.

## 2026-10-27 — Phase 3 Search clippy warning cleanup

### 완료

- `cargo clippy` 경고 3종 제거: `SORTS` 상수, `sort_label` 함수 및 테스트 단언 삭제; `Explore`에서 미사용 `pagination` 파라미터 제거(app.rs 호출부 동시 갱신).
- `README.md`에 Phase 3 Search 디버그 fixture 5종 표 추가; 상단 요약에 Phase 3 반영.
- `.agents/TODO.md`에 Phase 3 Search 완료 항목 추가.
- app 5개 checks 통과, `cargo clippy` 경고 0.

### 다음

- Redesign Phase 4 Briefing (`4091:13930`).

## 2026-10-27 — Phase 4 Figma Briefing 구현

### 완료

- Figma section `4091:13928` 프레임 6종(collapsed/expanded/loading/related-error/unavailable/sources-sheet) 구현.
- 브리핑 탭 헤더(브리핑/댓글/의견 지도), 출처·업데이트 버튼, 히어로 사진, 핵심 요약, 뉴스 본문, 미확인 내용, IA09 관점 비교(collapsed/expanded), IA10 관련 기사·영상, 하단 CTA, 출처·업데이트 바텀시트 구현.
- debug-only fixtures 6종 추가; release wasm 미포함 검증.
- API 변경 없음 (기존 /v1/articles/:id/perspectives 재사용). 중립 본문/미확인 내용/구조화된 관점은 API 미지원 → summary 기반 fallback + TODO.
- app 5개 checks 통과, clippy 경고 0.

### 다음

- Redesign Phase 5 Comments.

## 2026-10-27 — Phase 5 Figma Comments 구현

### 완료

- Figma section `4091:13932` 38개 debug fixture 구현 및 파싱 테스트.
- issue-level 댓글 API (threads/reactions/sort/filter/report/block/profile/AI tone-check fallback) 백엔드 완료.
- Comments 화면 Briefing 탭에 연결.

### 다음

- Redesign Phase 6 Opinion Map.
## 2026-11-01 — 최종 검증 패스: 5개 체크 재실행, Simulator 6화면 재캡처, 보안 finding 종결

### Completed

- 커밋된 상태(`a67a0b0`)에서 결정적 검사 5종을 새로 실행해 전부 통과했다: `git diff --check acc2362..HEAD` clean, `cargo test` 114 passed / 0 failed, `cargo clippy -- -D warnings` warning 없음, `trunk build` success, `python3 -m unittest discover -s tests` 198 OK.
- iPhone 17 Simulator에서 커밋 상태를 재검증했다. 1420에 fresh `trunk serve`(현 빌드, wasm 78,374,103 bytes)를 띄우고 앱을 재실행해 6화면(home · briefing · comments · 의견 지도 · 내 활동 · 설정)을 `sim/final2/`에 재캡처했고, 각 화면이 실제 콘텐츠(헤더·탭·카드·버블·설정 행 등)를 렌더함을 육안으로 확인했다.
- `@security` 게이트의 MEDIUM finding(issue-lookup 세션 경쟁)을 `a67a0b0`에서 종결했다: `IssueLookupTicket`이 요청에 사용한 토큰까지 결속하고 `still_owns`가 토큰을 함께 비교하므로, 순수 토큰 변경(로그아웃·계정 전환) 뒤 도착한 이전 세션의 응답이 stale issue id를 게시하지 못한다. 회귀 테스트 `issue_lookup_ticket_rejects_token_change`를 추가했다.
- 기능 커밋 5개(`415f950`, `d554f62`, `ecbf510`, `e7b0fb6`, `a67a0b0`)가 `origin/feat/activity`에 반영되어 로컬·원격 HEAD가 동일함을 `git status`(ahead/behind 없음)로 확인했다.

### Blockers

- None

### Notes

- 흰 화면의 원인 두 가지를 규명·해소했다: (1) 1420을 점유한 타 워크트리(`worktrees/prism-release/app`)의 스테일 trunk가 구 빌드를 서비스, (2) devUrl에 `/index.html?prism-frame=…` 경로·쿼리를 넣은 오버라이드가 Tauri iOS 자산 프록시를 깨뜨려 `.wasm` 요청이 8,951바이트 HTML로 반환됨(그 결과 wasm 초기화가 끝나지 않아 흰 화면). devUrl은 루트(`http://localhost:1420/`)여야 한다.
- iOS Tauri는 `tauri://localhost`를 로드해 devUrl의 경로·쿼리를 전달하지 않으므로, Simulator 캡처 시에만 `index.html`에 임시 `history.replaceState('?prism-frame=…')`를 주입했고 캡처 후 완전히 제거해 `index.html`을 커밋 상태로 복원했다(`git diff --quiet` clean).
- 원격 push는 이미 완료되어 있어 추가 push를 하지 않았고, 다른 저장소도 건드리지 않았다.

### Next

- 남은 항목은 `.agents/TODO.md`의 IA19/IA20/IA21 노드 단위 대조와 실기기(비시뮬레이터) 픽셀·접근성 검증이다.

## 2026-10-31 — 로그인 진입·조회 실패 회귀 수정 및 URL/포트 일치 Simulator 재시도

### Completed

- 저장 컨트롤은 게스트일 때 issue ID 조회 상태와 무관하게 로그인으로 연결하고, 인증 사용자에게 `Loading/Ready/Failed` 상태 및 실패 재시도를 제공한다. 댓글/지도 lookup은 독립 generation과 `IssueLookupTicket`(기사 ID·session generation 포함)으로 stale 응답을 막고, signal dispose 응답을 폐기한다.
- Opinion Map의 로그인 복귀 목적지를 기존 앱 return signal에 저장하고, Comments의 기존 Comments 복귀 동작을 회귀 assertion으로 고정했다.
- `cargo test` 113개, WASM `cargo check`, Clippy(`-D warnings`), Python unittest 198개, `trunk build`, `git diff --check` 통과. 변경 후 review/security 재검토에서 blocking finding/앱 측 취약점 없음.

### Blockers

- iPhone 17 Simulator에서 installed debug binary에 포함된 URL `http://localhost:1422/index.html?prism-frame=comments-guest`와 동일 포트의 Trunk 서버를 확인했다. Trunk URL은 HTTP 200, `lsof`는 앱 PID의 1422 연결을 확인하지만 Tauri WebView 캡처는 흰 화면이다. 같은 URL을 Simulator Safari에서 열면 Comments guest UI가 표시된다. Tauri WebView 원인은 미확정이고 Safari 캡처는 앱 수용 증거가 아니다.
- 마지막 `/sync-decisions` preflight는 archive `.agents/TODO.md`와 같은 `prism-ui/TODO.md` 목적지 hash가 source `feat/activity` HEAD ancestry와 일치하지 않아 foreign-content guard로 중단했다. 해당 preflight에서 archive write는 없었다.

### Notes

- standalone `trunk build` 완료 후 dev server만 실행한 재시도에서도 Tauri 화면은 흰색이었다. 이전 동시 실행에서 Trunk finalized-HTML race가 있었으나 단독 재시도로도 해결되지 않아 원인은 확정하지 않는다.
- dirty baseline은 스테이징·되돌림하지 않았고 commit/remote 작업은 하지 않았다.

### Next

- Tauri WebView 흰 화면의 원인을 확정하고 Simulator 앱에서 게스트 저장→로그인, lookup 실패→retry를 실제 탭/캡처로 확인한다. archive TODO lineage 충돌은 별도 archive override/recovery handoff가 필요하다.

## 2026-10-31 — 저장 조회 로그인·재시도 경로 수정 및 Simulator 재검증

### Completed

- 저장 버튼은 lookup 상태와 상관없이 게스트 로그인을 허용하고, 인증 사용자에게는 명시적 `Loading/Ready/Failed` lookup 상태와 실패 재시도를 제공한다. 댓글·지도 lookup은 별도 generation과 article/session ticket으로 응답 소유권을 검사하며, 댓글 헤더는 새 조회·선택 부재·실패에서 stale 값이 남지 않도록 초기화한다.
- 의견 지도 저장에서 로그인하면 기존 전역 return signal을 통해 Opinion Map으로 돌아오도록 연결했다. Comments 로그인 모달의 기존 Comments 복귀 경로를 회귀 테스트로 고정했다.
- `cargo test` 113개, WASM `cargo check`, clippy(`-D warnings`), Python unittest 198개, standalone `trunk build`, `git diff --check` 통과. 변경 후 review/security 재실행: 코드 finding 없음(댓글 로그인 동작은 source-wiring assertion 기반이라 UI interaction 증거는 제한적).

### Blockers

- iPhone 17 Simulator에서 Trunk `1422`와 Tauri dev URL `http://localhost:1422/index.html?prism-frame=comments-guest`를 일치시켰고, 설치된 `prism.debug.dylib`에서도 동일 URL을 확인했다. `curl`은 HTTP 200이며 `lsof`에 앱→1422 연결이 보이지만 Tauri WebView 캡처는 흰 화면이다. 같은 URL은 Simulator Safari에서 댓글/북마크 화면을 렌더한다. Tauri WebView의 빈 화면 원인은 미확정이라 Simulator 수용은 완료하지 않았다.
- 이전 Trunk 동시 실행 실패(`error writing finalized HTML output`)를 배제하려고 standalone `trunk build`를 끝낸 뒤 서버를 단독 실행해 재검증했지만, Tauri 화면은 계속 흰색이었다.

### Notes

- Search 카드의 기존 synthetic `article_to_issue` ID 저장 경로는 이번 변경 범위에서 수정하지 않았고 별도 follow-up gap으로 보고한다.
- 이번 후속 수정은 기존 dirty baseline 위에만 추가했으며, staging/commit/remote 작업은 하지 않았다.

### Next

- Tauri Simulator WebView가 동일 dev URL을 실제 렌더하는 원인을 확인하고, 댓글 비로그인 저장 탭→로그인, 조회 실패→retry, Opinion Map 동일 상태를 캡처한다. Safari 렌더 캡처는 Tauri 앱 수용 증거를 대체하지 않는다.

## 2026-10-31 — 리뷰 수정: 저장 로그인 게이트 및 이슈 조회 재시도

### Completed

- 저장 버튼은 issue ID 조회 전에도 게스트 탭을 로그인 안내로 연결하고, 인증 사용자는 `Loading` 중에만 비활성화한다. 댓글/의견 지도 이슈 조회 실패는 `Failed` 상태·오류 안내·명시적 재시도로 표현한다.
- 조회 retry는 댓글/지도 본 요청과 분리된 generation을 사용하고, 응답 게시 전 요청 세대·선택 기사·session generation을 확인한다. 댓글 로그인 복귀는 Comments, 지도 로그인 복귀는 Opinion Map으로 보존한다.
- 회귀 검증: `cargo test` 113개, WASM `cargo check`, clippy(`-D warnings`), Python unittest 198개, `trunk build`, `git diff --check` 통과. 별도 review/security 재실행에서 blocker와 앱 측 취약점은 발견되지 않았다.

### Blockers

- iPhone 17 Simulator 앱은 여전히 흰 화면이다. 설치 debug bundle에 `http://localhost:1422/index.html?prism-frame=comments-guest`가 포함되고, 같은 checkout의 Trunk 1422는 HTTP 200이며 `lsof`에서 앱-서버 연결도 확인했지만 캡처가 비어 있다. 같은 URL은 Simulator Safari에서 페이지를 렌더링한다. Tauri WebView의 실제 실패 원인은 미확정이며 픽셀 검증은 완료하지 않았다.

### Notes

- 별도 `trunk build`와 `trunk serve`를 병행했던 이전 실행에서는 `error writing finalized HTML output`가 관측됐다. 이후 단독 build 완료 후 서버만 실행한 재시도에서도 Tauri 앱은 흰 화면이어서 build race만으로 원인을 단정하지 않는다.
- 변경은 기존 dirty tree에 추가됐고, staged 파일·커밋·원격 작업은 없다.

### Next

- Tauri WebView의 흰 화면 원인을 확정한 뒤 Simulator 앱에서 댓글 비로그인 저장 버튼의 로그인 이동과 댓글/지도 조회 실패 후 재시도를 실제 탭으로 검증하고 캡처한다. 흰 화면 캡처는 시각 수용 증거로 사용하지 않는다.

## 2026-10-31 — 댓글·의견 지도 저장 연결 및 헤더 Figma 대조

### Completed

- 댓글·의견 지도는 기존 `fetch_issues` 응답에서 선택 기사의 소유 이슈 ID를 해석하고, 공용 `SavedState`/`spawn_issue_save`로 저장·해제를 요청한다. 로그인 게이트, 요청 중 비활성, 오류 표시, 세션 세대 보호를 유지했다. API 계약과 서버는 변경하지 않았다.
- 댓글·의견 지도 디버그 fixture에는 네트워크를 호출하지 않는 로컬 북마크 상태를 연결했다. 내 활동·설정 메인 제목/탭 상단은 Figma `4091:13952`/`4091:13957`의 393px·20px 타이틀·44px 행 규격으로 CSS를 조정했고, 의견 지도 캔버스의 최소 높이를 Figma `4045:11974`의 380px에 맞추되 콘텐츠가 더 많으면 확장되게 했다.
- `cargo test` 110개, wasm `cargo check`, clippy(`-D warnings`), `trunk build`, Python unittest 197개, `git diff --check` 통과.

### Blockers

- iPhone 17 Simulator 실행은 시도했으나 앱은 흰 화면으로 남았다. `cargo tauri ios dev`는 기본 포트 점유 후 별도 포트에서 Xcode를 열었고, 직접 `xcodebuild` 빌드·`simctl` 설치/실행은 성공했지만 화면 렌더링이 되지 않아 Figma 픽셀/기기 검증은 완료하지 못했다.

### Notes

- 기사 ID와 이슈 ID는 다를 수 있어 두 상세 화면의 기존 이슈 조회 결과를 매핑에 재사용하고, 단위 테스트로 불일치 ID를 고정했다.
- 기존 dirty 변경은 덮어쓰거나 스테이징하지 않았다. 독립 커밋 및 원격 작업은 하지 않았다.

### Next

- Tauri iOS Simulator의 빈 화면 원인을 해결한 뒤 댓글·의견 지도 저장 동작과 브리핑·댓글·의견 지도/Activity/Settings 헤더를 iPhone 393×852 Figma 프레임과 비교한다. 기존 `.agents/TODO.md`의 IA19 및 기기 비교 항목을 완료하기 전에는 시각 검증 완료로 표시하지 않는다.

## 2026-10-30 — 배포 실행: API·DB 배포 완료, iOS TestFlight는 서명 경로 부재로 중단

### Completed

- **API·DB 배포 완료**(승인 "API·DB와 TestFlight", 사용자 원문 "배포 ㄱ"): 형제 저장소 `../prism-api`에서 운영 D1 `0015_public_profile.sql` 적용 + Worker 배포를 수행했고 운영 smoke까지 통과했다. 상세 대상·명령·rollback 기준은 `../prism-api/.agents/PROGRESS.md` 참조(운영 version `8579a487-…`, 직전 `2a07b5cb-…`).
- **앱 소스 상태**: HEAD `acc2362` (`feat/activity`), 버전 `0.2.0`(Cargo.toml·tauri.conf.json 일치). 이번 배포 창에서 앱 소스·설정 파일은 변경하지 않았다(문서만 갱신).

### Blockers

- **iOS TestFlight 업로드 중단 — 배포 서명 경로 부재(정확 근거)**:
  1. **Apple Distribution 인증서·개인키 없음**: `security find-identity -v -p codesigning` → Apple Development 2건뿐, distribution 0건. `security find-certificate -a -c "Apple Distribution"` → 0건. 검색 목록은 login keychain 하나뿐이고 System keychain도 0건. Xcode 배포 로그가 참조한 배포 인증서 hash(`59548C3F…`)도 로컬에 존재하지 않는다(프로비저닝 프로파일이 인증서를 지칭하지만 개인키가 없어 재서명 불가).
  2. **App Store Connect API key 없음**: `~/.appstoreconnect`·`~/private_keys` 부재 → `-allowProvisioningUpdates`로 클라우드 관리 배포 인증서를 만들 수 없다.
  3. **ASC 계정 세션 없음**: `~/Library/Developer/Xcode/UserData/Accounts` 부재, `defaults read com.apple.dt.Xcode IDEProvisioningTeams` 키 없음.
  4. **재현된 export 실패**: `xcodebuild -exportArchive`(method `app-store-connect`, destination `export`, 로컬 전용·업로드 없음) → `error: exportArchive Copy failed` / `** EXPORT FAILED **`. 같은 배포 로그에 ASC의 `bundle version must be higher than the previously uploaded version`(-19241/-19232, `ERROR.ATTRIBUTE.INVALID.DUPLICATE`)가 기록돼 **0.1.6 빌드가 이미 사용됨**을 확인했다.
  5. **기존 archive 2건은 사용 불가**: `~/Library/Developer/Xcode/Archives/2026-10-29·2026-10-30/prism_iOS.xcarchive` 모두 **0.1.6**·`Apple Development` 서명이며 현재 소스(0.2.0)보다 오래됐다 — 업로드 대상이 아니다.
  6. 저장소 `src-tauri/gen/apple/ExportOptions.plist`는 `method: debugging`(개발용)이라 그대로는 App Store export가 아니다.
- **필요한 사용자 조치(이 순서로)**:
  1. 이 머신에서 **Apple Distribution 인증서+개인키** 확보: Xcode → Settings → Accounts → Manage Certificates → `+` → Apple Distribution(이 머신 CSR로 생성) 또는 기존 distribution 인증서 `.p12`(개인키 포함)를 login keychain에 import.
  2. Xcode에 **ASC 계정 로그인**(자동 서명으로 App Store 프로파일 조회) 또는 **ASC API key** 준비(`-authenticationKeyPath/-authenticationKeyID/-authenticationKeyIssuerID`).
  3. 이후 `method: app-store-connect` ExportOptions로 export → **build 번호는 이미 사용된 0.1.6보다 높아야** 한다(현재 소스 0.2.0이 충족 — 버전 조정 불필요, 다만 동일 0.2.0 재업로드 시 build 번호 증가 필요).
- 이전 세션의 인증 실패(0.1.6 archive 업로드 시 `Failed to Use Accounts`, Apple Distribution 인증서+개인키 부재)는 **해소되지 않았으며 은폐하지 않는다** — 위 1~3이 그대로 남아 있다.

### Notes

- 원격 작업은 형제 저장소 API·DB에만 수행했다. 앱 저장소의 Git 원격 작업·push는 하지 않았고 `secret_exec`도 사용하지 않았다. 비밀·PII는 출력하지 않았다.
- TestFlight 단계는 빌드 전 단계에서 중단했다: 서명 경로가 없으면 업로드 가능한 산출물을 만들 수 없어, 시간을 쓰는 archive 빌드 대신 정확한 차단 근거를 기록했다.
- 기존 dirty 문서(`.agents/PROGRESS.md`, `.agents/TODO.md`)의 이전 내용은 보존하고 이 항목만 추가했다.

### Next

- 위 사용자 조치 1~3 완료 후: `tauri ios build`로 현재 소스(0.2.0) iOS 아카이브 생성 → `method: app-store-connect` export → TestFlight 업로드. **업로드 성공 / ASC processing / TestFlight availability를 각각 분리해 확인**한다(업로드 성공이 배포 가능을 의미하지 않는다).
## 2026-10-30 — 설정 기능 완결: 추천 설정·공개 닉네임·차단 목록·공지사항·로그아웃 진입

### Completed

- **추천 설정(IA25)**: 사용자 결정 "추천 설정 전체"·"기존 기준 전체"·"개인화만 끄기"에 따라 `GET/PUT /v1/me/recommendation`(`{personalization}`)을 Settings에서 켜고 끈다. off이면 서버가 관심 분야 기반 정렬 개인화와 추천 이유(`recommendation_interest`)를 비활성하고, `추천순`/`최신순` 자체 동작은 그대로다. "추천 기준(관심 분야) 변경"은 기존 Interests 화면으로 연결. 저장 성공 후 Home 복귀 시 피드가 재조회된다(`returns_from_preference_screen`).
- **공개 닉네임(별도)**: 사용자 결정 "별도 공개 닉네임"·"중립 기본값 + 변경"·"중복 허용"에 따라 Settings에서 공개 닉네임을 조회·수정한다(`GET/PUT /v1/me/profile`). 댓글·답글·프로필·차단 목록 표시명이 계정 이메일 local part를 파생하지 않는다(API 계약 변경, prism-api DEC-011).
- **차단 목록(IA26)**: 기존 조회/해제 위에 API가 공개 닉네임을 반환하도록 전환돼 행별 표시명이 실제 공개 닉네임이 된다(미설정 계정은 중립 기본값 폴백).
- **공지사항**: 사용자 결정 "앱 내 정적 목록"·"초기 빈 목록"에 따라 API 없이 앱 내 정적 `NOTICES`(초기 `&[]`)로 구현하고 빈 상태를 표시한다. 로그인 없이 볼 수 있다.
- **계정 관리(IA27)**: 사용자 결정 "로그아웃만"에 따라 로그아웃 진입만 제공하고, 기존 서버 revoke 흐름·실패 처리를 공유 `LogoutContext`로 재사용한다(헤더 진입과 동일 구현·동일 상태).
- **소유권/수명 근원 수정(독립 리뷰 5라운드)**: 설정 값·쓰기 슬롯·행별 pending을 **셸/세션 소유 `SettingsState`**로 옮기고, 쓰기 직렬화(설정별 `WriteSlot` ticket), **write-aware load revision**(settle된 PUT 값을 stale GET이 덮지 않음), **generation+ticket 소유권**(토큰 A→B→A ABA 차단), **로그아웃 cleanup 세션 가드**를 적용했다. `settings.rs`는 렌더 전용(로컬 신호는 sub-page `view`뿐).
- 검증: `cargo test -p prism-ui` 108, `cargo clippy -p prism-ui --target wasm32-unknown-unknown -- -D warnings` clean, `trunk build` success, `python3 -m unittest discover -s tests` 115, `git diff --check` 0. 파일: `settings.rs`/`settings_logic.rs`/`settings_actions.rs`/`settings_state.rs`/`settings_slots.rs` (모두 <300 LOC).

### Blockers

- **앱 실행 의존(서버 미배포)**: 이 설정 기능은 API의 공개 닉네임/추천 preference 계약에 의존한다. `0015_public_profile.sql`은 **로컬·테스트 D1에만** 적용됐고 원격 D1·Worker에는 배포되지 않았다 — 운영 API에는 `/v1/me/profile`·`/v1/me/recommendation`이 없어 설정 화면의 해당 항목이 실패한다(차단 목록도 `users.nickname` 조회가 없으면 500). 원격 적용·배포는 사용자 승인 단계로 이번 범위 밖이다.
- 없음(원격 금지 준수). 커밋·push 미실행.

### Notes

- 사용자 결정 원문: "추천 설정 전체"; "로그아웃만"; "앱 내 정적 목록"; "별도 공개 닉네임"; "중립 기본값 + 변경"; "중복 허용"; "기존 기준 전체"; "초기 빈 목록"; "개인화만 끄기".
- **미검증(브라우저/기기)**: 실브라우저·시뮬레이터·실기기에서 설정 재진입 경합, 동시 차단 해제, 로그아웃 세대 전환을 실행 검증하지 않았다 — 순수 상태 기계 단위 테스트와 소스 구조 pin으로만 고정했다(하네스 부재).
- **잔여 위험**: PUT 응답만 유실되면 낙관값을 `previous`로 롤백하고 다음 로드에서 수렴한다(적용 순서 자체는 직렬화로 보장). 차단 해제는 성공·실패 모두 목록을 권위 재조회한다(행 외 2건 GET 추가). `error`/`toast`는 세션 소유라 화면 이탈 후에도 남는다. 설정 화면에 로그아웃 진입이 2곳(헤더·계정 관리) 보이지만 공유 상태로 중복 revoke는 불가하다.
- 기존 dirty 문서(`.agents/PROGRESS.md`, `.agents/TODO.md`)의 이전 내용은 보존하고 이 항목만 추가했다.

### Next

- API `0015_public_profile.sql` 원격 적용(승인·백업·preflight 후)과 Worker 배포 — 그 전까지 설정 기능은 로컬·테스트 API에서만 동작한다.
- 실브라우저/기기에서 설정 재진입·동시 해제·로그아웃 세대 전환 수용 검증.
- `fix/figma-sheet-shadow` 병합, ASC/TestFlight 재개 등 기존 항목은 각 조건 대기.

## 2026-10-30 — debug fixture 경로에도 safe area 단일 소유 보존

### Completed

- **원인**: `comments_fixture_states.rs`의 Filter/Profile/Tone/M07(+신고) fixture가 `SheetShell` 없이 `.comments-sheet`를 직접 렌더 → 스타일시트에서 `env(safe-area-inset-bottom)`를 제거한 뒤 **fixture 경로에는 인셋이 전혀 없음**.
- **수정**: 각 fixture 시트에 공유 `.prism-sheet-safe-area` 스페이서 추가 → fixture 경로도 **시트당 inset 소유자 1개** 유지(live 경로는 `SheetShell`이 담당).
- **테스트**: `.comments-sheet fixture-sheet` 선언 수와 `.prism-sheet-safe-area` 수가 정확히 일치해야 함(새 fixture가 safe area를 조용히 빠뜨리지 못하게).
- **브라우저 실측**: `comments-filter-sheet` / `comments-profile` fixture에서 `spacers: 1`, `padding-bottom: 24px`, `has_env: False` 확인.

### Blockers

- 없음(원격 금지 준수). 실기기 미실행.

### Notes

- 검증: python 97, `cargo test -p prism-ui` 84, `--workspace --all-targets` clippy clean, `trunk build` success, `git diff --check` 0.
- Tone/M07 fixture는 URL 프레임 이름이 없어(다른 fixture에 포함 렌더) 브라우저 개별 측정 불가 → 동일 렌더러/소스 카운트 테스트로 커버.
- iOS 실기기 safe-area 인셋 magnitude는 여전히 미실측(desktop Chromium `env()`=0px).

## 2026-10-30 — safe area 단일 소유권 정정 (댓글 시트 2x inset 제거)

### Completed

- **원인**: `.comments-sheet`가 `calc(24px + env(safe-area-inset-bottom))`를 유지하면서 공유 `SheetShell`이 `.prism-sheet-safe-area`도 렌더 → 댓글 시트는 시스템 인셋을 **2번** 적용.
- **수정(소유권 경계)**: safe area는 **공유 chrome(스페이서)이 단독 소유**. `.comments-sheet`는 24px gap만 유지(`padding: 8px 0 24px`)하고 `env(safe-area-inset-bottom)` 제거. 규칙·근거를 CSS 주석으로 명시.
- **테스트(단일 소유 강제)**: 공유 chrome을 쓰는 시트(home/briefing/comments)는 `safe-area-inset-bottom`을 포함하지 않아야 하고, 공유 스페이서가 유일한 소유자이며, 24px gap은 별도로 고정(중복 제거가 gap을 지우지 못하게).
- **브라우저 실측**: Home·Briefing 시트가 각각 `.prism-sheet-safe-area` **1개**, 자체 padding에 추가 인셋 없음(home 0px, briefing 20px), padding-top 8px.

### Blockers

- 없음(원격 금지 준수).

### Notes

- 검증: python 96, `cargo test -p prism-ui` 84, `--workspace --all-targets` clippy clean, `trunk build` success, `git diff --check` 0.
- **기기 실측 gap 명시**: desktop Chromium에서 `env(safe-area-inset-bottom)`가 0px로 해석되어(`spacer_height: 0px`) 실제 인셋 크기는 실기기(iOS)에서만 확인 가능. 구조적 단일 소유권만 검증됨.
- 경계: SheetShell을 쓰지 않는 시트(`.bottom-sheet` 신고 사유, `.thought-buffer-sheet`, `.map-detail-sheet`, `.map-correction-sheet`)는 스페이서가 없어 각자 `env()`를 소유 — 시트당 단일 소유 불변식은 유지되나 스타일이 이원화되어 있음(기록만).

### Next

- iOS 실기기에서 safe-area 인셋 실측.
- 댓글 계열 시트 live 경로 실측(로그인+기사).

## 2026-10-30 — 시트 chrome Figma 기하 정합 (safe area·이중 inset 정정, dead CSS)

### Completed

- **safe area 복원**: `SheetShell`이 `.prism-sheet-safe-area`(`env(safe-area-inset-bottom)`) 스페이서를 렌더 → Home 위임 시 사라졌던 홈 인디케이터 여백이 모든 시트에 공통 적용.
- **이중 inset 정정**: 핸들 자체 margin 제거(시트가 `padding-top: 8px`로 Figma 10:260의 8px 담당), 공통 헤더를 Figma 52px 행(0/8/0/20 인셋, 44px 닫기)으로 정합. Briefing 시트는 `padding: 8px 0 20px` + `.sources-sheet-body`가 좌우 20px 담당, 댓글 시트는 상단 인셋+하단 gap만 유지하고 내용에 `margin-inline: 20px`.
- **dead CSS 정리**: 이제 쓰이지 않는 `.home-sheet-handle`/`.home-sheet-header`/`.home-sheet-safe-area` 규칙 제거.
- **회귀 테스트**: `SheetChromeLayoutTest`가 핸들 margin 0, 시트별 상단 인셋, 좌우 패딩 부재, 본문 인셋, 공유 safe area, dead 규칙 부재를 고정.
- **브라우저 실측(playwright+Chrome, `trunk serve`)**: `home-category-sheet`·`briefing-sources-sheet` 모두 `handle_top=8`, `title_left=20`, safe area 존재, 열림 시 포커스 내부, Tab 30회 후 내부, 외부 강제 이동 후 회복, Escape 닫힘 — 전부 PASS.

### Blockers

- 없음(원격 배포 금지 준수). 실기기 미실행.

### Notes

- 검증: `cargo test -p prism-ui` 84, python 94, `--workspace --all-targets` clippy clean, `trunk build` success, `git diff --check` 0.
- 댓글 필터 시트는 해당 fixture가 정적 뷰를 렌더해 live `SheetShell` 측정이 불가 → 댓글 계열은 CSS/단위 테스트로만 검증.

### Next

- 댓글 계열 시트를 live 경로(로그인+기사)에서 실측.
- Settings IA25/IA27/공지사항(정책), IA20/21 노드 대조.

## 2026-10-30 — 시트 공유 lifecycle을 Home·Briefing까지 일원화

### Completed

- **Home 시트 프레임과 Briefing 출처 시트를 `sheets::SheetShell`로 위임**(클래스 `home-sheet-overlay`/`home-bottom-sheet`, `briefing-sheet-overlay`/`briefing-sheet` 유지). 이전에는 활성 시트 레지스트리·focusout 회복이 `SheetShell`에만 있어 Home/Briefing 시트는 키보드 소유권 등록과 포커스 회복이 없었음.
- 이제 모든 시트가 동일한 lifecycle(핸들+헤더+44px 닫기, 참조 카운트 body lock, focus trap, 활성 시트 소유권, focusout 회복)을 공유.
- 회귀 테스트: `SheetCloseBehaviorTest`가 공유 계약( sheets.rs가 chrome/다이얼로그 시맨틱/Escape/트랩/레지스트리/focusout 소유, Home·Briefing이 위임)을 고정.
- **브라우저 실측(playwright + 시스템 Chrome, `trunk serve`, `?prism-frame=home-category-sheet`)**: Home 시트가 공유 chrome으로 렌더, 열림 시 포커스 다이얼로그 내부, Tab 40회 후에도 내부 유지, **외부 강제 이동 후 자동 회복**, Escape 닫힘 — 모두 PASS.

### Blockers

- 없음(원격 배포는 금지 준수).

### Notes

- 검증: `cargo test -p prism-ui` 84, python 89, wasm 및 `--workspace --all-targets` clippy clean, `trunk build` success, `git diff --check` 0.
- 트리밍: Home 시트의 `home-sheet-safe-area` 스페이서와 `home-sheet-*` chrome 클래스는 공유 `prism-sheet-*`로 대체(통일 결정). `.home-sheet-handle`/`.home-sheet-header`/`.home-sheet-safe-area` CSS는 이제 미사용(데드 CSS 별도 TODO 범위).

### Next

- 중첩 시트 실측(두 시트 동시 열림)과 나머지 화면 키보드 점검.
- Settings IA25/IA27/공지사항(정책), IA20/21 노드 대조.

## 2026-10-30 — 요청 소유권·생명주기 재리뷰 수정 (saved/shared set/loads/disposed)

### Completed

- **Saved 직접 해제의 공유 소유권 통합**: 이슈 단위 해제가 이제 공유 `SavedState`에서도 그 행을 소유(`begin`/`settle`/`abandon` + `is_pending` 가드) — 화면 전환 후 같은 이슈에 두 번째 요청이 시작되지 않고, 공유 집합이 낙관적 해제를 즉시 반영.
- **load 시퀀싱**: `SavedState`가 `LoadTicket(seq, settle_epoch)`으로 full load를 직렬화 — 같은 세션의 두 fetch가 **나중에 시작한 쪽**으로 결정되고(역순 덮어쓰기 제거), mutation 이전에 시작한 load는 여전히 폐기.
- **disposed 신호 위험 재현·수정**: disposed `RwSignal` 접근이 panic(`reactive_graph traits.rs:361`)함을 테스트로 재현. `saved.rs`는 await 후 `is_disposed()`를 먼저 검사해 폐기된 로컬 신호를 읽지 않음.
- **포커스 트랩 공유·회복**: `sheets.rs`의 `run_focus_trap`/`trap_action`을 `SheetShell`·홈 시트·브리핑 출처 시트에 적용하고, 외부로 강제 이동한 포커스를 다이얼로그로 회복.
- 회귀 테스트: 두 load 순서, disposed 신호 panic, 트랩 wrap/recover, LoadTicket 기반 저장 상태 테스트 갱신.

### Blockers

- 없음(원격 배포·기기 검증은 금지·미실행).

### Notes

- 검증: `cargo test -p prism-ui` 82, wasm 및 `--workspace --all-targets` clippy clean, `trunk build` success, `python3 -m unittest` 92, `git diff --check` 0.
- 브라우저 실측(키보드 Tab 순환·중첩 시트)은 하네스 부재로 **미실행**이며 순수 상태 기계 테스트로 고정.
- `.agents` dirty 기존 내용 보존.

### Next

- 브라우저 검증 하네스 도입 여부 결정 후 키보드/중첩 시트 실측.
- Settings IA25/IA27/공지사항(정책), IA20/21 노드 대조.

## 2026-10-30 — 저장 소유권·세션·시트 lifecycle 재리뷰 수정

### Completed

- **Explore 실제 세션/context**: `explore.rs`가 자체 `RwSignal(None)`+`HomeState::new(None)`을 만들던 것을 제거하고 셸의 `token`/`home_state`를 prop으로 주입(`app.rs`). 검색 저장이 실제 세션으로 수행되고 공유 saved 집합·분야 목록을 사용.
- **저장 상태 소유권 재설계**: `SavedState`를 "mutation은 자기 이슈 1개만 소유(settle 시 `authoritative`에서 그 이슈만 편집), full load는 `settle_epoch`이 변하지 않았을 때만 적용"으로 변경. 역순 변이 응답·초기 GET 경쟁이 최신 결과를 덮어쓰지 않고, **이후 fresh reload는 서버 외부 변경을 정상 반영**. `begin_session`은 세션 전환 시 전부 무효화.
- **Saved 탭 동시 해제**: 단일 `busy: Option<i64>` → per-item `Vec<i64>`, 해제 성공 시 전체 목록을 응답으로 교체하지 않고(다른 해제를 되살리지 않음) 해당 행의 낙관적 제거를 유지, 실패 시 `restore_saved`가 서버 정렬(`saved_at` DESC)로 복원.
- **시트 body lock 소유권**: `home_sheet`의 body lock을 참조 카운트(`BodyLockState`)로 바꿔 중첩 시트가 비순서로 닫혀도 잠금이 깨지지 않음. `lock_body()`/`restore_sheet(opener, was_open)`로 계약 통일.
- **포커스 트랩**: 공유 `SheetShell`이 Tab/Shift+Tab을 다이얼로그 내부에서 순환시켜 키보드 포커스가 시트를 벗어나지 않음(web-sys `Node`/`NodeList` feature 추가).

### Blockers

- 없음(원격 배포·기기 검증은 금지·미실행).

### Notes

- 검증: `cargo test -p prism-ui` 79, wasm 및 `--workspace --all-targets` clippy clean, `trunk build` success, `python3 -m unittest` 92, `git diff --check` 0.
- 신규 회귀 테스트: `mutation_results_never_overwrite_each_other_in_any_order`, `a_stale_load_cannot_regress_a_settled_mutation`, `a_fresh_reload_still_reflects_changes_made_outside_this_client`, `a_failed_mutation_restores_the_value_it_started_with`, `a_session_load_forgets_every_override`, `a_failed_release_restores_the_row_in_the_server_order`, `nested_sheets_keep_the_body_locked_until_the_last_release`.
- 브라우저 실측(deferred 응답·키보드/multiple sheet)은 이 세션에 하네스가 없어 **미실행**이며, 순수 상태 기계 테스트로 고정했다.
- `.agents` dirty 기존 내용(0.1.6 TestFlight 항목)은 보존.

### Next

- 브라우저에서 deferred 응답·키보드 Tab 순환·중첩 시트 잠금 실측.
- Settings IA25/IA27/공지사항(정책), IA20/21 노드 대조.

## 2026-10-30 — Settings 08·차단 목록, Home 이슈 저장, 시트 헤더 통일, 저장 상태 공유

### Completed

- **Settings 08 + 차단 목록(조회/해제/진입)**: `src/screens/settings.rs` 신규(IA23 설정 메인 + IA26 차단 목록), `Screen::Settings` + 라우팅, BottomNav 설정 버튼이 실제 이동(준비 중 제거), 댓글 필터 시트 "차단한 사용자 관리" 행에서 진입. API는 `GET /v1/me/blocks`가 `count`+`items`를 반환하고 `DELETE /v1/users/:id/block`(호출자 스코프·멱등) 추가 — prism-api `69e2121`.
- **차단 목록 개인정보 수정**: `listBlocks`가 대상 이메일 localpart를 반환하지 않고 비식별 중립 라벨(`차단한 사용자`)을 서버에서 반환 — prism-api `5fb1174`. 다른 API의 이메일 파생 표시명은 범위 밖 유지.
- **Home 이슈 단위 저장 + 댓글/Opinion Map 연결**: Home 카드에서 저장/해제, 댓글·의견 지도 어포던스가 각 화면으로 이동(이슈 첫 기사 컨텍스트). 기사 없는 이슈는 명시적 비활성.
- **저장 상태 세션 공유·동시성**: `home::SavedState`(authoritative snapshot + per-issue pending override)와 `spawn_issue_save` 공유 헬퍼, 세션당 1회 로드(`home_feed::connect`)로 Home/Explore/Saved/Briefing이 같은 집합을 사용. 계정 전환 시 무효화로 이전 계정 개인 저장 노출을 제거하고, 겹치는 요청·실패 rollback을 권위 상태 기준으로 정리 — `9a2bb6a`.
- **Explore 저장 연결 + 분야 필터 행(15:1522)**: 검색 결과 카드에 이슈 단위 저장 배선, `category_filter_label` + 기존 `home_context.category`/HomeOverlay 재사용 필터 행.
- **시트 헤더 통일(10:260)**: 공유 `.prism-sheet-*` 클래스로 댓글 계열 시트와 브리핑 출처 시트에 핸들 + 44px 닫기 적용.
- **데이터 손실 수정**: 생각 편집 BottomNav 이탈 가드(`draft_guard_screen`), 저장 후 남는 이탈 다이얼로그 제거(`leave_prompt_destination`), 반응 토글 가드·생각 편집 입력 검증 — `41d889a`, `9a2bb6a`.
- **terms.rs all-targets clippy 해결**(동작 불변) → `cargo clippy --workspace --all-targets -- -D warnings` clean.
- **CSS 데드 룰 정리**: 사용처 0건 재감사 후 `.chips`(3규칙)·`.pill-button`·`.briefing-head`·`.briefing-header h1`·`.sources-updates` 제거.

### Blockers

- 없음(원격 배포·기기 검증은 금지·미실행).

### Notes

- 검증: `cargo test -p prism-ui` 73, wasm clippy 및 `--workspace --all-targets` clippy clean, `trunk build` success, `python3 -m unittest` 92, `git diff --check` 0, prism-api `vitest` 114 + `tsc --noEmit` 0.
- `.agents` dirty 기존 내용(0.1.6 TestFlight 항목)은 보존.
- Settings 잔여(IA25 추천 설정·IA27 계정 관리·공지사항)는 정책 확인이 필요해 보류.
- **보안 재리뷰 갭(기존, 신규 도입 아님)**: 댓글 작성자·프로필 통계의 표시명이 `nicknameFromEmail`(이메일 localpart)에서 파생된다. 차단 목록은 비식별 중립 라벨로 수정했으나, 댓글/프로필의 표시 정체성 계약은 제품 결정 사항이라 **임의 변경하지 않고 갭으로 기록**한다.
- 저장 상태 소유권 재설계: 요청별 소유를 per-issue override로 한정하고 `authoritative`는 full load만 소유 → 응답 순서 가정 없이 역순/동시 GET/변이/세션 케이스를 결정적 테스트로 고정.
- 시트 라이프사이클 공유(`screens/sheets.rs::SheetShell`): 댓글 계열 시트에 opener 캡처·body 잠금·닫기 포커스·Escape·unmount 복원을 적용.

### Next

- Settings IA25/IA27 정책 확정 후 구현, 공지사항 콘텐츠 소스 결정.
- Briefing 저장/해제의 `HomeState.saved` 전파 여부 결정.
- 기기/시뮬레이터 수용 및 실브라우저 E2E.

## 2026-10-30 — 0.1.6 TestFlight 업로드 시도

### Completed

- 기존 `prism_iOS.xcarchive`의 앱 버전/빌드 번호가 0.1.6이고 bundle ID가 `com.norangtongdal.prism`임을 확인했다. 저장소는 `feat/activity`에서 clean이었고 `tauri.conf.json` 버전도 0.1.6이었다.
- `codesign --verify --deep --strict`에서 archive 앱이 valid on disk 및 designated requirement 만족으로 확인됐다.
- 승인된 `xcodebuild -exportArchive` 업로드 시도는 `** EXPORT FAILED **`로 종료됐다. 정확한 오류: `App Store Connect access for “SVRJUE76G4” is required. Ensure that your Apple Account usernames and passwords are correct in Accounts settings.` `Upload succeeded`는 보고되지 않았다.

### Blockers

- Xcode 계정의 App Store Connect 접근/인증 오류로 업로드가 차단됐다. 재시도는 계정 접근 문제가 해결된 후 가능하다. ASC 처리, Export Compliance, TestFlight 사용 가능 여부는 모두 미확인이다.

### Notes

- 버전/빌드 번호, archive, 저장소 ExportOptions 파일은 변경하지 않았다. 임시 업로드 설정과 export 산출물은 `/private/var/folders/dc/jl2vnvjx7wg294hnm6lfxj7c0000gn/T/opencode/prism-0.1.6-upload`에 두었다.

### Next

- Xcode Accounts에서 Team `SVRJUE76G4`의 App Store Connect 접근을 복구한 뒤 동일한 0.1.6 archive를 업로드하고, ASC 처리/준수/TestFlight 상태를 별도로 확인한다.

## 2026-10-30 — ASC export 재시도도 동일 차단: 인증서 미설치·계정 세션 없음 (NEEDS_INPUT 유지)

### Completed

- 사용자의 "설치 완료·재시도 승인"에 따라 export를 재시도했다(원실행 보존, 기존 실패 파일 미덮어쓰기): **exit=70 — 동일 bounded error 2건 지속** (`error: exportArchive No Accounts` 2행 / `error: exportArchive No signing certificate "iOS Distribution" found` 5행). 증거: `ios_020_export_retry2.{stdout,stderr,exit}.*`.
- 사전 검증(read-only, 비밀 추출 없음): `security find-identity` — **login·System 양쪽 keychain 모두 Apple Distribution identity 0개**(Apple Development 2개뿐), provisioning profiles 디렉터리도 비어 있음. 즉 인증서 생성이 이 머신의 개인키와 함께 이루어지지 않았거나 다른 keychain/계정에 설치되었다. 직전 실패의 두 오류 라인(2행 No Accounts / 5행 인증서)도 원본에서 확정. 증거: `ios_020_export_retry2_identities.txt`.
- 업로드는 실행하지 않았다(export 실패로 도달 불가 — 원격 변이 0 유지).

### Blockers

- **NEEDS_INPUT(경계 명확화)**: ① Xcode 계정 세션 부재 — Xcode GUI에서 Settings → Accounts → ASC 권한 있는 Apple ID 로그인 필요; ② Apple Distribution 인증서+개인키 부재 — 반드시 **Xcode의 Manage Certificates에서 + Apple Distribution 생성**(ASC 웹에서 이 머신 CSR 없이 생성하면 개인키가 이 머신에 없어 identity가 안 잡힘 — 이번 실패의 유력 원인). ①② 완료 후 재시도 승인 → export 재시도 → IPA 검증 → 1회 업로드.

### Notes

- export 시도는 로컬 연산; 재시도도 파라미터 동일한 새 시도로 기록. upload 1회 원칙·원실행 보존 유지.

## 2026-10-30 — 복귀 draft 복원 수정과 0.2.0 재아카이브 (업로드 HOLD 유지)

### Completed

- 사용자 승인(export+1회 upload)으로 ASC export를 시도했다: `xcodebuild -exportArchive`(method app-store-connect, destination export, teamID SVRJUE76G4, -allowProvisioningUpdates) → **exit=70 EXPORT FAILED — `No signing certificate "iOS Distribution" found`**. keychain read-only 확인(비밀값 추출 없음): codesigning identity가 **Apple Development 2개뿐** — Distribution 인증서(개인키)가 없어 **기존 Xcode 인증만으로는 ASC export/upload 불가**. 원실행 증거 보존: `ios_020_export_ipa.{stdout,stderr,exit}.*`, `ios_020_keychain_identities.txt`. 업로드는 실행하지 않았다(원격 변이 0).
- 부모 요구의 **엔드포인트 컴파일 구성 증거 체인 완성**: archive 커맨드는 `env -u PRISM_API_URL`(기록) → `option_env!` 폴백으로 운영 base 선택; prod-config 재빌드가 archive 시점 해시 `f6ccef59`를 그대로 재현(빌드 결정론 확증); **prod-config wasm에는 `prism.bdev.io`만 존재하고 local URL은 컴파일러 상시접힘으로 부재**, local-config wasm은 정반대 — 해시도 상이. 증거: `ios_020_endpoint_compile_evidence.txt`, `ios_020_endpoint_{prod_rebuild,local}_hash.txt`, `ios_020_endpoint_dist_prod_hash.txt`, prod wasm 보존 사본. 한계: archive 임베드는 압축 저장이라 바이트 직접 추출 불가 — 커맨드 기록+의미론+결정론 체인으로 증명.
- version 최종 검증 통합: 5소스 전부 0.2.0 + 최종 archive plist 0.2.0/0.2.0/compliance false(`ios_020_final_version_check.txt`) — 재bump/임의 0.2.1 없음.

### Blockers

- **NEEDS_INPUT — Apple Distribution 인증서(개인키 포함, Team SVRJUE76G4) 부재**: 사용자 조치 필요 — Xcode → Settings → Accounts → 해당 Apple ID → Manage Certificates → + Apple Distribution 생성(또는 ASC 웹 CSR 후 설치). 승인되면 동일 커맨드로 export 재시도(새 원실행 파일) → IPA 검증(Distribution 서명/0.2.0/compliance) → `destination=upload`로 1회 업로드.

### Notes

- 업로드 성공 ≠ processing 완료 ≠ TestFlight 제공 — 단계별로 구분 기록. ASC 처리 상태는 이 세션에서 read-only 조회 불가(인증 미승인).
- export 시도는 로컬 연산(원격 변이 아님) — 실패 후 재시도는 파라미터 변경된 새 시도로 문서화; upload 1회 원칙은 유지.
- `/sync-decisions` 실행 불가 환경(커맨드 미노출) — 다음 세션 동기화 대기.

### Next

- 인증서 승인 수신 → export/IPA 검증 → 1회 업로드 → 업로드/processing/TestFlight 구분 보고.

## 2026-10-30 — 복귀 draft 복원 수정과 0.2.0 재아카이브 (업로드 HOLD 유지)

### Completed

- 최종 리뷰(6b9921f) 잔여 no-ship 해소: Saved→Search 복귀 시 committed query가 유지되지만 마운트 draft가 빈 문자열이라 classify(Typing)가 결과를 가렸다. 발원 수정: 마운트 초기 draft를 committed query에서 복원(`query.get_untracked()`, 양 cfg 분기) — 디버그 fixture 우선순위 유지, typing 중 미제출 draft 격리와 clear/cancel은 기존 그대로, 첫 진입은 committed가 비어 있어 기존과 동일. 커밋 `4913383`.
- 브라우저 하니스 18/18(`evidence/verify_dispose_and_aba.*`): A 첫 진입 빈 검색(요청 0+Initial 뷰), B **재제출 없이** Search→Saved→Search 복귀 20행 렌더+input 동일성('검색 경계')+복귀 전 지연 응답 폐기+신귝 load-more 가용, C same-key ABA 지연 폐기+실API 병합 23, D 복귀 후 load-more 실패(목록 보존+인라인 경고+스냅샷 복원)→API 복구 후 재시도 23. 전체 스윙: category-only 5/5, filter-pages 6/6, stale-ownership 8/8, loop-fix 16/16.
- 검사 통과 후 **수정 HEAD 4913383에서 운영 엔드포인트 iOS archive 재생성(원실행 1회, exit=0)**: `src-tauri/gen/apple/build/prism_iOS.xcarchive` — 증거 `ios_020_head_fixed_archive.{stdout,stderr,exit}.*`, 코드서명(Apple Development 9J34UESP87/Team SVRJUE76G4, verify-deep Designated Requirement 충족) `ios_020_head_fixed_codesign_*`, 버전 0.2.0/0.2.0+ITSAppUsesNonExemptEncryption=false `ios_020_head_fixed_plist.txt`, 운영 엔드포인트 문자열 확인 `ios_020_head_fixed_endpoint_prod.txt`, 프론트엔드 `prism-ui-f6ccef59e1d85481_bg.wasm`(HEAD 빌드, wasm-opt absent) `ios_020_head_fixed_frontend_hash.txt`, 소스 HEAD 기록 `ios_020_head_fixed_source_head.txt`.
- **archive 상태**: 이전 archive 3건(0aa5161·dfa8634 트리와 그 이전)은 모두 obsolete(업로드 금지). **현행 유효 archive = 4913383 트리 산출물** — 부모 final review/검증 전 export/upload HOLD 유지. git push/태그/원격 병합/운영 DB/secret 없음. API Worker 배포는 API child 담당.

### Blockers

- 부모 final review/export-upload 게이트 대기. ASC 상태 조회 불가(인증 미승인) — 업로드 시점 (0.2.0, 0.2.0) 중복 여부는 기록 근거 기반.

### Notes — 0.2.0 알려진 갭 (과장 금지)

- Figma MCP 도구 부재 미대조 항목(saved-list IssuePost/IA20/IA21/시트 헤더/필터 행), 톤체크 플래그 경로 미검증, 미연결 기사 댓글 작성자 공백·parent_id 드롭(API 셰이프 한계), TODO `/ticket` 연동 대기, 검색 필터 행(15:1522) 미구현 — **0.2.0은 전체 완성이 아닌 체크포인트**.

## 2026-10-30 — 독립 리뷰 no-ship 2건 재현·수정: 카테고리 전용 검색과 폐기 화면 패닉 (로컬 전용)

### Completed

- **재현 우선, 추정 금지** 원칙으로 두 청구를 실측했다(`evidence/probe_category_and_dispose.*`). (A) 카테고리 전용: 홈 분야 선택→검색에서 page-1 fetch는 발화(`category=사회&q=&offset=0`)했지만 UI는 Initial(최근 검색어) 뷰 유지 — `cards=0, resultCount=0` 실측. 원인: state memo가 `has_category=false` 하드코딩 — classify의 기존 계약 테스트(`classify("","",true,…)`가 Initial을 건너뜀)가 원본 의결을 증명해 memo를 실제 값으로 수정. (B) 폐기 신호: route-hold로 unmount 후 지연 완료를 재현 — `panicked at reactive_graph traits.rs:361 (explore.rs disposed 접근)` + `PAGEERROR: unreachable` 콘솔 실측, ABA(같은 키 지연)에선 **이후 검색 내비게이션이 무반응**(사용자 가시 결함, 추정 아님).
- **발원 수정(35936eb)**: (1) memo에 실제 `!category.get().is_empty()` 전달, (2) load-more 가드를 부모 page-1 조건과 단일화(`has_active_search_key(query, filter)` — 카테고리 전용도 페이징, load-more term은 원시 committed query로 page-1 키와 동일), (3) 소유권 기준을 부모 수명 `request_epoch`(search_epoch prop)으로 교체하고 완료의 await 직후 첫 읽기를 부모 소유 `screen` 신호로 — **폐기 신호 접근이 구조적으로 불가능**해짐(leave는 screen 변경 또는 epoch bump 둘 중 하나로 감지).
- 회귀: 단위 — `has_active_search_key` 카테고리 전용 커버, stale/ownership 전표 갱신(cargo **54**), unittest **92**, clippy 기존 terms.rs 1건만 보존. 실브라우저 — 카테고리 전용 전체 페이징 20→40→52(마지막 이슈) 5/5(`verify_category_only_search.*`), dispose/ABA 13/13(패닉 0·ABA 폐기·신귝 화면 실API 병합, `verify_dispose_and_aba.*`), 기존 스윕 filter-pages 6/6·stale-ownership 8/8·loop-fix 16/16 전부 재통과.
- **ABA 분류**: Saved 탭 경로(쿼리 보존)의 same-key 지연 응답은 **실제 위험(수정 전 패닉+무반응 재현)**; Home 탭 경로는 BottomNav가 query를 리셋하는 **설계 동작**(키 자체가 소멸)으로 구분 — `if target == Screen::Home { query.set(String::new()) }`.
- 검색어 쿼리 리셋 조사 중 발생한 환경 사고도 기록: 운영 엔드포인트로 빌드한 dist가 trunk serve에 재서빙되어 로그인이 운영 API로 향한 적 있음(401, 오염 없음) — dist 재빌드 후 복구. **이전 archive 2건(0aa5161·dfa8634 트리)은 본 수정 이전 산출물로 obsolete — 업로드 금지, 게이트 통과 후 수정 HEAD 재아카이브 필수.**

### Blockers

- 업로드 HOLD 유지(부모 검증 게이트). 독립 재리뷰(ses_e782f00…) 진행 중 — 결과 대기.

## 2026-10-29 — 독립 리뷰 no-ship 수정: 검색 경로 단일 발원+소유권 게이트, 업로드 HOLD 유지

### Completed

- 부모 독립 리뷰 no-ship 2건을 근원 계층에서 수정했다(0f73976). (1) **경로 발원 단일화**: app.rs 페이지-1은 category&q&sort&offset=0, api::search_articles는 q&offset만 보내 필터링된 검색의 다음 페이지가 무필터로 병합될 수 있었다 — `api::articles_search_path(filter, term, order, offset)` 공용 순수 빌더를 발원으로 두고 페이지-1과 load-more가 모두 `api::search_articles(filter, term, order, offset)` 하나를 호출한다(퍼센트 인코더를 home_feed에서 api로 이동해 네이티브 테스트 가능). (2) **소유권 게이트**: stale completion이 `loading_more=false`로 새 load-more의 소유 상태를 내려 더블클릭 창과 페이지 스킵을 열 수 있었다 — 리셋 Effect가 generation을 bump하고, 완료는 `classify_load_more_completion(run, generation, key, LoadMoreContext)` 단일 분류기로 소유권+문맥을 판정해 **Discard 시 아무것도 쓰지 않는다(spinner 포함)**.
- 회귀: 단위 테스트 — 빌더 출력, 페이지-1/페이지-2가 offset 외 동일, 소유권+문맥 판정 전표(cargo 53). 실브라우저 — (A) 카테고리 필터 실제 요청: 사회 필터 page-1(offset=0)과 load-more(offset=20) URL이 **offset 외 동일**(category=%EC%82%AC%ED%9A%8C&sort=newest), 병합 결과 22 사회행·경제 0행·마지막 이슈(6/6, `evidence/verify_search_filter_pages.*`, 고유 시드 22 사회+12 경제 추가 전용). (B) 소유권 경합: A load-more 보류→B 쿼리 전환·page-1→B load-more(spinner)→**A 늦게 완료해도 B spinner 유지·버튼 은닉·스테일/경고 0**, 이후 소유자 B 병합 정상(8/8, `evidence/verify_search_stale_ownership.*`, route-hold 방식).
- **릴리스 아티팩트 스모크(wasm-opt off)**: trunk --release(dist, 로컬 엔드포인트 임베드)를 정적 서빙해 실브라우저에서 부팅→로그인→홈 피드→검색 20행→load-more 병합(23)→댓글 화면까지 7/7 PASS, pageerror 0(`evidence/verify_release_smoke.*`, `release_dist_smoke_build.*`, release-smoke-final.png) — dev-only 검증 한계 해소.
- 업로드 HOLD 기록: **현재 `prism_iOS.xcarchive`는 0aa5161 트리(이번 수정 이전)산출물로 업로드 금지**. 부모 검증 게이트 통과 후 **수정 HEAD(현 0f73976 이후)로 새 archive 필수** — 동일 커맨드·원실행 보존 원칙. 스모크 빌드와 archive의 유일한 차이는 임베드된 엔드포인트 상수(스모크=로컬, archive=운영 https)다.

### Blockers

- 업로드는 부모 검증 게이트 대기(원실행 보존·재실행 금지 원칙 동일 적용). ASC 조회 불가(인증 미승인)는 기존대로.

## 2026-10-29 — 0.2.0 릴리스 체크포인트: 버전 bump·전체 체크·iOS archive (업로드는 게이트 대기)

### Completed

- 사용자 지시 "이쯤에서 한번 0.2.0 으로 빌드하고 배포까지 진행해줘야돼"(대상: iOS와 API Worker) — 앱 측 0.2.0 릴리스 체크포인트 수행. 신규 기능 확장 중단, 진행 중 major 수정(댓글 양 분기 47c213a/fa24b49·검색 루프+stale 54b5dc9/4904855)만 완료 후 릴리스 준비.
- 버전 bump(0.1.6→0.2.0, fdfb49d 컨벤션 동일 5파일): `Cargo.toml`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/gen/apple/project.yml`(CFBundleShortVersionString+CFBundleVersion), `src-tauri/gen/apple/prism_iOS/Info.plist`(동일 2키) — e956f85. 일관성 검증: 5파일 7키 전부 0.2.0, 잔여 0.1.6 없음. ASC 빌드 번호 중복 회피: 과거 업로드(0.1.1~0.1.6, PROGRESS 기록)는 빌드번호==마케팅버전 관례이므로 (0.2.0, 0.2.0) 쌍은 신규 — ASC 상태 자체는 인증 없이 조회 불가(secret_exec 미승인)라 기록 근거 기반 추정으로 보고.
- 릴리스 체크: unittest 91, `cargo test --workspace` 50, clippy(기존 terms.rs:58 1건만), wasm check, `git diff --check` 전부 통과.
- **wasm-opt 빌드 결함과 우회(cb3e5fb)**: release 프론트엔드 빌드가 trunk wasm-opt 단계에서 실패 — rustc 1.99.1(2026-10-13)의 memory.copy 출력을 binaryen이 검증 거부(123/124/126/133 전부 "error validating input"; 0.1.6 이후 도구체인/출력 변화). rustc 다운그레이드는 코드 요구 버전 미달로 불가. `index.html`의 `data-wasm-opt="z"`→`"0"`으로 wasm-opt 단계 비활성 — 출하 wasm은 최적화되지 않은 rustc release 출력(브라우저 검증은 dev와 동일, 크기만 증가, 동작 동일). binaryen이 현 도구체인 출력을 수용하면 재검토. 1차 archive 실패 증거 보존: `evidence/ios_020_archive.{stdout,stderr,exit}.*`.
- **iOS archive 성공(원 실행 1회, stdout/stderr/exit 원본 보존)**: `cargo tauri ios build --ci --archive-only --export-method app-store-connect` exit=0 — `src-tauri/gen/apple/build/prism_iOS.xcarchive` 생성. 증거: `evidence/ios_020_archive_attempt2.{stdout,stderr,exit}.*`. 코드서명(read-only): `Apple Development: Dogyun Kim (9J34UESP87)`, TeamIdentifier `SVRJUE76G4`, `codesign --verify --deep` = valid on disk + Designated Requirement 충족(`evidence/ios_020_codesign_dv.txt`, `ios_020_codesign_verify.txt`). 아카이브 Info.plist: CFBundleShortVersionString=0.2.0, CFBundleVersion=0.2.0, ITSAppUsesNonExemptEncryption=false 유지(`evidence/ios_020_plist_versions.txt`). 서명 Authority는 Apple Development — App Store export 단계(`xcodebuild -exportArchive`)에서 Apple Distribution으로 재서명되는 기존 0.1.2 플로우와 동일하며 export는 부모 게이트 이후.
- **업로드 게이트 유지**: 사용자가 업로드를 승인했으나 부모 검증 게이트 전까지 업로드/export·원격 변이 없음. git push/태그 push/원격 병합/운영 DB 없음. API Worker 배포는 API child 담당(파일 겹침 없음).

### Blockers

- ASC 빌드 번호/처리 상태의 read-only 조회는 인증 필요(secret_exec 미승인) — 불가 능력 보고. 업로드 시점에 (0.2.0, 0.2.0)이 거부되면 빌드번호 상향이 후속 결정.

### Notes — 0.2.0 알려진 갭 (과장 금지)

- Figma MCP 도구 부재로 미대조: saved-list IssuePost 교체, IA20/IA21, 시트 핸들/헤더, 검색 필터 행.
- 톤체크 플래그 경로 미검증(로컬 워커에 OPENROUTER_API_KEY 없음 — 이번 실측도 비플래그 경로만).
- 미연결 기사 댓글의 작성자 공백·parent_id 드롭은 API 레코드 셰이프 한계(prism-api 과제 후보, DEC-017 기록).
- TODO의 High Priority 항목(독립 재검토·develop 병합·나머지 Figma 항목)은 0.2.0에 미포함 — 전체 완성이 아님.

### Next

- 부모 검증 게이트 통과 후: Apple Distribution export/upload(원 실행 증거 보존 원칙 동일), develop fast-forward-only 병합은 별도 승인 절차 유지.

## 2026-10-29 — 검색 load-more stale 응답 차단(독립 리뷰 결함 수정) (로컬 전용)

### Completed

- 독립 리뷰 결함: load-more가 query/목록 길이만 비교해 category/sort 변경 후 동일 길이의 새 목록에 이전 조건의 지연 응답이 병합될 수 있고, 실패 경로도 새 요청이 소유한 상태를 되돌릴 수 있었다. 수정: 클릭 시 전체 요청 키(`LoadMoreKey` = term+filter+sort+refresh+offset)를 캡처하고 완료 시 성공/실패 **양쪽 적용 전** `load_more_is_stale` 단일 게이트로 판정 — 불일치 시 목록·스냅샷·경고 어디도 건드리지 않고 폐기(DEC-016 가드 원칙의 load-more 방향 적용).
- 결정론 회귀: 순수 함수 단위 테스트가 모든 키 구성요소(query/category/sort/refresh/목록 교체)를 고정 — cargo test 50(+1).
- 브라우저 증거(route hold 방식 — 응답 착지 시점 완전 제어, 타이밍 경쟁 없음): S1 카테고리 전환 후 동일 20행 페이지에 캔버스 스테일 응답 폐기(20행, 캔버스 행 부재), S2 스테일 실패 무해(경고·오염 없음), S3 대조군 — 문맥 불변 시 병합 유지(23행, 캔버스 행 포함). 11/11 PASS(`evidence/verify_search_stale_guard.{py,stdout.txt}`, stale-s*.png).
- 로컬 커밋(`54b5dc9`). push/병합/배포 없음.

### Next

- 0.2.0 릴리스 체크포인트: 버전 정합성(Cargo/tauri/iOS marketing·build), 전체 체크, iOS release archive/codesign 증거 — 업로드는 부모 검증 게이트 후.

## 2026-10-29 — 댓글 POST 양 분기(연결/미연결)·reply 경로 근원 수정과 실측 (로컬 전용)

### Completed

- 사용자 지시(최우선): "이슈 연결/미연결 기사 모두의 POST 응답과 reply 경로를 정확하게 처리하고 각각 고유 데이터로 실측·영구 테스트, 과대 문서 정정" — router.ts:125-166 근거로 수행했다. 상태 확인에서 **로컬 D1의 기사 45건 전부 `issue_articles` 미연결**임을 확인해, 지금까지의 실측(12/12, 8/8)이 미연결 분기(200+Items)만 통과했고 연결 분기(201+단일)는 전혀 검증되지 않았음을 확정했다.
- 근원 수정 2건: (1) `api.rs`에 `CommentPostOutcome{Refreshed, Created}` 도입 — 응답 본문에 `items` 키 존재로 분기를 분류하고 양쪽 모두 전체 타입 역직렬화로 검증(`parse_comment_post` 순수 함수). 호출부(comments.rs 루트/답글)는 양 분기를 성공으로 명시 매치하고 목록 권위는 기존 GET 재조희를 유지. (2) **`types.rs`의 `Comment.author_id`에서 `alias = "user_id"` 제거** — API의 `toComment`는 `user_id`와 `author_id`를 **둘 다** 보내므로 serde alias가 동일 필드 중복으로 전체 응답을 거부했다. 이 결함은 연결 기사의 **GET 목록 파싱도 함께 깨고 있었다**(새 캡처 테스트가 발견).
- 영구 테스트: 미연결 분기(263e6fd 캡처 재사용) + 연결 분기(toComment 셰이프 캡처, parent_id/user_id+author_id 병존 포함) 회귀 2건 — cargo test 49(+1). 기존 테스트명도 분기 범위를 정확히 하도록 갱신(`..._unlinked_branch_...`).
- 고유 데이터 실측(추가 전용 시드, 기존 데이터 보존): 미연결 기사 46·연결 기사 47(신규 이슈 1)을 추가하고 실브라우저 4/4 PASS — 미연결 루트/답글 게시 오류 없음+렌더, **연결 루트/답글 게시 오류 없음+렌더(수정 전이면 파싱 실패+재시도 버튼)**, POST 1회씩(중복 없음). DB 확증: 연결 답글 `parent_id=루트 id`, `issue_id=1` 영속 — 서버 측 네스팅 정상; 미연결 답글은 `parent_id NULL`(recordRoute가 parent_id를 저장하지 않는 API 계약)로 루트 기록 — 앱은 재조회 목록을 그대로 렌더해 오류를 만들지 않았다. 증거: `evidence/verify_comment_branches.{py,stdout.txt}`, 스크린샷 branch-*.png.
- 과대 문서 정정: 위 263e6fd 범위 정정 2건 + `api.rs` post_comment 주석의 "The API answers with the refreshed comment list" 단일 계약 서술을 양 분기 문서로 교체. DEC-017 신설.

### Blockers

- 기존 유지: Figma MCP 부재, 톤체크 플래그 경로 미검증(로컬 워커 키 없음 — 이번 실측도 톤체크는 비플래그 경로만 통과), TODO `/ticket` 연동 대기.

### Notes

- API 측 관찰(앱 수정 대상 아님, prism-api 과제 후보): 미연결 기사의 comments GET/POST 응답이 최소 레코드 셰이프(id, article_id, body, created_at, title — 작성자/답글/반응 필드 없음)라 댓글 UI 작성자 표시가 비고 있고 parent_id가 드롭된다. 기록만 남긴다.
- 시드 추가: 기사 2건 + 이슈 1건 + issue_articles 1행(로컬 전용, 기존 45건·댓글 보존).

### Next

- 검색 load-more의 stale 응답 차단(독립 리뷰 결함: explore.rs load-more가 query/목록 길이만 비교 — category/sort 변경 후 새 목록에 이전 조건의 지연 응답 병합 가능) — 성공/실패 양쪽 차단, 결정론 회귀, 브라우저 증거.

## 2026-10-29 — 검색 GET 루프 근원 규명·수정과 offset load-more 복원 (로컬 전용)

### Completed

- 격리 재현 워크트리(`search-loop-repro`, 2b6b079)에서 네트워크+signal 인과를 실측으로 확정했다: 루프 writer는 app.rs 전역 Effect(호출 위치 마커 `src=app` 396/396, ~8ms 간격, offset=0 고정), explore 로컬 fetch는 무관(E=3/F=1), Explore 재생성 없음(B=1), home 가드 경로는 2초 0 fetch. 메커니즘: Effect가 추적하는 `offset`을 자기 완료가 `accept_page`로 동일값 write하면 Leptos 0.8이 통지해 재발화 — 추적 deps 6종 전부 불변인데 400회 재실행된 A-line 에코로 입증(이전 보고의 추정 원인들은 배제됨).
- 근원 수정: app.rs Effect에서 offset 추적/쓰기 채널 제거(page-1 전용, offset=0 고정) + `SearchKey`/`should_refetch` 요청 키 가드(home_feed::connect 패턴 준용) + 죽은 `offset`/`previous_feed` 신호 제거. explore.rs는 이중 writer였던 로컬 page-1 fetch를 삭제하고 오프셋 load-more를 로컬 소유로 복원했다: 클릭 스냅샷→실패 시 복원(페이지 스킵 방지), 부모 page-1 재요청마다 로컬 리셋, 실패 인라인 경고는 home `cursor_error` 패턴 재사용, fixture는 API 도달 차단. b3bba0d 잔여 디버그 콘솔 로그 제거.
- 영구 테스트: `should_refetch` 동일 키 불재요청 회귀(cargo test 46→48), unittest 구조 핀을 새 아키텍처로 갱신(부모 Effect offset-free+가드, explore load-more+스냅샷 복원) — unittest 91/91, wasm check/clippy 신규 경고 없음(기존 terms.rs:58 1건만 유지).
- 실브라우저 회귀 16/16 PASS(증거: `evidence/verify_search_loop_fix.{py,stdout.txt}`): 유휴 3초 0 fetch(수정 전 ~140 req/s), 세션 총 4 fetch, load-more 20→23(offset=20 1회)+마지막 이슈입니다+버튼 소멸, 중복 제출 0회, 쿼리 변경 1회, load-more 실패 시 목록 보존+경고+API 복구 후 재시도 성공, page-1 실패 ErrorState+다시 시도 회복.
- 로컬 커밋만 수행. push/병합/배포 없음. 원격 D1/운영 변경 없음(로컬 합성 시드 23건 그대로 사용).

### Blockers

- 기존 유지: Figma MCP 도구 부재(saved-list IssuePost/IA20/IA21/시트 헤더/필터 행 대조 불가), 톤체크 플래그 경로 미검증(로컬 워커 키 없음), 신규 TODO `/ticket` 연동 대기.

### Notes

- 미해명 소소 항목: 공통 fetch URL의 후행 `&`(home/articles 공통 — API 파싱 무해, 원인 미특정, 기록만 남김).
- 재현 워크트리 `search-loop-repro`(2b6b079+계측, 미커밋)는 인과 증거 보존용으로 남긴다.

### Next

- `fix/figma-sheet-shadow` 전체 독립 재검토 → 사용자 승인 후 develop fast-forward-only 병합(기존 계획 유지).

## 2026-10-29 — Figma 충실도 패스 on `fix/figma-sheet-shadow` (로컬 전용)

### Completed

- 사용자 요청 "그림자나 폰트가 너무 단초롭고 조화롭지가 못함"을 Figma 노드 근거 기반 충실도 패스로 진행했다. Foundations `10:268`, Content `10:135`, Controls `8:9`, 브리핑/댓글/지도/온보딩/검색 프레임과 컴포넌트 노드를 대조해 styles/components/comments/opinion-map/home/auth CSS와 briefing·feedback·comments_render 마크업을 수정했다. 스코어: Foundations 텍스트 스케일에 600이 없음을 확인해 전역 버튼/입력/탭 무게를 정렬하고, 이슈 헤더의 미정의 토큰 `--prism-font-heading-20`(상속 16px 렌더 버그)을 `Title/18-Bold` 토큰으로 교체했다.
- 그림자: 브리핑 출처 시트 15%→공유 `--prism-shadow-sheet` 토큰, comments/map/dialog 오버레이를 `--prism-color-bg-overlay`로 정규화, 메뉴 드롭다운을 Floating elevation+16px 반경으로 정렬, 지도 버블 레거시 하드코딩 팔레트 삭제(components.css 베이스가 `4044:490-499` 4상태와 일치).
- 44px 터치 불변량 유지: ReactionChip/ToneFilterChip을 30px 시각 pill + 44px 투명 타깃 구조로 재작업(DEC-014), more-replies/source-link 44px 회복, comments-filter-trigger의 기존 44px 미만 결함 수정.
- 시트 닫기 계약 표준화: briefing 출처 시트가 `home_sheet::lock_body/restore_sheet`(pub(crate) 공개)를 재사용해 opener 캡처·스크롤 잠금·닫기 버튼 포커스·복원을 수행(DEC-015). Escape/내부 클릭 차단/오버레이 닫기 포함.
- 댓글 작성 바(4009:539) 재구성: 필드를 bg/subtle 40px pill(입력에 따라 120px까지 성장, 다중 줄 보존)로, 액션을 생각/전송 44px 타깃+36px 시각 pill 쌍으로 교체하고 상단 보더를 추가했다. suggest/reply/counter/error 흐름 보존.
- 댓글 POST 응답 파싱 근원 결함 수정(실측 중 발견): API의 `POST /v1/articles/:id/comments`는 이슈 미연결 기사에 한해 갱신된 댓글 목록(`{items:[…]}`)을 반환하고, 앱이 단일 `Comment`로 파싱해 **미연결 기사의 게시(메인·답글)가 성공임에도 실패로 보고**되었고, 재시도 버튼이 중복 게시를 낳았다(로컬 D1에 동일 댓글 4건 확인). `post_comment`를 `Items<Comment>` 파싱으로 수정(263e6fd) — 수정 후 실측: 게시 시 오류 부재 + 댓글 즉시 렌더. **범위 정정(2026-10-29 이후): 이 수정과 그 실측은 이슈 미연결 분기만 다룬다 — 당시 로컬 D1의 모든 기사가 미연결이라 연결 분기는 검증 대상에 없었다.**
- 댓글 POST 응답 계약 상충을 고유 식별자 실측으로 해소: 독립 리뷰 간 "단일 comment vs 목록" 상충 — 실측 당시 도달한 미연결 분기는 **200 + `{items:[갱신 목록]}`**(recordRoute, router.ts:245-253)이고, `issue_articles`로 연결된 기사는 **201 + 단일 comment**(createComment, adapters/comments.ts:115)를 반환한다. **과대 서술 정정: "앱 파싱 수정(263e6fd)이 실호 엔드포인트 기준으로 옳음"은 연결 분기까지 확정한 것으로 읽혀서는 안 된다 — 32c37f2의 캡처 응답도 미연결 분기 고정이었다.** 양 분기는 같은 앱 엔드포인트(router.ts:125-166)의 연결 여부 분기이며, 연결 분기는 2026-10-29 분기 실측(아래)까지 파싱 결함 상태로 남아 있었다.
- 답글 재시도 계약 대칭 구현(재검토 지적): reply Composer에 `retryable`/`on_retry`가 없어 답글 실패 시 재시도가 불가했다 — `reply_retryable` 신호 추가, 실패 시 재시도 버튼, 재시도가 답글 제출을 재실행(6a820d1).
- 검색(Explore) 라이브 fetch 구현: GET `/v1/articles?q=&offset=`(기존 공용 pagination 모듈, PAGE_SIZE 20/상한 1000)을 연결해 라이브 검색이 결과를 렌더하도록 했다 — offset load-more 와이어링은 무한 재렌더/GET 루프를 재현하여 UI를 안전 상태(1페이지)로 되돌렸고 근원 규명을 TODO로 남겼다.
- 활동 타이틀(IA19 `31:2863`)을 `Title/20-Bold`로 수정(`.activity h1`) — 이전 TODO의 "타이틀 미렌더"는 saved.rs에 h1이 존재해 크기 문제로 정정했다.
- 검증: unittest 91/91, cargo test 46, wasm check 통과. playwright(시스템 Chrome) 실브라우저 검증: 시트 계약 11/11+확장 14/14(반복 open/unmount 6사이클 포함), 톤 칩 geometry 7/7, 다이얼로그 실렌더 5/5, 작성 바 14/14, 작성 버튼 타깃 7/7, 자동 성장 6/6, 검색 페이지네이션, **라이브 댓글 플로우 12/12(고유 body로 이번 실행 직접 증명)**, **답글 플로우 8/8(성공/실패/재시도)** — raw stdout/exit 코드를 `/Users/hacker/.local/state/opencode/worktrees/evidence/`에 저장. `cargo clippy --all-targets`는 기존 경고 1건(`src/screens/terms.rs:58:1` items after a test module)만 보고.
- 로컬 커밋(`3caa9ea`…`26aa51b`)을 `fix/figma-sheet-shadow` 브랜치에 쌓았다. push/병합/배포 없음. 부모 .agents 문서는 교차 프로젝트 내용이 없어 수정하지 않았다.
- 로컬 격리 검증 데이터: 합성 시드(0006 legacy 패턴 준용, 로컬 전용 — 이슈 9001+샘플 기사 6건)와 테스트 계정으로 전 경로를 검증했다. 파싱 결함 수정 전의 재시도로 로컬 D1에 동일 댓글 4건 중복 존재 — 정리 방법은 prism-api `.wrangler/state/v3/d1` 삭제(로컬 전용). 톤 체크 플래그 경로는 로컬 워커에 OPENROUTER_API_KEY가 없어 skip되어 미검증.

### Blockers

- 검색 offset load-more의 무한 재렌더/GET 루프 미규명 — 첫 와이어링을 안전 상태로 되돌렸고, 루프 재현·근원 추적이 필요하다(TODO 참조).
- 톤 체크 플래그 경로 검증은 OPENROUTER_API_KEY 구성이 필요하다(사용자 승인·secret_exec 경로).

### Notes

- 워크트리 위치가 tmp에서 안정 경로로 바뀌었다: `/Users/hacker/.local/state/opencode/worktrees/prism-release/app`. 세션 재시작 때 tmp가 두 번 초기화됐었고, 이후 편집은 즉시 커밋해 보호했다. 증거 스크린샷 일부는 초기화로 유실되어 재생성분만 존재한다.
- 독립 재검토 3회(357d782..4b8b4b3, 598db06, 2f4c043/f533094, 이후 지적)의 블로커를 모두 근원 수정했고, e2e 드라이버는 저장소 stdlib-only 컨벤션 유지를 위해 저장소 외부에 둔다.

### Next

- 독립 재검토(범위 `3caa9ea..26aa51b` + 문서 커밋) 통과 후 사용자 승인을 받아 fast-forward-only 병합을 검토한다. push/원격 작업은 별도 승인이 필요하다.
- 잔여 Figma 범위(저장 목록 IssuePost 교체, IA20/IA21 세부, 시트 핸들/헤더 구조, 데드 룰 정리, `.page label`/`.ai-summary a` 600 근거 확인, lightbulb-filled 재익스포트 요청)는 TODO 참조.

### Notes

- 워크트리 위치가 tmp에서 안정 경로로 바뀌었다: `/Users/hacker/.local/state/opencode/worktrees/prism-release/app`. 세션 재시작 때 tmp가 두 번 초기화됐었고, 이후 편집은 즉시 커밋해 보호했다. 증거 스크린샷 일부는 초기화로 유실되어 재생성분만 존재한다.
- 독립 재검토 3회(357d782..4b8b4b3, 598db06, 2f4c043/f533094, 이후 지적)의 블로커를 모두 근원 수정했고, e2e 드라이버는 저장소 stdlib-only 컨벤션 유지를 위해 저장소 외부에 둔다.

### Next

- 독립 재검토(범위 `3caa9ea..f1c4460` + 문서 커밋) 통과 후 사용자 승인을 받아 fast-forward-only 병합을 검토한다. push/원격 작업은 별도 승인이 필요하다.
- 잔여 Figma 범위(저장 목록 IssuePost 교체 — Figma 도구 재접근 필요, IA20/IA21 세부, 시트 핸들/헤더 구조, 데드 룰 정리, `.page label`/`.ai-summary a` 600 근거 확인, lightbulb-filled 재익스포트 요청)는 TODO 참조.

## 2026-10-29 — Activity, M01, structured Briefing on `feat/activity`

### Completed

- Figma frame/fixture matrix: Activity saved/new-old/empty/guest (`31:2859`, `31:2990`, `31:3088`, `31:3535`), comments/empty (`31:3149`, `31:3323`), private thoughts/empty/read/edit/custom/saving/failure (`31:3384`, `31:3474`, `32:3487`, `32:3555`, `33:3580`, `35:4602`, `35:4678`), and M01 steps/saved/comment overlay (`4031:11131`, `4031:11170`, `4031:11209`, `4031:11248`, `4032:10494`). Debug fixture names remain in `README.md`.
- Connected Activity saved issues, own comments, private thoughts, M01 prompt and structured issue Briefing to live API routes; preserved article clients by using `/v1/me/saved-issues` for Activity. Comment navigation/API failures surface errors; buffer issue lookup distinguishes unavailable vs missing and can retry.
- Briefing save/unsave now calls issue-level mutations and updates from the authoritative Activity list; related Briefing retry re-fetches live issue data. Debug saved-old fixture matches Figma's saved/no-new-story state and retains `activity-unsaved` as a query alias.
- Follow-up review confirmed Q3 `kind:"custom"` is accepted and Q3 create/edit is API-tested; Activity comment edit/delete target `/v1/comments/:id`. The app helper now takes only `comment_id`, eliminating placeholder article ID `0`.
- App API helper regression test pins the comment-ID route. After removing article-ID guards from edit/delete, debug/release WASM checks, 42 Rust tests and plain WASM Clippy pass.
- App verification: debug and release WASM `cargo check`, 42 Rust tests, plain WASM Clippy `-D warnings`, Trunk build, and Python 8 tests passed. `cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings` still flags existing `src/screens/terms.rs` test-module ordering.

### Blockers

- Pixel/device acceptance is pending. No iOS build or device was run.
- Release commit `f240c01` was merged into `feat/activity` as `9fd53f9`; the separate `develop` worktree was not changed. Pixel/device acceptance remains pending.

### Notes

- Customer value: [Assumption] GIST student returning to a course-related issue to find saved items, comments, and private thoughts; [Assumption] noncommercial, incremental payment `$0`, no price anchor; [Risk] time-saving baseline unmeasured. No savings estimate is claimed.
- App/API remain separate git repositories. No push, deploy, remote migration, or remote seed occurred.

### Next

- Commits: Activity `80af4f1`; local release integration `9fd53f9`; comment-ID routing fix `612c8d3`. API-side commits are recorded in sibling `../prism-api/.agents/PROGRESS.md`. No push/deploy; continue with device acceptance only when a target is available.

## 2026-10-28 — Phase 5 Comments completion on `feat/comments-live`

### Completed

- Replaced the comments placeholder with an API-backed Comments tab: issue-resolved list, threaded replies, lightbulb reactions, edit/delete, report/block, profile stats, tone filter/reveal, AI tone/rewrite/SuggestBar, caret insertion, leave guard, and in-memory M01 draft handoff.
- Added all 38 `?prism-frame=` query mappings and the frame→fixture→renderer table in `README.md`; fixture sample data is debug-only.
- App commits on `feat/comments-live`: `8b0517c`, `53afe74`, `828b2ce`, `4137ae3`, `6ea80de`, `d43a2a1`, `f99af90`, `3a7305b`, `a34c4a3`, `6d7788e`, `7b95f53`. API contract/edited timestamp commits are listed in sibling `../prism-api/.agents/PROGRESS.md`.
- Verification on the current feature tree: `cargo check --target wasm32-unknown-unknown`, `cargo clippy --target wasm32-unknown-unknown -- -D warnings`, 44 Rust tests, `trunk build`, and 8 Python tests passed. Local D1 migration `0012_comments_edited_at.sql` was applied; remote migration/deploy was not.

### Blockers

- Remote D1 migrations `0009`–`0012` remain unapplied.
- Unsafe-link allowed-domain policy, accumulated-report auto-hide criteria, and report-result notification behavior are undecided in the Figma/product contract.
- Settings block-list navigation remains deferred. Diverse-opinion groups are an Opinion Map Phase 6 dependency and sort falls back to latest order without groups.
- Pixel-perfect simulator acceptance was not run.

### Notes

- Parent commit `8dfbe8c` had described the earlier placeholder as complete; the parent history is corrected by a later documentation commit without rewriting that commit.

### Next

- Add the documentation commits, run the required feature-branch checks, then fast-forward-only merge to local `develop`; no push or remote migration.

## 2026-10-27 — Phase 2 Figma Home 구현

### Completed

- Figma Home section `4091:13920`의 7개 화면 상태 및 IA05/M02/M03 sheet를 실제 node tree와 인계 메모에 맞춰 구현했다. Notification bell/reward 정책은 미정이므로 live 동작은 inert이고, issue save/comment/opinion-map 액션은 후속 section으로 남겼다.
- API `0009_home_view_cursors.sql`, `GET /v1/home`, authenticated `POST /v1/me/home-view`를 구현했다. 전체 active-generation 이슈 수는 페이지/카테고리와 무관하게 집계하고, interest match인 경우에만 추천 근거를 제공한다. Migration은 local D1에서만 적용했다.
- App Home feed runner에서 회원의 서버 cursor, guest-local cursor, 첫 페이지 성공 후 cursor advance, Figma filters/sheets/states와 debug-only fixtures를 연결했다. Sample copy/counts는 release WASM에서 제외됨을 검사했다.
- App checks: WASM check, Clippy, 39 Rust tests, Trunk build, Python 8 tests 통과. API typecheck 및 8 files/84 tests 통과. `cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings`는 기존 `src/screens/terms.rs` lint 때문에 실패했으나 기본 Clippy command는 통과했다.
- Commits: API `TBD`; App `TBD`; local feature branches fast-forward to each `develop`. No push, remote D1 apply, or Worker deploy.

### Blockers

- Figma memo leaves notification and attendance rewards behavior unspecified; Home does not activate them. Issue-level save target remains undecided because current API saves articles, and comments/opinion-map routes are later sections.
- Screenshot/simulator acceptance is out of scope and still pending.

### Notes

- The 393×852 iPhone Home frame uses final Figma semantic tokens. Debug fixtures are reachable via `?prism-frame=home-*` only in debug builds.

### Next

- Start Search section `4091:13925` as the next independent feature phase; keep the unresolved Home actions inactive until policy is decided.

## 2026-10-27 — 0.1.3 release preparation

### Completed

- Set app package, Tauri config, generated iOS Info.plist and XcodeGen project version/build metadata to `0.1.3`.
- Pre-commit validation passed: `cargo check --target wasm32-unknown-unknown`, `cargo clippy`, `cargo test` (31), `trunk build`, Python tests (8), `cargo check --workspace`, `cargo test --workspace` and `git diff --check`.
- The approved API category migration and Worker deployment are recorded in sibling `../prism-api/.agents/PROGRESS.md`.
- The first archive attempt hit the documented `memory.copy` wasm-opt limitation. For the retry, temporarily added `data-wasm-opt-params="--enable-bulk-memory-opt"` to the Rust link in `index.html`; the archive succeeded and the original file was restored.
- Archive: `src-tauri/gen/apple/build/prism_iOS.xcarchive`; bundle ID `com.norangtongdal.prism`; `CFBundleShortVersionString=0.1.3`, `CFBundleVersion=0.1.3`. `codesign --verify --deep --strict` reported the app valid on disk and satisfying its designated requirement.
- `xcodebuild -exportArchive` completed the App Store Connect upload: `Upload succeeded` / `** EXPORT SUCCEEDED **`. The final upload output said `Uploaded package is processing.`

### Blockers

- App Store Connect processing completion, Export Compliance, and TestFlight availability have not been independently confirmed. Upload acceptance alone does not establish release availability.

### Notes

- App version metadata is aligned at `0.1.3` and pushed. The temporary `index.html` parameter was restored; no persistent source/version change was made for the wasm-opt workaround. API migration/deployment completed separately.

### Next

- Check App Store Connect for 0.1.3 processing completion, Export Compliance, and TestFlight availability; then perform device acceptance before claiming the release is available.

## 2026-10-27 — Phase 2 홈 결정 및 준비

### Completed

- Phase 2 계약을 사용자 문구 그대로 기록했다: 계정별 서버 cursor, 전체 이슈 서버 집계, 성공한 피드 로드 후 cursor 갱신, 관심사 일치 시에만 추천 이유 (DEC-012; parent DEC-010, API DEC-002).
- Release build가 debug-only failure fixture를 참조하지 않도록 `#[cfg(debug_assertions)]`를 fixture 주입부에 적용하고 Release 경고도 제거했다.

### Blockers

- Phase 2 구현은 시작하지 않았다. UI·API·migration 및 계약 테스트가 후속이다.

### Notes

- 원격 D1 및 Worker 배포는 범위 밖이다.

### Next

- `feat/home`에서 Figma 홈 구현, API cursor contract 연동, 게스트 로컬 cursor를 구현하고 오류·성공 경로를 테스트한다.

## 2026-10-27 — Final Figma category contract (category-contract)

### Completed

- Replaced the app category constants and contract test with `정치, 사회, 경제, 국제, 환경, 과학·기술, 교육, 문화` (DEC-010; cross-project parent DEC-009).
- Updated the API source mapping and local D1 migration `0008_figma_categories.sql`: `/tech`→`과학·기술`; `환경`/`교육` stay selectable but unmapped; legacy `IT과학` is converted and `생활`/`스포츠` values/articles are removed where no user FK dependents prevent it.
- Applied migrations through `0008` to local D1 only. Migration tests verify conversion, legacy removal, and atomic failure preserving comments/interests when a retired article has user references.
- API `npm run typecheck`, `npm test` (79), local-only Wrangler migration and post-migration category query passed. App `cargo check`, `cargo clippy`, `cargo test` (26) passed on `feat/category-contract`; commit `cb0e8e2` was fast-forward merged into `develop`, where all five required app checks passed.

### Blockers

- No category-code blocker. `환경` and `교육` remain unmapped to Daum sources; old referenced unsupported articles cause the migration to fail atomically instead of deleting user data. Remote apply is not approved or performed.

### Notes

- The category contract was isolated on matching `feat/category-contract` branches in app and API; API merge commit is `2385d95`, app merge commit is `cb0e8e2`, and parent decision commit `01bc3b7` is separate.

### Next

- Phase 1 is blocked before implementation by the email-only/SSO Figma login controls versus the existing email+password API contract. Resolve that flow before creating `feat/onboarding-auth`.

## 2026-10-27 — Phase 1 start/login frames (feature branch)

### Completed

- Implemented the 13 section `4091:13913` screen states, added the IA01 screen, and routed first-run/returning users through Start. Onboarding copy and its Figma 1/3–3/3 sequence are updated to the final handoff.
- Reused the existing email/password API after an email-first login screen and additional password step; signup uses password → terms → interests. Kakao/Google/Apple buttons display Figma labels and show `준비 중` without making a request.
- Rebuilt the terms and interests surfaces with final Figma copy/layout and the shared primitives. Agreement rows remain research/mock labels already present in the repo; no legal terms are invented. Interests persist through existing GET/PUT endpoints.
- Added debug-only `?prism-frame=` entry points for all 13 Figma frame states plus password-step fixtures; local debug fixtures bypass auth/session/interest network requests. Release WASM build completed and a string check found the fixture route tokens absent.
- Feature commit `386beac` was fast-forward merged into `develop`; follow-up fix `eecb4d7` corrects Figma character aspect ratios and was also fast-forward merged. All five app checks passed on final merged `develop`: wasm check, Clippy, 31 Rust tests, Trunk build, 8 Python tests. Release target check/build passed; a string scan confirms debug fixture tokens are absent from optimized WASM.

### Blockers

- No product/API decision blocker. Actual social sign-in is a user-approved nonfunctional placeholder. Legal-text/detail navigation remains unavailable in Figma/repo; no legal copy was invented. Final visual 393×852 screenshot comparison remains a later phase.

### Notes

- Figma-specified sub-AA combinations remain per user blanket exception DEC-009; known extra disabled-state examples include tertiary `#A9A7B1` on white `2.37:1` / disabled fill `#E6E6E9` `1.91:1`, danger `#E5484D` on white `3.91:1`, and brand `#6478FF` on white `3.70:1`.
- `cargo fmt -- --check` was separately inspected; stable rustfmt cannot honor existing nightly-only repository settings and reports formatting differences in older sources. Only newly added helper files were formatted; no broad repository reformat was applied.

### Next

- Screenshot acceptance for this and remaining sections is scheduled for the final phase. Both feature and develop branches are local; no push was performed.

## 2026-10-27 — Phase 0 shared design foundation

### Completed

- Replaced the superseded Figma reference with final file `tTZI0OhLwdCGmbT7RSi0Si`, recorded the 9 UI sections, and added semantic tokens for Figma colors, Pretendard type sizes/line heights, spacing, radii, and shadows.
- Added reusable button, card, chip, comment/reply/activity, reaction/suggestion, opinion-map bubble, and settings row/toggle Leptos components. The onboarding Primary CTA uses the shared button primitive; other screens remain unchanged.
- Phase 1 on `feat/onboarding-auth`: added Start, final onboarding copy/illustration states, Figma-layout email login and API-backed password step, signup password→terms→interests, Figma SSO buttons with notice-only behavior, terms all-required checkbox state, and interests GET/PUT UI.
- Added all 13 debug-only query fixtures (`?prism-frame=<id>`); release wasm build succeeds and has none of the fixture route tokens in its strings.
- Pre-merge checks passed on the feature branch: wasm check, Clippy, 30 Rust tests, Trunk build, and 8 Python tests. Release check/build also passed.
- The user approved retaining every Figma-specified color combination verbatim (“전부 Figma 그대로 (일괄 예외)”). Known sub-AA examples and blanket policy are recorded in DEC-009.
- Commits `c6161f7`, `ca6eae8`, and `781f8e0` are on `develop` after a fast-forward merge from `feat/design-system`. Final `develop` verification passed: WASM check, Clippy, 26 Rust tests, Trunk build, and 8 Python tests.

### Blockers

- No code blocker. Full 393×852 simulator screenshot comparison remains deferred to the final design acceptance round.

### Notes

- `cargo fmt -- --check` was separately attempted; existing repository-wide formatting differences and stable-rustfmt warnings make it fail. No broad reformat was applied. The separate initial Info.plist commit used `chore(app):` per the user instruction; later work follows repository `type<scope>:` history.

### Next

- The 393×852 iOS simulator visual comparison remains scheduled with the other section acceptance checks. The checkout is `develop`; no remote push was performed.

## 2026-10-27 — 0.1.2 iOS archive 및 App Store Connect 업로드

### Completed

- 기존 0.1.1보다 높은 앱 버전/`CFBundleVersion` 0.1.2를 설정하고 `b3c6088 chore<app>: bump iOS release to 0.1.2`로 커밋했다.
- 기존 `origin/feat/basic`의 `77af374`에서 앱 업로드 기록 `1042e1d`까지 push했다. API `main`도 `d692824..ff747da`로 기존 origin에 push됐다.
- `cargo check --workspace`, `cargo test --workspace` (26 tests), `git diff --check`를 통과했다. `cargo tauri ios build --ci --archive-only --export-method app-store-connect`로 0.1.2 archive를 생성하고 `xcodebuild -exportArchive`의 App Store Connect 업로드가 `Upload succeeded` / `** EXPORT SUCCEEDED **`를 보고했다.

### Blockers

- App Store Connect processing 완료, Export Compliance, TestFlight 설치·기기 수용 검증은 확인하지 않았다. 업로드 성공만 확인했다.

### Notes

- Trunk `wasm-opt` 123/126이 Rust 출력의 `memory.copy`를 기본 설정에서 거부했다. Archive 시에만 `index.html`에 `data-wasm-opt-params="--enable-bulk-memory-opt"`를 임시 지정해 최적화를 유지했고, 성공 후 원본으로 복원했다. 현재 저장소 기본 설정으로 같은 archive를 재생성하면 오류가 재현될 수 있다.
- 첫 export는 `rsync`의 서로 다른 버전(`/usr/bin/rsync`와 Homebrew 3.5.1)이 충돌해 `Copy failed`였다. 재시도에서 system binaries가 먼저 선택되도록 `PATH`를 설정해 업로드했다. 새 인증정보를 생성하거나 읽지 않았다.

### Next

- App Store Connect의 0.1.2 processing·준수 상태를 확인하고 publisher 권리 재확인 및 iOS 기기 수용 검증을 마친 뒤 배포 범위를 결정한다.

## 2026-10-27 — P5 운영 검증 및 CI

### Completed

- 앱 GitHub Actions에서 workspace 테스트, wasm32 check, `prism-ui` wasm Clippy deny warnings, Python unittest를 실행하도록 구성했다. CI에는 secret을 사용하지 않는다.
- 변경 없이 release profile 설정을 non-root `src-tauri/Cargo.toml`에서 workspace root `Cargo.toml`로 옮겼다. `cargo test --workspace`에서 무시되는 profile 경고가 사라졌다.
- 검증: workspace tests 26개, wasm check, wasm Clippy `-D warnings`, Python tests 8개, `git diff --check` 통과.

### Blockers

- CI/profile 차단 사항은 없다. iOS/macOS 기기의 Keychain·접근성 수용 검증은 P4 잔여다.

### Notes

- API 소유 session cleanup, database index, auth limiter, cron metrics는 부모 handoff와 API 저장소에 기록한다. 앱 commit에는 앱 소유 파일만 포함한다.

### Next

- 배포 전 simulator/device에서 iOS/macOS Keychain 복원, 만료 세션 로그인 라우팅, modal focus/scroll 동작을 확인한다.

## 2026-10-27 — P4 앱 요약·이슈·세션·접근성

### Completed

- Article and issue summaries now render only when text is present and `ai_generated` is true; text is ordinary escaped Leptos text, with explicit AI labels, safe source links, and metadata fallback. Added the public multi-outlet issue comparison screen using `GET /v1/issues`.
- Added 20-item home/explore pagination with a 1000-item cap, load-more/end states, page replacement on retry, and `RequestEpoch` stale-response protection.
- Added iOS/macOS Keychain token persistence through exact-pinned `keyring = 3.6.3` (`apple-native`), launch restore, compensating logout if storage fails, generation-bound 401 handling, and token-matched Keychain deletion. No token enters localStorage. DEC-007 records the user's choice.
- Mapped API error codes to distinct Korean copy, added pure tests for error mapping, summary visibility, pagination, and session restore/expiry. Confirmed `greet` had no remaining references and removed it.
- Added dialog focus restoration to opener and body scroll lock/unlock including component cleanup. Added progress and decision records; parent P4 status is coordinated in `../.agents/HANDOFF.md`.
- Automated verification: workspace Rust tests, wasm target check, prism-ui wasm Clippy with `-D warnings`, Python tests and `git diff --check` passed. Device/simulator accessibility and Keychain tests were not run.

### Blockers

- No code blocker. iOS/macOS Keychain behavior and visual/keyboard/VoiceOver accessibility still require a device or simulator acceptance check.

### Notes

- Browser-only Trunk preview explicitly reports that its session lasts only for that run; no browser storage fallback is used. Native iOS/macOS Tauri mode requires the Keychain command to succeed before accepting the session.
- Reviews found and the implementation fixed stale 401/session-generation, browser-preview persistence ambiguity, server-session compensation after Keychain write failure, saved-list account-generation checks, URL authority validation, same-process Keychain deletion races, and a forgeable page-event session-expiry boundary. Final focused security re-review found no remaining Critical/High/Medium finding. Process-local serialization does not claim cross-process atomicity.
- P4 당시 non-root Cargo profile 경고는 P5에서 workspace root로 옮겨 해결했다.

### Next

- Verify iOS/macOS Keychain persistence, expired-session route to login, and modal focus/scroll behavior on simulator/device before distribution.

## 2026-10-26 — 8개 공통 카테고리 계약 (DEC-006)

### Completed

- API와 앱의 카테고리를 정치·경제·사회·국제·IT과학·문화·생활·스포츠 순으로 통일하고 `src/types.rs` 계약 테스트를 추가했다.
- 부모 `.agents/HANDOFF.md`에 제품 방향/구현 단계/위험을 기록했다. API 쪽에서는 legacy `기술` rows를 옮기는 신규 migration을 작성하고 로컬 test DB에서 articles/interests 및 중복 관심사 병합을 검증했다.
- 검증: API Vitest 30개와 TypeScript typecheck 통과, workspace Rust tests 18개 통과.

### Blockers

- API의 `0002_eight_categories.sql`은 운영 D1에 적용하지 않았다. 원격 migration은 별도 승인 전 금지한다.
- 직접 크롤러·본문 저장·clustering·OpenRouter summaries는 다음 구현 단계다. 크롤링 권리/robots/약관도 미확정이다.

### Notes

- API Git 저장소는 이미 독립 `.git`과 기존 commit/`origin` remote가 확인되어 재초기화 또는 원격 작업하지 않았다.

### Next

- `.agents/HANDOFF.md`의 P1에서 법적/robots/host allowlist 조건을 확인한 후 크롤러를 구현한다.

## 2026-10-26 — 공개 샘플 피드 및 iOS 0.1.1 업로드

### Completed

- Production D1에 승인된 가상 샘플 기사 6개(id 1–6)를 넣었고 `https://prism.bdev.io` API에서 확인했다. 공개 클라이언트에도 보인다. 별도 승인이 있기 전까지 유지하며 삭제하거나 재시드하지 않는다.
- `src-tauri/tauri.conf.json`의 0.1.1 설정으로 Apple Distribution 서명 Team `SVRJUE76G4`의 archive를 App Store Connect 전송 단계까지 업로드했다(업로드 UUID `299e0b39-5334-4812-8ee6-17eebf17c559`).
- 앱 검증: Rust 테스트 17개 및 wasm Clippy 통과. API 검증: 테스트 29개 통과. iPhone 0.1.0 로그인이 사용자 확인으로 성공했다.

### Blockers

- App Store Connect의 처리 완료, TestFlight 제공 여부/접근 및 Export Compliance 상태는 확인되지 않았다. 업로드 성공은 처리 완료나 배포 가능 상태를 뜻하지 않는다.
- iPhone에서 0.1.1 설치 및 운영 API 피드 smoke는 아직 확인되지 않았다. 사용자 확인은 0.1.0 로그인에 한정된다.

### Notes

- 앱의 기본 API host는 이미 `https://prism.bdev.io`이며 Tauri production CSP도 이를 허용한다. 이전 네트워크 실패 원인은 확인되지 않았으므로 추측성 API 변경은 하지 않았다.
- `cargo audit`의 Tokio 경고가 현재 코드에서 도달 가능한 경로인지 검증되지 않았다.

### Next

- App Store Connect processing 상태와 Export Compliance를 확인하고, TestFlight에서 0.1.1 설치 후 iPhone 피드/API 성공 및 실패 경로를 smoke-test한다.

## 2026-10-26 — production native scrypt 교체

### Completed

- Production D1에서 deploy 직전 사용자 수 0을 확인했다. `node:crypto` scrypt `N=2^15,r=8,p=3`, key 32 bytes, salt 16 bytes, `maxmem=64 MiB`로 바꾸고 Argon2id legacy code 및 `@noble/hashes`를 제거했다. hash format은 `scrypt$ln=15,r=8,p=3$...`이며 입력 파라미터는 승인된 OWASP 프로파일만 허용한다.
- Vitest workerd에서 scrypt hash는 98ms wall time으로 성공했다. `npm run typecheck`, 전체 테스트 23개, `npm audit`, `npm audit --omit=dev`가 통과했다.
- Worker version `91d64e39-0202-4936-b8fb-c8182e2ae638`를 기존 D1·Rate Limit binding·`prism.bdev.io`·cron 설정으로 재배포했다.
- Production GraphQL window `2026-10-26T06:31:00Z`–`06:32:00Z`: requests 8, CPU P50 746µs, CPU P99 235,184µs, wall P99 481,220µs. Nonexistent-email login 401, curl total 0.971196s. Window에는 그 login 한 건과 일반 smoke 요청 7건이 있었다.

### Blockers

- GraphQL P99는 혼합된 8개 production requests의 percentile이며 KDF 단일 span은 제공하지 않는다. 따라서 235,184µs는 dummy scrypt login의 production CPU proxy다.
- Rate Limit binding은 location별 approximate/eventually consistent이다. Provider keys는 미설정이며 실제 ingestion은 확인하지 않았다.

### Notes

- 93ms/hash 기존 Argon2id test benchmark는 production CPU P99 1,460,756µs를 약 15배 과소평가했다. Current scrypt limiter 30/min을 production P99 proxy로 계산하면 약 7.06 CPU seconds/minute/location이다.
- Test runtime의 예전 `2025-09-02` compatibility fallback warning은 Vitest plugin upgrade 이후 재현되지 않았다.

### Next

- Provider secrets는 별도 승인 후 설정한다. 만료된 session row 정리 및 실제 기기 흐름은 별도 범위다.

## 2026-10-26 — Worker 보안 검토 후속 및 전역 해시 제한

### Completed

- 리뷰·보안 지적을 반영해 interests 교체를 D1 batch transaction으로 묶고, 요청 body를 Content-Length 없이 스트리밍 제한하며, Bearer token 형식을 엄격히 검증했다. Python `html.unescape`와 일치하도록 HTML5 named/numeric entity decoding을 추가했다. 중복 가입은 Python과 같이 409를 반환하되 해시는 한 번만 수행한다.
- D1 IP 제한 뒤 고정 키 Workers Rate Limiting binding(`PASSWORD_HASH_LIMITER`, namespace `2414291535942553`, 30회/60초/location)을 추가했다. 사용자 승인 trade-off: 대규모 공격 중 정상 사용도 잠시 429를 받을 수 있다.
- Vitest plugin을 `@cloudflare/vitest-plugin` 1.4.7 / Vitest 5.0.5로 올리고 의존성 보안 업데이트를 적용했다. Vitest 22개, typecheck 및 npm audit 모두 통과했다.
- Worker version `f8df1efe-26e7-4e92-9b08-6b0f746d9d9c`를 `prism.bdev.io`에 재배포했다. Production smoke: health 200 + 보안 헤더, saved 401, Tauri preflight 204, evil origin 403, categories 200, 존재하지 않는 계정 login 401 (`time_total=2.135820s`), 잘못된 Bearer 401.

### Blockers

- Cloudflare Rate Limiting은 location별 근사·eventually consistent 제한이므로 임계값을 넘길 수 있다. 별도 KDF CPU span은 없고 GraphQL 결과는 혼합 요청 percentile이다.
- 제공자 키는 여전히 승인 범위 밖이며 live ingestion은 확인하지 않았다.

### Notes

- 10개 기존 Worker의 최신 version bindings를 Cloudflare API로 read-only 확인했고 `ratelimit` binding은 발견하지 않았다. 이전 Argon2id production CPU P99는 약 1.46s/hash였고, scrypt 교체 결과 및 현재 rate cap 추정치는 이 파일 상단의 최신 entry를 따른다.
- duplicate registration은 HTTP 409로 이메일 등록 여부를 노출한다. Python API와 동작 일치를 유지하기 위해 이 enumeration risk를 수용했다.
- npm 보안 검사는 `npm audit` 및 `npm audit --omit=dev` 모두 취약점 0건. 현재 vitest 실행에서 compatibility-date fallback warning은 재현되지 않았다.

### Next

- 제공자 secret은 별도 승인 후 설정한다. iOS/실기기 앱 흐름은 별도 검증한다.

## 2026-10-26 — Cloudflare Worker API 전환

### Completed

- 형제 프로젝트의 Python/Docker API를 TypeScript Cloudflare Worker, D1 스키마, 매시간 Cron Trigger 및 Worker API 테스트로 대체했다. 앱 기본 API는 `https://prism.bdev.io`이며 운영·개발 CSP에서 배포 API와 로컬 Wrangler 주소를 분리했다.
- 제공자 자격증명은 명시된 범위에 따라 배포하지 않았다. 키를 설정할 때까지 API는 빈 피드를 반환한다.

### Blockers

- 실제 자격증명을 통한 제공자 수집은 검증하지 않았다. 승인된 범위에서 키를 설정하지 않았다.
- 당시 workerd test benchmark의 Argon2id wall time은 약 92ms였으나 이후 production GraphQL CPU P99는 약 1.46s였고, 해당 test benchmark는 운영 비용을 과소평가했다. 당시 테스트에서 보인 `2025-09-02` compatibility-date fallback은 Vitest plugin upgrade 후 해소됐다.

### Notes

- API 원본은 `/private/var/folders/dc/jl2vnvjx7wg294hnm6lfxj7c0000gn/T/opencode/prism-api-python-backup.tgz`에 백업했다.
- D1 `prism-api` (`151a6c19-76ee-4203-bf0c-7ca23c2eb26d`)와 Worker 버전 `ee160ed7-8b6c-46f9-8245-65be8a12a893`를 사용자 지정 도메인 `prism.bdev.io`, cron `0 * * * *`로 배포했다. Smoke test: health 200 + 보안 헤더, 비인증 저장 목록 401, 허용 preflight 204, 거부 preflight 403, categories 200.
- 검증 당시: `npm ci`, `npx tsc --noEmit`, `npx vitest run`(10개), 앱 `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(17개), `trunk build`, 앱 Python 테스트(8개)가 통과했다. Argon2id의 92ms workerd 결과는 이후 production 측정으로 대체되었다.

### Next

- 제공자 키는 별도 사용자 승인을 받은 뒤 Worker secret으로 설정하고 실제 데스크톱/iOS 사용자 흐름을 별도로 확인한다.

## 2026-10-26 — 앱·API 경계 점검 및 로그아웃 연결

### Completed

- 앱·API를 함께 점검하고 서버에 이미 있던 세션 폐기 경로를 앱의 로그아웃 화면에 연결했다. 서버 확인 후에만 계정 토큰·검색 기록·선택 기사·필터를 지우며, 실패 시 서버 세션이 남을 수 있음을 밝히는 기기 전용 종료를 제공한다.
- 요청 세대와 토큰을 함께 확인하여 로그아웃 응답이 교체된 계정에 적용되지 않도록 하고, API 통합 검사에 미인증·중복 로그아웃 실패를 추가했다.
- wasm 검사·Clippy·Trunk 빌드와 Rust 테스트 17개, 앱 Python 테스트 7개, 백엔드 테스트 5개 및 Compose 설정 검사를 통과했다.
- 별도 임시 Docker 컨테이너에서 `/health` 200 및 미인증 저장 목록 401을 확인하고 컨테이너를 정리했다.

### Blockers

- 실제 브라우저/iOS 사용자 여정, Compose 기본 호스트 포트 구동·공급자 데이터, 운영 HTTPS API 주소는 아직 검증하지 못했다. 기본 `127.0.0.1:8000`은 기존 `pll-svc-graph` 컨테이너와 충돌하므로 해당 서비스는 건드리지 않았다. 인증 시도 제한은 현재 서버 프로세스 내 IP별 카운터라 다중 IP·재시작에 취약하다.

### Notes

- `cargo audit`의 `glib`·`tokio` unsoundness 경고 및 비유지보수 의존성은 별도 영향 분석이 필요하다. 계정 자동 복원 정책은 미정이므로 메모리 토큰만 유지한다.
- 실패한 Compose 기동이 빈 `prism-api_prism-data` 이름 붙은 볼륨을 생성했다. 사용자 승인 없이 삭제하지 않았다.

### Next

- 브라우저 및 iOS에서 로그인→로그아웃 성공·네트워크 실패·기기 전용 종료를 확인하고, 운영 API origin과 인증 시도 제한 정책을 확정한다.

## 2026-10-26 — Figma 진입 경로와 최근 검색어 재확인

### Completed

- Figma의 01 스플래시 인계와 03 최근 검색어 상태를 다시 확인하고, 완료 표시가 정확히 `yes`일 때만 재방문으로 판정하도록 수정했다. 첫 실행은 온보딩, 로그인하지 않은 재방문은 시작/로그인, 활성 세션은 홈으로 가도록 순수 전이와 테스트를 추가했다.
- 최근 검색어를 앱 실행 동안 공유하여 탐색 화면을 나갔다 돌아와도 유지하고, 기기 저장소에는 기록하지 않도록 했다. wasm 검사·Clippy·Trunk 빌드, Rust 테스트 15개, 앱 Python 테스트 7개, 백엔드 테스트 5개, Compose 설정 검사를 통과했다.

### Blockers

- 인증 토큰이 메모리에만 있으므로 앱을 재시작한 뒤 인증 세션 복원은 제공하지 않는다. Docker 실행·공급자 실데이터·iOS 실화면은 이번 검증에 포함되지 않았다.

### Notes

- 확인한 공개 Figma 파일의 최종 수정 시각은 2026-10-19로, 이후 새 디자인 개정이 확인된 것은 아니다. 기존 인계와 구현 사이의 차이를 바로잡았다.

### Next

- 세션 복원 여부를 제품·보안 계약으로 결정하고, 남은 화면별 Figma 상태 및 실제 iOS 동작을 검증한다.

## 2026-10-19 — 01~07 화면별 서브에이전트 구현·통합

### Completed

- 7개 Figma 섹션을 개별 `src/screens/{onboarding,home,explore,briefing,account,saved,states}.rs`로 구현하고 `app.rs`의 화면 전환·공통 상태·CSS에 연결했다. 기존 기록 화면은 `src/records.rs`에서 확장했다.
- 리뷰에서 확인한 분야만 선택했을 때의 조회 누락, API보다 긴 검색어 허용, 관심 분야 응답 경합을 수정했다. Rust 테스트 14개, 앱 자산 검사 4개, 백엔드 테스트 5개와 Clippy·Trunk 빌드를 통과했다.

### Blockers

- Docker 데몬·실제 네이버/카카오 API 자격증명·iOS 기기 검증 환경을 확보하지 못했다. 전체 Figma 상태와 사용자 여정의 실기기 수용 검증은 남았다.

### Notes

- 기사 제목·언론사·링크만 표시하며 약관·알림·보상은 MockUp이다. 출처 링크만으로 검증된 논점·기사 요약을 만들지 않는다.
- 전체 기사에 걸친 내 댓글, 생각 기록 수정·삭제, 답글·좋아요는 백엔드 계약이 없어 미구현이다. Figma 관심 분야 8개와 서버 5개도 아직 다르다.
- 온보딩 원문 중 지원하지 않는 요약·입장 주장 문구와 장식용 선택 표시를 제거했다. 기존 미커밋 자산은 보존했다.

### Next

- API 미지원 활동 기능의 계약을 확정하고 화면별 통합/기기 테스트를 수행한다. 운영 HTTPS API origin이 정해지면 CSP/CORS를 검증한다.

## 2026-10-19 — 01~07 연구용 기본 흐름

### Completed

- 사용자 결정에 따라 01~07 기초 탐색, 이메일 가입·로그인, 저장·댓글·생각 기록, 오류·빈 상태와 연구용 MockUp을 연결하고 `../prism-api`에 Docker·SQLite·제공자별 메타데이터 수집을 추가했다(DEC-002).
- 백엔드 HTTP 통합 테스트 5개, Rust 정적 분석·테스트 3개, Trunk 번들, 자산 검사 4개를 통과했다. 실제 공급자 API 키는 제공되지 않았다.

### Blockers

- Docker 데몬 소켓이 없어 컨테이너 실행을 검증하지 못했다. iOS 시뮬레이터/실기기 탐색, 실제 제공자 키로 기사 적재 및 전체 디자인 상태 수용 테스트는 미완료다.
- 실기기/운영 HTTPS API 주소와 CSP/CORS 연동은 환경 정보를 받은 뒤 검증해야 한다.

### Notes

- 기존 브랜드·번들 아이콘의 미커밋 변경을 유지했다. 새 형제 디렉터리는 기존 앱 Git 저장소에 포함되지 않는다.
- 기사 요약/본문·자동 주장 분류는 제공하지 않는다. 이메일 소유 확인·복구도 사용자 결정상 제공하지 않는다.
- 화면 간 검색 요청 세대 검증으로 오래된 응답의 상태 덮어쓰기를 방지했고, 로그인 후 관심사 조회 실패를 명시적으로 표시한다.

### Next

- Docker 엔진과 제공자 키를 준비해 실제 기사 유입과 네트워크 실패를 검증하고 iOS 기기에서 01~07의 개별 화면·디자인·성공/실패를 확인한다.

## 2026-10-19

### Completed

- 최종 Figma 파일의 `Handoff`, `component`, `Prism UI` 세 페이지와 7개 UI 섹션을 확인했다.
- `Logo/*`, 11종 `Character/*`, 68종 outline + 6종 filled `Icon/*` 자산을 전달용 Figma에서 확보하고 기존 삼각형 로고를 대체했다.
- 환영 화면에 새 브랜드 블루와 원본 이미지를 적용하고, 데스크톱/iOS 번들 아이콘 슬롯을 새 심볼로 재생성했다.
- README 및 6개 프로젝트 문서에 최신 범위·방향·미정 항목을 반영했다.
- `cargo check --target wasm32-unknown-unknown`, `cargo clippy --all-targets --target wasm32-unknown-unknown -- -D warnings`, `cargo test`(Rust 테스트 0개), `trunk build` 및 자산 검증용 Python 단위 테스트 4개가 통과했다. 비루트 Cargo 패키지의 profile 무시 경고는 유지된다.

### Blockers

- iOS 시뮬레이터/실기기 시각 검증과 최종 제품 화면 구현은 아직 완료되지 않았다.
- Figma에서 제공된 심볼은 흰 배경의 래스터 이미지다. 배경 없는 벡터 원본은 확보되지 않았다.
- 알림·보상/로그인·약관/데이터 출처 등 일부 서비스 계약과 외부 이미지 사용 권리는 미확정이다.

### Notes

- 예전 brand-kit의 A/B/C 세 색 로고는 새 전달용 Figma의 방사형 블루 심볼과 다르다(DEC-001).
- Figma Handoff는 화면 샘플 데이터를 가상으로 명시하고 로고·아이콘 SVG/PNG 선행 내보내기를 완료하지 않은 상태였다. 이번 자산은 해당 컴포넌트에서 직접 추출했다.
- 기존 환영 화면의 버튼 문구를 실제 인사말 동작에 맞춰 변경했다. 기존 `greet` 명령의 실패 처리와 Tauri의 비활성 CSP는 별도 후속 보안 점검이 필요하다.
- 빌드/테스트 결과는 이번 작업 종료 보고에 따르며, 기기 검증으로 대체할 수 없다.

### Next

- 개발자 핸드오프의 미정 내용을 제품 담당자와 확정하고 전체 화면 구현을 계획한다.
- iOS 시뮬레이터/기기 화면에서 실제 앱 아이콘, 색상, 서체, 로고를 확인한다.

## 2026-10-08

### Completed

- 최초 브랜드 키트의 Pretendard와 구형 삼각형 로고를 환영 화면에 연결하고 6개 프로젝트 문서를 생성했다. 2026-10-19 최종 전달용 디자인으로 대체했다.

### Blockers

- 최초 작업 당시 iOS 실화면은 검증하지 않았다.

## 2026-10-27 — Phase 3 Search clippy warning cleanup

### 완료

- `cargo clippy` 경고 3종 제거: `SORTS` 상수, `sort_label` 함수 및 테스트 단언 삭제; `Explore`에서 미사용 `pagination` 파라미터 제거(app.rs 호출부 동시 갱신).
- `README.md`에 Phase 3 Search 디버그 fixture 5종 표 추가; 상단 요약에 Phase 3 반영.
- `.agents/TODO.md`에 Phase 3 Search 완료 항목 추가.
- app 5개 checks 통과, `cargo clippy` 경고 0.

### 다음

- Redesign Phase 4 Briefing (`4091:13930`).

## 2026-10-27 — Phase 4 Figma Briefing 구현

### 완료

- Figma section `4091:13928` 프레임 6종(collapsed/expanded/loading/related-error/unavailable/sources-sheet) 구현.
- 브리핑 탭 헤더(브리핑/댓글/의견 지도), 출처·업데이트 버튼, 히어로 사진, 핵심 요약, 뉴스 본문, 미확인 내용, IA09 관점 비교(collapsed/expanded), IA10 관련 기사·영상, 하단 CTA, 출처·업데이트 바텀시트 구현.
- debug-only fixtures 6종 추가; release wasm 미포함 검증.
- API 변경 없음 (기존 /v1/articles/:id/perspectives 재사용). 중립 본문/미확인 내용/구조화된 관점은 API 미지원 → summary 기반 fallback + TODO.
- app 5개 checks 통과, clippy 경고 0.

### 다음

- Redesign Phase 5 Comments.

## 2026-10-27 — Phase 5 Figma Comments 구현

### 완료

- Figma section `4091:13932` 38개 debug fixture 구현 및 파싱 테스트.
- issue-level 댓글 API (threads/reactions/sort/filter/report/block/profile/AI tone-check fallback) 백엔드 완료.
- Comments 화면 Briefing 탭에 연결.

### 다음

- Redesign Phase 6 Opinion Map.
