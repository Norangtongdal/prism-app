# Prism

[English](README.en.md) | 한국어

Prism은 하나의 사회 이슈를 여러 관점으로 읽고 내 생각을 정리하도록 돕는 앱이다. iOS를 주 대상으로 하는 Tauri 2 + Leptos 앱이고, 화면은 Rust로 만든 WebAssembly(CSR)로 그린다. 데이터는 같은 상위 폴더의 `../prism-api`(Cloudflare Worker)에서 받는다.

## 둘러보기

MVP는 로그인 없이 닉네임만으로 참여하는 구조다.

- **시작**: 스플래시(1.2초) → 온보딩(최초 1회, X로 건너뛰기) → 닉네임 → 동의 → 홈. 닉네임과 동의가 이미 기기에 있으면 재실행할 때 바로 홈으로 간다.
- **홈**: 이슈 피드. 마지막 카드 뒤의 sentinel이 화면에 들어오면 다음 페이지를 자동으로 불러온다.
- **이슈 상세**: 브리핑, 댓글, 의견 지도 세 탭. 주소는 `/?issue=<id>`이고, 탭은 `&tab=comments`, `&tab=map`로 연다.
- **내 생각 정리(M01)**: 이슈마다 단계를 따라 생각을 고르고 적는다. 명시적으로 저장하기 전까지는 임시 데이터다.
- **내 활동**: `저장한 이슈` · `내 댓글` · `생각 기록` 세 탭. 하단 메뉴의 `내 활동`은 `저장한 이슈`로 열린다.
- **설정**: 닉네임, 공지사항, 자주 묻는 질문, AI 활용 안내, 약관 및 정책, 문의하기 (카카오톡 채널), 버전 정보, 처음부터 다시 하기.

검색 화면(`Screen::Search`)은 구현돼 있지만 지금은 하단 메뉴에 진입점이 없다. 디버그 픽스처로는 열 수 있다.

### 하단 메뉴

앱 안의 모든 화면이 플로팅 하단 메뉴 하나를 같이 쓴다(Figma BottomNav `9:218`). 항목은 `홈` · `내 활동` · `설정`이고 `src/components/bottom_nav.rs`에 있다. `내 활동`은 하위 탭 어디에 있든 선택 상태를 유지한다.

### 닉네임과 익명 세션

- 목적지 판단은 `src/core.rs`의 `splash_destination(onboarded, has_nickname, consented)`가 한다.
- `src/session.rs`가 localStorage 마커 `prism-nickname`, `prism-consented`, `prism-onboarded`와 기기 id를 관리한다. 네이티브 앱에서는 기기 id를 키체인 `device-id` 항목에 두고, 브라우저에서는 localStorage를 쓴다.
- 닉네임은 앞뒤 공백을 자른 뒤 2~12 코드포인트여야 한다. 제어 문자와 보이지 않는 서식 문자는 거부한다. 입력 화면, 설정, `core::valid_nickname`이 같은 규칙을 쓰고 API도 같은 경계를 검증한다.
- 닉네임을 저장하면 `POST /v1/auth/anonymous`로 익명 세션 토큰을 받아 키체인 세션에 보관한다. 같은 기기 id로 다시 호출하면 같은 계정이 돌아오므로 댓글과 기록이 유지된다. 세션이 만료되면 로그인 화면을 띄우지 않고 같은 기기로 조용히 재발급한다.
- 로그인·회원가입·둘러보기·관심 분야 화면과 로그인 필요 팝업은 코드만 남아 있고 어떤 경로로도 도달하지 않는다. 마감 후 삭제할 대상이다.

### 동의 항목

동의 화면에는 필수 항목 4개가 있다(`src/screens/account_data.rs`).

- `[필수] 서비스 이용약관 동의`
- `[필수] 개인정보 수집·이용 동의`
- `[필수] 만 14세 이상이에요`
- `[필수] 댓글 공개·AI 분석 이용 동의`

수락은 기기에 한 번만 기록하고 서버 레코드는 만들지 않는다. 약관, 개인정보 처리방침, 오픈소스 라이선스는 앱 안의 정적 문서로 보여 주며, 아직 운영·법무 검토를 마친 문서가 아니다.

