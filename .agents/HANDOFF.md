---
project: prism-ui
created: 2026-10-19
updated: 2026-10-28
---

# Implementation handoff

## Phase 5 Comments handoff (2026-10-28)

- Current branch: `feat/comments-live` based on app `develop` `2540df9`. The Comments implementation and 38-row frame/query/code-path table are in `README.md` and `src/screens/comments*.rs`; app checks must be rerun on the current tree before merge.
- Comments API paths and behavior are documented in `../prism-api/README.md`; migration `0010_comments_threads.sql` through `0012_comments_edited_at.sql` have only local/test application. Remote D1 migrations `0009`–`0012` remain pending and require independent approval.
- Open policy gaps: unsafe-link domain policy, report auto-hide thresholds, report-result notifications. Settings block-list screen is out of scope; `src/screens/comments_controls.rs` retains a TODO for its future route. Opinion Map group creation is Phase 6; diverse sort falls back to latest order when groups are absent.
- Parent commit `8dfbe8c` described a placeholder as complete; a new parent docs commit corrects the record without rewriting history.

## 현재 작업 상태 (2026-10-26)

### A. 요청 및 사용자 결정

- **완료 — 요청:** 사용자가 요청함: “이건 혹시 Cloudflare Worker로 돌아가도록 변경하고 배포까지 해줘 ../prism-app 에도 변경사항 반영해야하고 / 배포는 prism.bdev.io 로 배포”, 이어서 “D1 사용해도됨”.
- **완료 — 결정:** 사용자가 선택한 범위와 계약:
  - prism.bdev.io 범위: “API만”
  - Runtime: “TypeScript 재작성”
  - Python/Docker: “제거, Worker만 유지”
  - Provider keys: “키 없이 배포만”
  - 비밀번호 해시: “OWASP 수준 유지”, 이후 “약한 설정으로 낮춰도돼”, 운영 CPU 분석 후 “네이티브 scrypt로 교체 (Recommended)” (OWASP 동등 강도 scrypt 사용)
  - 보안 감사 후: “전역 rate limit 추가”
  - 앱의 사용자 변경: “내가 수정함, 그대로 둠”

### B. 배포 및 API 상태

- **완료 — 배포:** Cloudflare account `DNS` (`dc198a113e8dcc39c2258f8fbddecb99`), zone `bdev.io`, Workers Paid subscription. `prism-api` Worker는 Custom Domain `prism.bdev.io`로 배포되며 `workers_dev: false`, cron `0 * * * *`, `compatibility_date: 2026-10-26`, `nodejs_compat`를 사용한다.
- **완료 — D1:** `prism-api` database ID `151a6c19-76ee-4203-bf0c-7ca23c2eb26d`, native-scrypt Worker version `91d64e39-0202-4936-b8fb-c8182e2ae638`. 배포 직전 `users=0`; Argon2id legacy verifier와 `@noble/hashes` dependency는 제거했다.
- **완료 — CORS:** `PRISM_CORS_ORIGIN=tauri://localhost,https://tauri.localhost,http://tauri.localhost,http://localhost:1420`.
- **완료 — 비밀번호/세션:** `node:crypto` scrypt, OWASP 동등 강도 `N=2^15,r=8,p=3`, keylen 32, salt 16 bytes, `maxmem=64 MiB`. Stored hash format은 `scrypt$ln=15,r=8,p=3$<salt>$<key>`이며 strict allowlist parser를 쓴다. Production GraphQL smoke window(8 requests, dummy login 1건): CPU P50 746µs, CPU P99 235,184µs, wall P99 481,220µs; login `curl time_total=0.971196s`. 32-byte session token은 한 번만 반환하고 SHA-256만 저장, 24시간 만료 및 로그아웃 시 삭제.
- **완료 — 제한:** register/login은 D1 `auth_attempts` atomic UPSERT RETURNING으로 IP별 900초 동안 15회 허용하고 실패 시 fail closed. `PASSWORD_HASH_LIMITER`도 고정 key로 분당 30 hash/location을 제한하지만 approximate/eventually consistent하다. 정상 로그인도 공격 중 잠시 429를 받을 수 있다.
- **완료 — 운영 smoke checks:** orchestrator가 확인한 `/health` 200 (`Cache-Control: no-store`, `X-Content-Type-Options: nosniff`), 미인증 `/v1/me/saved` 401, `tauri://localhost` preflight 204, `https://evil.example` preflight 403, `/v1/categories` 200 (5개), `/v1/articles` 200 (빈 items).
- **미완료 — 실제 뉴스 수집:** `NAVER_CLIENT_ID`, `NAVER_CLIENT_SECRET`, `KAKAO_REST_KEY`는 미설정이므로 feed는 비어 있다. 설정에는 별도 사용자 승인이 필요하며 명령은 `../prism-api/README.md`에 있다.
- **완료 — 원본 보관:** Python/Docker 원본 archive는 `/private/var/folders/dc/jl2vnvjx7wg294hnm6lfxj7c0000gn/T/opencode/prism-api-python-backup.tgz`에 있다. 임시 디렉터리이므로 영구 위치로 옮길 것. `prism-api`는 Git 저장소가 아니다.

