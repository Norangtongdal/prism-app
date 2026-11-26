---
project: prism-ui
created: 2026-10-08
updated: 2026-11-27
---

# Memory

## Patterns

- 이슈 링크에는 양의 `issue`와 공개 `tab`만 남긴다. `comments`·`map` 직접 진입은 상세 응답의 기사로 연결한다. 이슈 ID와 기사 ID를 같다고 가정하면 다른 토론으로 연결될 수 있다.
- 브리핑이 없는 이슈에도 목록·댓글은 열려 있고 생각 정리 CTA는 숨긴다. 이슈 구성 기사와 실제 요약 입력은 별개다. `input_source_ids`가 없는 과거 결과에 입력 출처를 추정해서 붙이지 않는다.
- 피드 댓글 수에는 개인 차단 필터가 적용되지 않으므로 지도 진행률로 쓰지 않는다. 피드·탭에는 조건만, 지도에는 응답 집계만 표시한다. 사건을 제목·분야만으로 합치지 않는다.

- Leptos 0.8에서 컴포넌트 폐기 후 `spawn_local` 완료가 로컬 arena 신호를 `get_untracked`로 읽으면 **실제 패닉**(reactive_graph traits.rs:361)이고, ABA 타이밍에선 이후 내비게이션까지 무반응이 된다(재현 실측). 비동기 완료의 await 직후 첫 동작은 부모 수명 신호 게이트(screen/epoch)로 하고, 소유권 기준도 부모 신호로 둔다 — 로컬 신호는 마운트 중에만 쓴다.
- 화면 분기 신호(screen)와 검색 키 신호(query)의 수명이 다르면 "같은 키 재진입" 경로를 정확히 따져야 한다: BottomNav의 Home 진입은 query를 리셋한다(설계) — same-key ABA 재현은 쿼리를 보존하는 Saved 탭 경로로 해야 한다.
- 스크래치 계측은 커밋 전 반드시 제거하고, route-hold 브라우저 테스트는 검증 후 `page.unroute`로 정리한다(홀드 누수는 후속 정상 요청까지 붙잡아 가짜 실패를 만든다).
- `POST /v1/articles/:id/comments`는 `issue_articles` 연결 여부로 응답이 갈린다: 미연결 200+`{items:[목록]}`(recordRoute — parent_id 저장 안 함, 레코드 최소 셰이프), 연결 201+단일 comment(createComment). `toComment`는 `user_id`+`author_id`를 **둘 다** 보내므로 serde alias로 같은 필드를 두 번 받으면 전체 응답이 거부된다 — alias 중복은 캡처 응답 테스트로만 잡힌다 (DEC-017).
- "단일 엔드포인트 = 단일 계약" 가정 금지: 연결 여부 분기가 같은 라우트 안에 있으면 로컬 시드가 한쪽 분기만 만들 때 다른 쪽은 영구 테스트가 있어도 미검증이다. 분기 실측에는 각 분기의 데이터(연결/미연결 기사)를 고유 식별자로 새로 만든다 (DEC-017).
- Leptos 0.8에서 Effect는 자기 비동기 완료가 추적 신호에 **동일값**을 write해도 재발화된다(실측: `Pagination::accept_page`의 {0,true}→{0,true} write 후 ~8ms 무한 재실행). fetch Effect는 home_feed::connect처럼 요청 키 가드(`should_refetch` 스타일, `get_untracked` 비교)로 막고, Effect가 자기 완료에서 쓰는 신호를 추적하지 않는다 (DEC-016).
- 검색 fetch 소유 분리: 페이지-1은 app.rs 부모 Effect(offset=0 고정+요청 키 가드), 오프셋 load-more는 explore.rs 컴포넌트 로컬(클릭 시 스냅샷→실패 시 복원→페이지 스킵 방지, 실패는 `cursor_error` 스타일 인라인 경고). 컴포넌트 로컬 페이지 상태는 부모 page-1 재요청(query/filter/sort/refresh)마다 리셋한다 (DEC-016).
- 루프/이중 요청 디버깅은 호출 위치 마커(`&src=...`) + Effect 실행 카운터(DOM 텍스트 누적, 콘솔 스팸 회피)로 writer와 트리거를 실측로 특정한다 — 추정 원인 나열 대신 "어느 Effect가, 어떤 dep 값으로"를 남긴다.
- Figma elevation 칩(ReactionChip/ToneFilterChip 등 시각 높이 30px)은 "배경 없는 44px 버튼 + 내부 30px pill" 구조로 구현한다 — 시각·터치·접근성이 동시 충족된다 (DEC-014).
- 모달 시트는 `home_sheet::lock_body/restore_sheet`를 재사용한다: opener 캡처→body 잠금→닫기 버튼 포커스, 닫힘/cleanup 시 복원 (DEC-015).
- Figma 충실도 수정은 노드 ID 근거를 커밋/주석에 남기고, 근거 없는 속성은 바꾸지 않는다. 결정된 예외는 TODO에 남긴다 (DEC-013).
- CSS 토큰을 이름 변경/삭제할 때는 `var(--prism-*)` 참조 전수를 먼저 grep한다. 미정의 토큰은 오류 없이 상속값으로 렌더돼 `--prism-font-heading-20` 사례처럼 제목이 16px로 조용히 깨졌다.
- API와 앱은 최종 Figma taxonomy를 동일한 순서로 유지한다: 정치, 사회, 경제, 국제, 환경, 과학·기술, 교육, 문화 (앱 DEC-010, parent DEC-009). Daum environment/education mapping이 검증되기 전 selectable-but-unmapped로 둔다.
- API는 최종 Figma 범위로 확장됐다: 연구 범위 기사 본문을 plain text로 저장(공개 API는 절대 반환하지 않고 30일 후 null), OpenRouter 기사/이슈 요약, 클러스터링, 댓글 AI, Opinion Map이 구현돼 있다(`../prism-api/README.md:5,15,66,88` — 2026-10-29 기준). "metadata-only"는 폐기된 과거 기록이다. 본문 비공개 원칙은 DEC-005를 따른다.
- 설정 화면처럼 영속 값 + 쓰기가 얽힌 화면은 상태를 **셸/세션 소유**로 두고 화면은 렌더만 한다: 컴포넌트 로컬 슬롯은 화면 이탈/재진입에서 중복 PUT을 허용하고, 마운트 해제 후 완료가 폐기 신호에 착지해 결과가 사라진다(`SettingsState`, `settings.rs`는 `RwSignal::new`가 sub-page `view` 1개뿐) (DEC-020).
- 요청 소유권은 **단조 카운터**로 잡는다: 설정 쓰기는 설정별 ticket(`WriteSlot`), 차단 해제는 행별 ticket(`BlockPendingSet`), 세션 경계는 `session::generation()`. 토큰 문자열 비교는 A→B→A에서 반복되므로 세션 판정에 쓰지 않는다 — ABA 결함의 직접 원인이었다 (DEC-020).
- load 적용 조건은 "쓰기 진행 중"으로 부족하다: PUT이 settle된 **뒤** 도착한 GET은 그 조건을 통과한다. load는 시작 시 revision 티켓을 기록하고 settle 이력이 없을 때만 적용한다(`LoadRevision`, `admits_load`). 재진입 시 이전 `Ready` 값이 남아 있어 실제로 발생하는 경합이었다 (DEC-020).
- 최종 전달용 Figma 파일 ID는 `tTZI0OhLwdCGmbT7RSi0Si`; Handoff `38:4393`, component `38:4392`, Prism UI `3:311`이다. 최신 화면 섹션 9개는 README 표에서 관리한다. 공용 CSS 변수는 `design-system.css`, 공유 컴포넌트 CSS는 `components.css`, Leptos primitives는 `src/components.rs`와 해당 하위 모듈에 둔다. 모든 Figma 색 조합을 그대로 유지하는 사용자의 일괄 대비 예외 결정은 DEC-009를 따른다.
- 컴포넌트의 `Logo/*` 이미지, `Character/*` 이미지, `Icon/*` SVG를 `public/brand/`에 보관한다. Tauri 번들 아이콘은 동일한 심볼에서 여러 크기로 만든다.
- iOS/macOS session token은 `keyring` Apple-native Keychain backend의 exact pin `=3.6.3`을 사용한다. 토큰 저장 외의 Web Storage 사용을 피하고, logout/401 삭제 시 기대 토큰과 현재 Keychain 값이 같은지 비교해 새 세션의 키를 지우지 않도록 한다 (DEC-007).
- CSS 기본 서체는 로컬 Pretendard 가변 WOFF2다. 디자인 원본에서 임시 서체가 보이면 크기/줄높이를 유지하고 서체만 Pretendard로 맞춘다.
- Phase 1 frame capture fixtures use `?prism-frame=<id>`; parser and entry routing are compiled only with `debug_assertions`. Keep debug fixtures free of API/session traffic and never place email credentials or tokens in the query.