### 댓글

댓글과 수정 본문은 500자까지 받는다(`MAX_COMMENT_LENGTH`, `src/components/comments.rs`). 넘으면 `내용은 500자 이하로 입력해 주세요.`를 보여 준다. API도 같은 한도를 쓴다.

### 설정의 버전 정보와 문의하기

- `버전 정보`는 `GET /v1/app/version`의 최신 버전과 앱 버전을 비교해 `최신 버전이에요` 또는 `업데이트가 있어요`를 붙인다. 조회에 실패하면 라벨 없이 현재 버전만 보여 준다(`src/screens/settings_version.rs`).
- `문의하기`는 URL이 정해질 때까지 비활성이다. 주소는 `src/screens/settings_logic.rs`의 `SUPPORT_URL` 한 곳에서 설정한다.

### AI 재작성 기사

`GET /v1/articles/:id`는 `rewrite` 객체(구조화된 보고서와 재작성 문단)나 `null`을 돌려준다. `src/types.rs`가 이를 `ArticleDetail`로 읽고, `src/screens/summaries.rs`가 기사 요약 카드 안에 접힌 섹션으로 그린다.

- `AI 재작성 기사 보기` 토글(`aria-expanded`)을 처음 열 때만 상세를 요청한다.
- 준비되면 재작성 문단과 `AI 보고서 보기` 블록(요약, 핵심, 맥락, 미확인 내용)을 보여 준다. 없으면 `AI 재작성 기사가 아직 없습니다.`를 띄우고, 요청이 실패하면 다시 시도할 수 있다.
- 원문 제목은 그대로 쓰고 `원문 보기 ↗` 링크를 옆에 둔다. 크롤링한 원문 본문은 받지도 보여 주지도 않는다.

이 카드는 지금 `src/screens/issues.rs`에서만 쓰고, `Screen::Issues`는 나중을 위해 예약된 상태다.

### 카테고리

앱에 보이는 카테고리는 `사회`, `과학·기술`, `교육` 세 개다(`CATEGORIES`, `src/types.rs`). API는 저장된 데이터를 위해 여덟 개 분류 전체를 유지한다.

### iOS 확대 잠금

iOS에서는 핀치 확대를 막는다. `index.html`의 viewport meta(`maximum-scale=1, user-scalable=no`)와 `styles.css`의 `touch-action: manipulation`을 함께 쓴다. 대신 OS의 손쉬운 사용 확대는 그대로 동작한다. 데스크톱·macOS WKWebView의 동작은 이 정책으로 고정하지 않았다.

## 부스 모드

`/?issue=<id>&booth=1`(또는 `booth=true`)로 열면 앱 셸 대신 행사 부스용 체험이 한 이슈를 대상으로 시작된다(`src/booth.rs`).

1. 스플래시, 닉네임, 부스 동의(필수 항목 5개)
2. 미션 안내
3. STEP 1~5: 브리핑, 고정 트리로 된 내 생각 정리 시트, 댓글, 의견 지도, 1분 설문
4. 앱 홈

익명 세션, 이슈, 댓글, 의견 지도, v2 생각 기록 API를 그대로 쓴다. 설문 응답과 행동 이벤트 로그만 prism-api의 `/v1/booth/{issueId}/survey|events`로 보낸다. 선물 단계는 없다.

| 대상 | 위치 |
| --- | --- |
| 정적 콘텐츠(생각 트리, 설문, 동의 문구) | `src/booth/content.rs` |
| 스타일 | `booth.css` |
| 기기별 진행 상태 | localStorage `prism-booth-v1-<issue>` |

## 기술 스택

| 영역 | 사용 기술 |
| --- | --- |
| UI | Leptos 0.8 (`csr`), `wasm-bindgen`, `web-sys`, `gloo-net` |
| 빌드·개발 서버 | Trunk (`Trunk.toml`, 포트 1420) |
| 네이티브 셸 | Tauri 2 (`src-tauri/`), Apple 플랫폼 키체인은 `keyring` |
| 웹 배포 | Cloudflare Workers 정적 에셋 (`wrangler.jsonc`, `prism-web`) |
| API | `../prism-api` (TypeScript Cloudflare Worker + D1) |
| 테스트 | `cargo test`, Python `unittest`, Playwright |