### C. Review 및 보안 fix round

- **완료:** `@review` ACCEPT WITH FIXES 및 `@security` SHIP WITH FIXES 후속 수정 완료. atomic interests, Python HTML5 entity parity, bounded streaming body, strict Bearer, 중복 등록 단일 hash, global hash limiter와 회귀 테스트가 반영됐다.
- **완료 — 의존성/테스트:** deprecated pool package를 `@cloudflare/vitest-plugin` 1.4.7 및 Vitest 5.0.5로 교체하고 `npm audit`/production audit 모두 0건. 23개 Vitest tests, typecheck, production redeploy 및 smoke 통과.
- **완료 — 비용 수정:** 기존 Argon2id production login CPU P99 1,460,756µs (Vitest의 93ms wall benchmark는 약 15배 과소평가)를 확인하고 native scrypt로 대체했다. Current production GraphQL 결과는 위 Section B를 참조한다.

### D. 미커밋 변경 및 소유권

- **진행 중 — 전체 상태:** 아무것도 commit/push되지 않았다. 오늘 checkout은 `feat/basic`, `origin/feat/basic` tracking, HEAD `45bb020`이며 dirty tree다. 먼저 현재 변경을 확인하고 사용자 작업을 보존한다.

| 파일 | 구분 | 상태 및 메모 |
|---|---|---|
| `.agents/DECISION.md`, `HANDOFF.md`, `MEMORY.md`, `PROGRESS.md`, `TODO.md`, `README.md` | Worker migration | **진행 중 — 미커밋** |
| `src-tauri/tauri.conf.json` | Worker migration | **진행 중 — 미커밋**, CSP 및 `devCsp` |
| `src/api.rs` | Worker migration | **진행 중 — 미커밋**, 기본값 `https://prism.bdev.io`; HTTP 허용은 `http://127.0.0.1:8787`만 |
| `src/screens/account.rs:82` | 사용자 변경 | **완료 — 보존 대상**, logo path 변경. 사용자 요청에 따라 그대로 둘 것 |
| `tests/test_brand_assets.py` | 사용자 변경 | **완료 — 보존 대상**, 신규 `test_login_logo_url_matches_trunk_copy_dir_output` |

`src-tauri/gen/apple/prism_iOS/Info.plist`는 14:57에 `CFBundleVersion`이 일시적으로 바뀌었다가 14:58에 HEAD로 복원됨 — 현재 변경 없음; iOS build가 이 파일을 다시 바꾸면 커밋 전에 출처 확인.

### E. 남은 일과 위험

- **미완료:** provider keys 및 실제 ingestion은 검증되지 않았다.
- **미완료:** 만료된 session은 D1에서 정리되지 않는다.
- **미완료 — 수용된 위험:** 중복 가입 응답 409는 email enumeration을 허용한다(기존 계약과의 parity를 위해 유지).
- **해결:** deprecated Vitest pool에서 나타나던 `compatibility_date` fallback warning은 `@cloudflare/vitest-plugin` 교체 후 테스트에서 재현되지 않았다.
- **미완료:** iOS 또는 desktop 실제 기기 검증이 없다.
- **완료 (P0 slice):** 앱/API category는 DEC-006에 따라 정치·경제·사회·국제·IT과학·문화·생활·스포츠로 통일했다. API legacy `기술` rows는 새 migration으로 이전해야 하며 원격 D1에는 적용하지 않았다.
- **미완료:** Python/Docker backup이 임시 디렉터리에 있다.

## Read this first

Read `README.md`, `.agents/{GOAL,PLAN,TODO,PROGRESS,DECISION,MEMORY}.md`, and `git status --short --branch` before changing anything. As of 2026-10-26, the checkout is `feat/basic` tracking `origin/feat/basic`, HEAD `45bb020`, with a dirty tree. Existing brand, screen, and icon changes were previously committed; current uncommitted user changes are listed above and must be preserved. Never reset, clean, overwrite, or commit/push unrelated user work.