## Heuristics

- 브랜드 갱신 시 헤더 이미지, 버튼 아이콘, 앱 번들 아이콘, iOS asset catalog까지 함께 확인한다.
- 디자인 예시 숫자·사람·이미지는 실제 데이터 모델·계약으로 승격하지 않는다.
- 세션별 API 응답과 Keychain 삭제는 요청 시작 시점의 세션 generation/token을 검증한다. 늦게 도착한 401이나 logout 작업이 교체된 계정을 종료하지 않도록 한다.
- 텍스트 스타일만 바꿀 때는 Figma 노드의 `textAlignHorizontal`까지 함께 읽는다. 다이얼로그 제목/본문은 CENTER인데 코드는 기본 left였다.
- 아이콘 SVG는 내보낸 원래 색(stroke/fill)을 유지하는 것이 Figma 정답이다. 전역 `button img` 필터로 검게 만들면 #000과 #262626 미세 차이가 재검토에 걸린다.

## Anti-patterns

- 과거 brand-kit의 보라/핑크/라임 삼각형을 새 전달용 디자인의 로고로 재사용하지 않는다.
- SVG 파일 안에 이미지가 임베드된 경우 벡터 원본이라고 표기하지 않는다.
- Figma 프로토타입 링크만으로 인증, 추천, 알림 기능의 서비스 동작을 확정하지 않는다.
- 닫기 계약(포커스·Escape·내부 클릭)을 정적 문자열 검사만으로 "완료"라 하지 않는다. playwright 실브라우저 실행으로 성공/실패 경로를 모두 확인한다.
- 트렁크/워크트리 경로를 잊고 셸에서 직접 실행하지 않는다 — workdir 누락 시 "Unable to find any Trunk configuration"으로 실패한다.