루트 crate는 `prism-ui`, Tauri crate는 `prism`이고 둘 다 같은 workspace에 있다.

## 시작하기

### 준비물

- Rust와 `wasm32-unknown-unknown` 타깃
- Trunk
- Tauri CLI(`cargo tauri`), iOS 빌드에는 Xcode
- Python 3 (테스트, 릴리스 스크립트)
- API를 로컬에서 띄울 때는 Node.js와 npm (`../prism-api`)

```sh
rustup target add wasm32-unknown-unknown
```

### API 연결

앱은 기본으로 배포된 API `https://prism.bdev.io`를 쓴다. 다른 서버를 쓰려면 빌드할 때 `PRISM_API_URL`을 넘긴다. 컴파일 시점 값이라 실행 중에는 바꿀 수 없다(`src/api.rs`).

```sh
PRISM_API_URL=http://127.0.0.1:8787 trunk serve
```

로컬 API는 `../prism-api`에서 띄운다. 로컬 D1 마이그레이션을 먼저 적용해야 하고, 자세한 순서는 `../prism-api/README.md`에 있다. 원격·프로덕션 마이그레이션은 별도 승인이 있어야 한다.

```sh
cd ../prism-api
npx wrangler d1 migrations apply prism-api --local
npx wrangler dev --port 8787
```

CSP와 CORS가 허용하는 출처는 이렇다.

- 프로덕션 CSP(`src-tauri/tauri.conf.json`)의 API 출처는 `https://prism.bdev.io`뿐이다. `devCsp`는 `http://127.0.0.1:8787`도 허용한다.
- Worker CORS 허용 목록은 `tauri://localhost`, `https://tauri.localhost`, `http://tauri.localhost`, `http://localhost:1420`이다.

### 실행

```sh
trunk serve                      # 웹으로 개발 (http://localhost:1420)
cargo tauri dev                  # 데스크톱 Tauri 셸
cargo tauri ios dev              # iOS 시뮬레이터/기기
```

`cargo tauri dev`는 `beforeDevCommand`로 `trunk serve`를 먼저 띄운다.

### 빌드

```sh
trunk build                      # 디버그 웹 빌드 → dist/
trunk build --release            # 릴리스 웹 빌드
cargo tauri ios build            # iOS 빌드
```

## 디버그 픽스처

디버그 빌드에서는 로컬 URL 뒤에 `?prism-frame=<id>`를 붙여 Figma 프레임과 같은 화면 상태를 바로 열 수 있다.

```text
http://localhost:1420/?prism-frame=home-member
```

- `src/debug.rs`가 쿼리를 해석한다. 이 모듈과 픽스처 경로는 Rust `debug_assertions`일 때만 컴파일되므로 릴리스 빌드에서는 무시된다.
- 픽스처의 샘플 이슈, 인물, 숫자, 문구는 디버그 전용이고 릴리스 WASM에 들어가지 않는다. 실제 데이터로 취급하지 않는다.
- 쿼리로 고른 시작 화면 픽스처는 인증·세션·관심 분야 API 호출을 건너뛴다. 평소처럼 시작 화면에서 들어가면 실제 API를 쓴다.

전체 이름 목록은 `src/debug.rs`의 `DebugFrame::parse`가 기준이다. 아래 표는 Figma 프레임과의 대응이다.

### 시작·온보딩

| 프레임·상태 | 쿼리 |
| --- | --- |
| SP01 스플래시 | `sp01` |
| OB01/OB02/OB03 | `ob01`, `ob02`, `ob03` |
| 닉네임, 정적 문서 | `nickname`, `document` |
| IA01 시작 | `ia01` |
| IA02 로그인 기본/처리 중/실패 | `ia02`, `ia02-processing`, `ia02-failed` |
| 추가 비밀번호 입력·가입 단계(Figma 프레임 아님) | `login-password`, `register-password` |
| IA02-1 약관 동의 전/전체 동의 | `terms-before`, `terms-all` |
| IA03 관심 분야 없음/일부/전체 | `interests-none`, `interests-some`, `interests-all` |