Follow the current global `AGENTS.md` issue-driven workflow: work on a branch in the **current checkout**, not a separate worktree. `/work-issue N` creates or switches to its issue branch here; do not switch branches over uncommitted changes—stop and let the user commit, stash, or abort. If already on the issue branch, continue in place. The workflow ends with PR merge/versioning and branch cleanup, not worktree cleanup. This handoff does not supersede the global policy. No root `AGENTS.md` exists in this repository; TODO↔Issue mode `balanced` is recorded in `.agents/TODO.md`.

## Design and product contracts

- Design source: [Prism 디자인_전달용 (최종본)](https://www.figma.com/design/tTZI0OhLwdCGmbT7RSi0Si), file key `tTZI0OhLwdCGmbT7RSi0Si`; pages `Handoff` `38:4393`, `component` `38:4392`, and `Prism UI` `3:311`. The previous `kJ0dQTLBozbP1P5T2S0FQo` reference is superseded. See `README.md:15-27` for the 9 current sections. Inspect actual nodes; labels and prototype links do not specify backend behavior.
- Sections: 01 start/login `4091:13913`; 02 home `4091:13920`; 03 search `4091:13925`; 04 issue briefing `4091:13928`; 05 comments `4091:13932`; 06 opinion map `4091:13946`; 07 activity `4091:13952`; 08 settings `4091:13957`; 09 shared dialogs `4091:13965`.
- Phase 0 shared tokens/primitives are `design-system.css`, `components.css`, `src/components.rs`, and `src/components/{comments,feedback,map,settings}.rs`, linked from `index.html`; source nodes include Foundations `10:268`, Brand & System `7:2`, Controls `8:9`, and Content `10:135` plus the nodes referenced in component docs.
- Current category contract is app DEC-010 / parent DEC-009: `정치, 사회, 경제, 국제, 환경, 과학·기술, 교육, 문화`. It supersedes category values in app DEC-006. API migration `0008_figma_categories.sql` maps `IT과학→과학·기술` and removes legacy `생활`/`스포츠`; local-only apply is verified separately, never remote without approval. Daum `환경`/`교육` sources remain unmapped.
- Phase 1 section `4091:13913` is implemented in `screens/{onboarding,start,auth,terms,interests}.rs` and `app.rs`. The Figma email frame advances to an additional password step using existing API auth; SSO buttons only show `준비 중` (DEC-011). Debug-only fixture query IDs are listed in `README.md` and excluded from release builds.
- Baseline: iPhone 393×852, safe areas, Pretendard, `#6478FF` and `#DCEBFF`, 20px horizontal spacing, minimum 44px touch targets, 52px buttons. Figma's sample people, counts, media, and links are fictional.
- `DEC-001`은 Figma 자산, `DEC-002`는 DEC-006으로 대체된 metadata-only 연구 API 계약, `DEC-003`은 Worker/D1 배포, `DEC-006`은 새 본문·OpenRouter 요약·8-category 제품 방향을 기록한다. 현재 배포 코드는 아직 metadata-only이며 새 방향의 구현/원격 migration은 진행하지 않았다. 약관·알림·보상은 MockUp이며 SSO는 버튼만 제공한다. 제품 결정에 따라 이메일 확인·복구는 지원하지 않는다.

## Current implementation

- Tauri 2 + Leptos 0.8 CSR + Trunk frontend: `src/app.rs` composes all seven screen groups from `src/screens/{onboarding,home,explore,briefing,account,saved,states}.rs` and activity views in `src/records.rs`; `src/types.rs`, `src/core.rs`, and `src/api.rs` hold schema, pure transitions, and the HTTP adapter. The old greeting prototype is no longer the UI entry flow.
- 형제 `../prism-api`는 이 Git 저장소와 분리되어 있으며 TypeScript Cloudflare Worker + D1, 시간별 cron 수집, Vitest Worker 테스트를 사용한다. Python/Docker 원본은 삭제 전에 `/private/var/folders/dc/jl2vnvjx7wg294hnm6lfxj7c0000gn/T/opencode/prism-api-python-backup.tgz`로 보관했다. 운영 주소는 `https://prism.bdev.io`, 로컬 개발 포트는 8787이다. 제공자 키는 의도적으로 설치하지 않았으므로 빈 피드는 자격증명이 없다는 뜻이지 수집 검증이 완료됐다는 뜻이 아니다. 과거 Compose 구성이 유효해도 `not proof that a container ran`(컨테이너가 실행됐다는 증거는 아님)이다.
- `src-tauri/tauri.conf.json`의 운영 CSP는 배포 API만 허용하며 `devCsp`는 Wrangler 로컬 개발용 `http://127.0.0.1:8787`을 추가한다. Worker allowlist에는 `tauri://localhost`, `https://tauri.localhost`, `http://tauri.localhost`, `http://localhost:1420`이 포함된다.
- `public/brand/` holds Figma-exported raster logos, character images, spinner, and SVG icons; fonts and Tauri/iOS icon slots are bundled. The logo has an opaque light raster background, not a transparent vector master.
- Automated checks cover Rust logic, HTTP API behavior, and asset safety but **not** pixel accuracy, device rendering, or full user journeys. The most recent documented implementation checks and known blockers are in `.agents/PROGRESS.md`; rerun checks on the current tree.

## Next steps and verification

0. **완료 — Redesign Phase 2 홈:** parent DEC-010 / app DEC-012 / API DEC-002에 따라 회원은 서버의 계정별 마지막 홈 조회 시각을 사용하고 전체 이슈를 서버 집계한다. 게스트는 device-local 시각을 쓰며 피드 로드 성공 후에만 기준시각을 갱신한다. 관심 분야와 이슈 category가 일치할 때만 추천 이유를 표시한다. app/API `feat/home`을 각 `develop`으로 fast-forward merge하고 양쪽 tests/checks를 통과했다. D1 migration은 local-only이며 원격 D1/deploy는 별도 승인 없이는 수행하지 않는다. Bell/reward 정책은 미정이고 issue-save/comments/map 동작은 후속 섹션으로 남겼다.
1. **완료 — Redesign Phase 3 Search:** section `4091:13925` 구현 완료 (recent/empty/typing/results/no-results, Home IssuePost card 재사용, 5 debug fixtures, API q tests). clippy 경고 정리 후 `develop` fast-forward merge. Bell/reward/save/comments/map 등은 후속 섹션으로 남음.
2. **완료 — Redesign Phase 4 Briefing:** section `4091:13928` (IA08–10, M04) 구현 완료. 6 debug fixtures, perspectives/related/sources sheet. 중립 본문·미확인 내용·구조화 관점은 API 미지원으로 summary fallback + TODO.
3. **완료 — Redesign Phase 5 Comments:** section `4091:13932` 38 fixtures, issue-level comments API.
4. **다음:** Redesign Phase 6 Opinion Map section `4091:13946`.
2. **완료:** native scrypt Worker `91d64e39-0202-4936-b8fb-c8182e2ae638`가 배포됐고 실제 CPU percentile과 smoke 결과를 `.agents/PROGRESS.md`에 기록했다.
3. **미완료 — workflow:** migration 변경은 아직 commit하지 않았다. 이후 `/commit`을 수행한다면 migration 변경과 사용자의 `src/screens/account.rs`, `tests/test_brand_assets.py` 변경을 분리하고 사용자 파일을 보존한다.
4. **미완료:** Python/Docker backup archive를 임시 디렉터리에서 영구 위치로 옮긴다.
5. **미완료:** 별도 승인 후 provider keys를 Worker secrets로 설정하고 실제 ingestion 및 provider 실패 경로를 검증한다.
6. **미완료:** iOS simulator/device에서 화면·safe area·아이콘·접근성 및 성공/실패 경로를 검증한다. DEC-006 후속으로 직접 크롤링, clustering, summaries, pagination/session 상태를 구현한다.
7. **완료 — Worker 검증:** `npm ci`, `npx wrangler types --check`, `npm run typecheck`, `npm test` (23/23), `npm audit`, `npm audit --omit=dev`, deploy 및 production smoke/GraphQL CPU 측정을 통과했다. 앱 쪽은 이번 round에 source 변경이 없어 cargo/Trunk 검사를 다시 실행하지 않았다. 이후 앱 source 변경 시 아래 기존 명령을 실행한다: `CARGO_INCREMENTAL=0 cargo clippy -p prism-ui --all-targets --target wasm32-unknown-unknown -- -D warnings`, `CARGO_INCREMENTAL=0 cargo test -p prism-ui`, `CARGO_INCREMENTAL=0 trunk build`, `git diff --check`.