## Lessons Learned

- 세션 재시작이 `/private/var/.../T/opencode` 아래 워크트리와 증거를 지운다. 워크트리와 증거는 `~/.local/state/opencode/worktrees/`에 두고, 편집은 즉시 커밋해 보호한다.
- 포커스가 이동하지 않은 keydown 바인딩은 열린 직후 아무 키도 받지 못한다. 모달을 열 때는 포커스 이동이 계약의 일부다.

## Gotchas

- Figma `Logo/Symbol`은 흰색에 가까운 불투명 배경을 포함한다. 어두운 배경의 투명 자산으로 그대로 사용하면 사각 배경이 보인다.
- UI 텍스트 스타일의 일부는 원본에서 임시 Noto Sans KR이다. 현재 코드에 번들된 Pretendard와 파일 내부 서체를 구분한다.
- 이전 앱 환영/인사 명령은 Figma 제품 흐름이 아니라 초기 프로토타입이다.
- Vitest/workerd의 Argon2id wall benchmark(~93ms)는 production GraphQL CPU P99(~1.46s)보다 약 15배 낮았다. 암호화 비용 판단에는 `workersInvocationsAdaptive`의 `cpuTimeP99`를 사용하고, smoke window 안에 dummy-login 요청을 포함한다.
- 댓글 컨트롤(톤 필터 트리거 등)은 live 렌더 전용이다 — 38개 debug fixture 어디에도 나오지 않아 컴포넌트 실측은 서빙 CSS+실마크업 하니스로 한다.
- Figma MCP 호출은 간혹 네트워크 순단("Could not connect to the Figma API")이 발생한다 — 몇 초 간격 재시도로 회복된다.
- 동일 URL 재캡처 시 Chrome 프로필 캐시가 이전 렌더를 재사용할 수 있다 — 스크린샷 비교는 캐시버스터 쿼리+새 user-data-dir로 한다.

## Environment Notes

- Figma 충실도 워크트리는 `/Users/hacker/.local/state/opencode/worktrees/prism-release/app`이다. 브랜치 `fix/figma-sheet-shadow`(fdfb49d 기반 14커밋, 로컬 전용). e2e 스크립트·raw 증거는 형제 `evidence/` 디렉터에 둔다(저장소 파이썬 테스트는 stdlib-only 컨벤션).
- Tauri 2 + Leptos CSR + Trunk, Rust wasm32 대상. `cargo check --target wasm32-unknown-unknown`, `cargo test`로 정적 검사한다.
- API는 형제 디렉터 `../prism-api`의 Cloudflare Worker + D1이다. 운영 origin은 `https://prism.bdev.io`, 로컬은 `wrangler dev --port 8787`이며 API 제공자 자격증명이 없으면 기사 목록은 비어 있다.
- 비밀번호 해시는 `node:crypto` scrypt `N=2^15,r=8,p=3`, keylen 32, salt 16 bytes, maxmem 64 MiB를 쓴다. KDF limiter는 정규화된 이메일 SHA-256 digest별 key를 쓰고, 기존 D1 IP 제한을 유지한다. limiter 실패는 fail-closed다; 분산된 계정/IP의 aggregate KDF 공격 부하는 잔여 위험이며 Cloudflare binding은 근사·eventually consistent하다.
- Release profile은 workspace root `Cargo.toml`에 둔다. CI에서 action은 major tag로 고정하고 native credentials 없이 Rust/WASM/Python 검사를 수행한다.
- `src-tauri/tauri.conf.json`의 데스크톱 아이콘 경로와 `src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset/Contents.json`의 iOS 슬롯을 함께 갱신한다.
- TODO↔Issue 모드 `balanced`는 사용자 결정이다. 루트 `AGENTS.md`는 현재 없다.