IA02 이메일 화면은 기존 이메일·비밀번호 API를 쓰는 추가 비밀번호 입력 화면으로 넘어간다. 이 로그인 계열 화면은 MVP에서 도달하지 않는다. 약관에는 Figma와 저장소에 있는 라벨만 쓰고 법률 본문을 지어 넣지 않았다.

### 홈 (섹션 `4091:13920`)

실제 홈은 `/v1/home`을 쓴다. 회원 커서는 `/v1/me/home-view`에 두고, 게스트는 기기에 시각을 저장한다.

| Figma 프레임 | 쿼리 |
| --- | --- |
| `13:187` 회원 홈 | `home-member` |
| `13:422` 게스트 홈 | `home-guest` |
| `14:802` 환경 선택 | `home-environment` |
| `35:3640` 첫 스켈레톤 로딩 | `home-loading` |
| `35:3879` 더 불러오기 + 새 이슈 알림 | `home-more-loading` |
| `35:3933` 네트워크 오류 | `home-network-error` |
| `35:4139` 교육 카테고리 비어 있음 | `home-empty-education` |
| `16:1673` 카테고리 시트 | `home-category-sheet` |
| `16:1739` 정렬 드롭다운 | `home-sort-sheet` |
| `19:1885` 추천 이유 | `home-recommendation` |

Figma 핸드오프는 알림 동작과 출석 보상 정책을 정하지 않았다. 그래서 홈의 해당 컨트롤은 동작하지 않는다.

### 검색 (섹션 `4091:13925`)

실제 검색은 `/v1/articles?q=...`를 쓰고, 최근 검색어는 메모리에만 둔다.

| Figma 프레임 | 쿼리 |
| --- | --- |
| `15:1281` 최근 검색어 | `search-recent` |
| `15:1381` 최근 검색어 없음 | `search-empty-recent` |
| `15:1437` 입력 중 | `search-typing` |
| `15:1505` 결과 | `search-results` |
| `15:1650` 결과 없음 | `search-no-results` |

### 브리핑 (섹션 `4091:13928`)

실제 브리핑은 `/v1/articles/:id/perspectives`를 쓴다. 중립 본문과 미확인 내용은 저장된 요약에서 가져오며, 비공개 원문 컬럼은 절대 쓰지 않는다.

| Figma 프레임 | 쿼리 |
| --- | --- |
| `18:1708` 관점 접힘 | `briefing-collapsed` |
| `35:4345` 로딩 | `briefing-loading` |
| `35:4385` 관련 기사 오류 | `briefing-related-error` |
| `35:4491` 볼 수 없음 | `briefing-unavailable` |
| `19:1944` + `19:1991` 출처 시트 | `briefing-sources-sheet` |

### 댓글 (섹션 `4091:13932`)

화면 분기는 `src/screens/comments.rs`에서 한다. 실제 경로는 `src/screens/comments.rs` → `src/screens/comments_state.rs` / `src/screens/comments_view.rs`와 `src/api.rs`다. 빈 상태·로딩·오류 컴포넌트는 실제 화면과 픽스처가 함께 쓴다(`src/components/comments_states.rs`). 오류 픽스처의 다시 시도는 실제 API를 호출한다.

| Figma 프레임 | 쿼리 |
| --- | --- |
| `4010:4448` | `comments-default` |
| `4011:4707` | `comments-hidden-expanded` |
| `4011:5082` | `comments-guest` |
| `4011:5281` | `comments-empty` |
| `4011:5478` | `comments-loading` |
| `4011:5718` | `comments-error` |
| `4072:13346` | `comments-deleted-placeholder` |
| `4038:10084` | `comments-url-posted` |
| `4011:4977` | `comments-sort-menu` |
| `4046:12532` | `comments-sort-diverse` |
| `4011:5021` | `comments-filter-sheet` |
| `4015:5788` | `comments-profile` |
| `4020:5875` | `replies-default` |
| `4072:13572` | `replies-original-deleted` |
| `4072:13770` | `replies-unavailable` |
| `4028:8359` | `compose-empty` |
| `4028:8437` | `compose-typing` |
| `4029:10536` | `compose-tone-suggestion` |
| `4028:8593` | `compose-suggestion-applied` |
| `4028:8677` | `compose-posting` |
| `4028:8756` | `compose-failed` |
| `4028:8843` | `compose-posted` |
| `4028:8275` | `compose-m01-draft` |
| `4072:13722` | `compose-leave` |
| `4023:7673` | `reply-empty` |
| `4041:9711` | `menu-others` |
| `4041:9752` | `menu-mine` |
| `4041:9821` | `edit-active` |
| `4041:10105` | `edit-done` |
| `4041:10386` | `delete-confirm` |
| `4041:10459` | `delete-done` |
| `4042:11032` | `report-reasons` |
| `4042:11127` | `report-done` |
| `4042:11357` | `block-confirm` |
| `4042:11399` | `block-done` |

답글 모드 목록은 Figma 프레임 대응 없이 `reply-mode-list`로 연다.

아직 정하지 않은 댓글 정책이 있다. 허용·차단 링크 도메인, 누적 신고 자동 숨김 기준, 신고 결과 알림이다. 다양한 의견순 정렬은 캐시된 의견 지도 그룹을 번갈아 섞고, 분석 캐시가 없으면 최신순으로 돌아간다.

### 의견 지도 (섹션 `4091:13946`)

실제 화면은 `src/screens/opinion_map.rs`, 픽스처 샘플은 `src/screens/opinion_map_fixtures.rs`에 있다. 그룹과 공개 수치는 API에서 받는다. API 계약, 생성·캐시 규칙, 신고 전용 정정 동작은 `../prism-api/README.md`의 "Opinion Map (Phase 6)"에 있다.

| Figma 프레임 | 쿼리 |
| --- | --- |
| `4045:11891` IA16 기본 | `map-default` |
| `4046:12371` 의견 부족 | `map-insufficient` |
| `4046:12462` 로딩 | `map-loading` |
| `4045:11995` IA17 그룹 상세 | `map-group-detail` |
| `4045:12141` IA18 공통점 있음 | `map-common-yes` |
| `4045:12295` IA18 공통점 없음 | `map-common-no` |
| `4046:12111` M13 읽는 법 | `map-how-to-read` |
| `4046:12220` M14 정정 요청 | `map-correction` |
| `4046:12320` 정정 완료 토스트 | `map-correction-done` |

### 내 생각 정리(M01)와 내 활동

생각 초안은 명시적으로 비공개 저장하기 전까지 임시 데이터다. 픽스처 속 인물과 내용은 계정 데이터가 아니다. 관련 API 계약은 `../prism-api/README.md`의 "Activity, M01, and structured Briefing (Phase 7)"에 있다. 브리핑의 저장은 `/v1/issues/:id/saved`, 내 활동 목록은 `/v1/me/saved-issues`를 쓴다. 예전 기사 클라이언트는 `/v1/me/saved`와 `/v1/me/saved/:article_id`를 계속 쓴다.

| Figma 프레임 | 쿼리 |
| --- | --- |
| `4031:11131` M01 1단계 | `m01-step1` |
| `4031:11170` M01 2단계 | `m01-step2` |
| `4031:11209` M01 3단계 | `m01-step3` |
| `4031:11248` M01 저장 완료 | `m01-saved` |
| `4032:10494` 댓글 위 M01 | `m01-from-comment` |
| `31:2859` IA19 저장한 이슈 | `activity-saved` |
| `31:2990` IA19 저장한 이슈(새 소식 없음) | `activity-saved-old` (호환 별칭 `activity-unsaved`) |
| `31:3088` 저장한 이슈 없음 | `activity-saved-empty` |
| `31:3535` 내 활동 게스트 | `activity-guest` |
| `31:3149` IA20 내 댓글 | `activity-comments` |
| `31:3323` 내 댓글 없음 | `activity-comments-empty` |
| `31:3384` IA21 생각 기록 | `activity-thoughts` |
| `31:3474` 생각 기록 없음 | `activity-thoughts-empty` |
| `32:3487` IA22 읽기 | `thought-read` |
| `32:3555` IA22 수정 | `thought-edit` |
| `33:3580` 직접 입력 칩 수정 | `thought-custom` |
| `35:4602` 저장 중 | `thought-saving` |
| `35:4678` 저장 실패 | `thought-failed` |

Figma 대응이 없는 추가 상태로 `m01-step2-empty`, `m01-step2-unsure`, `m01-complete`, `thought-v2-read`, `thought-v2-edit`, `settings`, `settings-nickname`이 있다.

## 테스트

CI(`.github/workflows/ci.yml`)는 아래 네 가지를 돌린다. 로컬에서도 같은 명령을 쓴다.

```sh
cargo test --workspace
cargo check --target wasm32-unknown-unknown
cargo clippy -p prism-ui --target wasm32-unknown-unknown --all-targets -- -D warnings
python3 -m unittest discover -s tests -v
```

Linux에서 `cargo test --workspace`를 돌리려면 Tauri 2의 GTK/WebKitGTK 의존성이 필요하다. `src-tauri`가 workspace 멤버이기 때문이다. 설치 목록은 CI 파일에 있다.

`tests/`의 Python 테스트는 에셋 목록과 참조, SVG 안전성, iOS 아이콘 크기, Figma 토큰, 버전·빌드 번호 증가, 릴리스 스크립트 등을 확인한다.

### E2E

`e2e/`에는 MVP QA 테스트 케이스를 다루는 Playwright 스위트가 있다. Trunk 웹 빌드를 로컬 prism-api E2E 서버에 붙여 돌린다.

```sh
cd e2e
npm ci
npm run install:browsers
npm test
```

`e2e/playwright.config.ts`가 두 서버를 직접 띄운다. 하나는 `../../prism-api`에서 `npm run e2e:serve`(`http://127.0.0.1:8787`)이고, 다른 하나는 `PRISM_API_URL=http://127.0.0.1:8787`로 빌드한 `trunk serve`(`http://localhost:1420`)다. API 위치가 다르면 `PRISM_API_DIR`로 지정한다.

`e2e/native-route-smoke.py`는 새 QA 시뮬레이터에서만 쓰는 딥링크 스모크 서버다.

시뮬레이터 스크린샷 기준 검수와 기기 전체 UI 인수 테스트는 아직 하지 않았다.

## 배포와 릴리스

### 웹

웹 빌드는 Cloudflare Worker `prism-web`의 정적 에셋으로 `wprism.bdev.io`에 나간다. 없는 경로는 SPA로 처리한다(`wrangler.jsonc`).

```sh
trunk build --release
npx wrangler deploy --config wrangler.jsonc
```

### iOS·Android 릴리스

릴리스는 상위 폴더의 `major.sh`, `minor.sh`, `patch.sh`로 한다. 셋 다 `scripts/release_ios.py`를 부른다. `--dry-run`을 주면 아무것도 쓰지 않고 계획만 보여 준다.

```sh
../patch.sh --dry-run
../patch.sh
```

한 번 실행하면 이 순서로 진행한다.

1. 앱 버전과 iOS 빌드 번호를 올린다.
2. iOS를 아카이브하고 내보낸 뒤 검증한다.
3. 디버그 서명 Android APK를 만든다.
4. TestFlight에 한 번 업로드한다.
5. 웹(`prism-web`)과 API Worker를 배포하고, API의 `LATEST_APP_VERSION`을 새 버전으로 맞춘다.

업로드 시작 전에 실패하거나 Ctrl-C로 멈추면 바꾼 파일을 바이트 단위로 되돌린다. 업로드가 시작된 뒤에는 아무것도 되돌리지 않는다. 다시 실행하면 버전이 또 올라간다. 실행 기록은 `target/release-ios/` 아래에 남는다.

버전은 다섯 파일이 같은 값을 가져야 한다. `Cargo.toml`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/gen/apple/project.yml`, `src-tauri/gen/apple/prism_iOS/Info.plist`다. 따로 올릴 때는 `scripts/bump_app_version.py`와 `scripts/bump_ios_build_number.py`를 쓴다. iOS 빌드 번호의 기준은 `tauri.conf.json`의 `bundle.iOS.bundleVersion`이다.

## 프로젝트 구조

| 경로 | 내용 |
| --- | --- |
| `src/app.rs`, `src/main.rs` | 앱 셸과 진입점 |
| `src/screens/` | 화면 컴포넌트 |
| `src/components.rs`, `src/components/` | 공용 컴포넌트(하단 메뉴, 댓글, 지도, 설정 항목 등) |
| `src/booth.rs`, `src/booth/` | 부스 모드 |
| `src/api.rs`, `src/types.rs` | API 클라이언트와 응답 타입 |
| `src/core.rs`, `src/session.rs` | 라우팅 판단, 닉네임 규칙, 기기·세션 저장 |
| `src/debug.rs` | 디버그 픽스처 라우팅 |
| `*.css` | 화면별 스타일. `design-system.css`, `components.css`가 기반 |
| `public/` | 브랜드 이미지, 아이콘, 폰트 |
| `src-tauri/` | Tauri 셸, 키체인 명령, iOS 프로젝트(`gen/apple`) |
| `scripts/` | 버전 증가와 릴리스 스크립트 |
| `tests/` | Python 테스트 |
| `e2e/` | Playwright E2E |

## 디자인

### Figma 원본

디자인 원본은 Figma 파일 `Prism 디자인_전달용 (최종본)` 하나다. 이 저장소에는 파일 링크를 싣지 않는다. 예전 디자인 파일은 더 쓰지 않는다. MVP 범위("로그인 없음 · 닉네임만 입력")는 별도 Figma 파일의 `MVP 구현 기준` 페이지를 따른다.

| 페이지 | Figma 노드 | 내용 |
| --- | --- | --- |
| Handoff | `38:4393` | 핸드오프와 구현 메모 |
| component | `38:4392` | Foundations `10:268`, Brand & System `7:2`, Icons `6:2`, Controls `8:9`, Content `10:135` |
| Prism UI | `3:311` | 구현 섹션 9개, 393×852 iPhone 프레임 기준 |

Prism UI 섹션 지도는 이후 구현의 기준이다.

| 섹션 | Figma 노드 | 화면·상태 묶음 |
| --- | --- | --- |
| 01 | `4091:13913` | 시작·로그인 (스플래시, 온보딩, 로그인, 관심 분야) |
| 02 | `4091:13920` | 홈 |
| 03 | `4091:13925` | 검색 |
| 04 | `4091:13928` | 이슈 상세·브리핑 |
| 05 | `4091:13932` | 이슈 상세·댓글 |
| 06 | `4091:13946` | 이슈 상세·의견 지도 |
| 07 | `4091:13952` | 내 활동 (저장한 이슈, 댓글, 생각 기록) |
| 08 | `4091:13957` | 설정 |
| 09 | `4091:13965` | 공통 팝업·다이얼로그 |

### 디자인 시스템

공통 기반은 `design-system.css`, `components.css`, `src/components.rs`와 그 하위 모듈이다. 시맨틱 색상, Pretendard 타이포그래피, 간격(`0`–`48px`), 모서리(`8`–`999px`), 시트·플로팅 그림자, 20px 페이지 여백, 최소 44px 터치 영역, 52px 버튼을 정의한다.

| 컴포넌트 | Figma 노드 |
| --- | --- |
| Button | `8:54` |
| InterestChip | `9:52` |
| IssuePost | `10:216` |
| CommentCard | `4009:528` |
| ReplyCard | `4017:692` |
| ReactionChip | `4007:418` |
| SuggestBar | `4030:596` |
| MapBubble | `4044:501` |
| SettingsItem | `4059:492` |
| SettingsToggleItem | `4059:507` |
| ActivityCard | `4071:13411` |

- 사용자가 승인한 Figma 색상 그대로를 대비 보정보다 우선한다. 그래서 일부 텍스트는 WCAG AA 대비 기준에 못 미친다.
- 빈 상태와 오류 상태의 캐릭터는 Figma EmptyState 인스턴스 크기(110×130, `object-fit: contain`)를 쓴다. 홈 인사 캐릭터만 89×89다.
- 샘플 이름, 숫자, 미디어, 링크를 실제 데이터로 쓰지 않는다.

### 에셋

- `public/brand/prism-symbol.png`, `prism-wordmark.png`, `prism-lockup.png`: Figma Brand & System `Logo/*`에서 내보냈다. 심볼에는 원본의 밝은 래스터 배경이 들어 있고, 투명 벡터가 아니다.
- `public/brand/character-*.png`와 `spinner.png`: 같은 Figma 컴포넌트에서 내보내 앱용으로 크기를 줄였다. 다시 내보낼 때는 Figma 원본이 기준이다.
- `public/brand/icons/*.svg`: Figma `Icon/*` 컴포넌트 74개(외곽선 68개, 채움 6개). 핸드오프에 Lucide 파생으로 표기돼 있으니 파생 에셋을 배포할 때 [Lucide 라이선스](https://lucide.dev/license)를 확인한다. SVG는 원래 색을 유지하므로 인라인 아이콘으로 바꾸면 시맨틱 색상 토큰을 입힌다.
- `public/fonts/PretendardVariable.woff2`: 번들에 포함돼 있고 `styles.css`가 불러온다.
- `src-tauri/icons/*`, `src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset/*`: Figma 심볼로 기존 크기에 맞춰 만들었다. `.ico`, `.icns`, iOS 마케팅 아이콘을 포함하고, iOS 아이콘은 요구대로 불투명하다.

Figma가 SVG 래퍼를 주더라도 내보낸 로고는 래스터 기반이다. 해상도와 무관한 로고가 필요하면 디자이너에게 진짜 벡터 원본을 받는다. 래스터를 따라 그린 것을 원본 벡터라고 하지 않는다. 소셜 브랜드 심볼과 예시 사진은 사용 권한과 원본 출처를 따로 확인해야 해서 번들에 넣지 않았다.

## 남은 일

- 섹션 07~09는 후속 작업이다.
- 정렬·반응·추천 이유 진입점은 숨겨 두었다.
- 설정의 차단 목록 경로는 미뤘다.
- 이슈 간 댓글 기록, 생각 기록의 답글·좋아요, 프로덕션 편집 요약·관점 계약이 아직 없다.
- 프로바이더 자격 증명이 배포되지 않은 환경에서는 피드가 비어 있다.

## 라이선스

이 저장소의 소스 코드는 [Apache License 2.0](LICENSE)으로 배포한다. 저작권 표기는 `Copyright 2026 NorangTongDal`이고, 기여자 목록과 고지는 [NOTICE](NOTICE)에 있다. CSS와 디자인 토큰 파일은 소스 코드로 본다.

라이선스는 소스 코드에만 적용된다. Prism과 NorangTongDal의 캐릭터, 로고, 앱 아이콘, 디자인 에셋은 이 라이선스에 들어가지 않는다. 이 에셋은 `Copyright 2026 NorangTongDal`이고 모든 권리를 보유한다. Apache License 2.0으로 배포하는 것이 아니며, 저장소를 그대로 빌드해 실행하는 것 말고는 복제·수정·재배포할 권리를 주지 않는다.

- 캐릭터: `public/brand/character-*.png`, `public/brand/demo/char-*.png`, `public/brand/demo/ob/char-*.webp`
- 로고와 앱 아이콘: `public/brand/prism-symbol.png`, `public/brand/prism-wordmark.png`, `public/brand/prism-lockup.png`, `public/brand/demo/logo-*.png`, `src-tauri/icons/*`, `src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset/*`, `src-tauri/gen/android/app/src/main/res/mipmap-*/*`
- 그 밖의 디자인 에셋: `public/brand/` 아래 나머지 파일. 예를 들어 `public/brand/demo/*.svg`, `public/brand/demo/nav/*`, `public/brand/demo/ob/*`, `public/brand/images/briefing-hero.png`, `public/brand/spinner.png`, `public/brand/demo/my-ring.png`다.

`public/brand/icons/*.svg`는 Lucide 파생이라 [Lucide 라이선스](https://lucide.dev/license)를 따른다. `public/fonts/PretendardVariable.woff2`, `public/leptos.svg`, `public/tauri.svg`, `public/issue-photos/*`도 각 권리자의 라이선스나 별도 이용 조건을 따르며, 이 저장소는 그 권리를 주장하지 않는다.

Apache License 2.0 6조는 상표권을 주지 않는다. 이 저장소를 받았다고 해서 "Prism"이나 "NorangTongDal" 상호·로고를 자기 것으로 표시할 권리가 생기지는 않는다.
