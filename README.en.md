# Prism

English | [한국어](README.md)

Prism helps people read one social issue from several perspectives and sort out what they think about it. It is a Tauri 2 + Leptos app aimed at iOS, with the UI written in Rust and rendered client-side as WebAssembly. Data comes from the sibling `../prism-api` Cloudflare Worker.

## Tour the app

The MVP has no login: people join with a nickname only.

- **Start**: splash (1.2 s) → onboarding (first run only, X skips it) → nickname → consent → Home. If the device already has a nickname and consent, a relaunch goes straight to Home.
- **Home**: the issue feed. When the sentinel after the last card scrolls into view, the next page loads automatically.
- **Issue detail**: three tabs: Briefing, Comments and Opinion Map. The address is `/?issue=<id>`; `&tab=comments` and `&tab=map` open the other tabs.
- **Thought buffer (M01)**: a step-by-step flow for picking and writing down your view on an issue. The draft is transient until you save it explicitly.
- **My activity**: three tabs, `저장한 이슈` · `내 댓글` · `생각 기록`. The `내 활동` nav item opens `저장한 이슈`.
- **Settings**: nickname, 공지사항, 자주 묻는 질문, AI 활용 안내, 약관 및 정책, 문의하기 (카카오톡 채널), 버전 정보 and 처음부터 다시 하기.

The Search screen (`Screen::Search`) is implemented but currently has no entry point in the bottom nav. You can still open it through a debug fixture.

### Bottom nav

Every in-app screen shares one floating bottom nav (Figma BottomNav `9:218`) with `홈` · `내 활동` · `설정`, defined in `src/components/bottom_nav.rs`. `내 활동` stays selected on all of its sub-tabs.

### Nickname and anonymous session

- `splash_destination(onboarded, has_nickname, consented)` in `src/core.rs` decides where the splash goes.
- `src/session.rs` manages the localStorage markers `prism-nickname`, `prism-consented` and `prism-onboarded`, plus the device id. The native app keeps the device id in the keychain entry `device-id`; the browser uses localStorage.
- A nickname must be 2–12 code points after trimming. Control characters and invisible formatting characters are rejected. The entry screen, Settings and `core::valid_nickname` share this rule, and the API enforces the same bounds.
- Saving a nickname calls `POST /v1/auth/anonymous` and stores the anonymous session token in the keychain session. Calling again with the same device id returns the same account, so comments and records survive. When the session expires, the app silently re-issues it for the same device instead of showing a login screen.
- The login, sign-up, browse and interests screens and the login-required popup remain in the code but are unreachable. They are slated for removal after the deadline.

### Consent items

The consent screen has four required items (`src/screens/account_data.rs`):

- `[필수] 서비스 이용약관 동의`
- `[필수] 개인정보 수집·이용 동의`
- `[필수] 만 14세 이상이에요`
- `[필수] 댓글 공개·AI 분석 이용 동의`

Acceptance is recorded once on the device; no server record is created. The terms, privacy policy and open-source licenses render as static in-app documents and have not yet been through operations/legal review.

### Comments

Comment and comment-edit bodies are capped at 500 characters (`MAX_COMMENT_LENGTH` in `src/components/comments.rs`). Longer input shows `내용은 500자 이하로 입력해 주세요.` The API applies the same limit.

### Version info and support link

- `버전 정보` compares the app version with the latest version from `GET /v1/app/version` and shows `최신 버전이에요` or `업데이트가 있어요`. If the request fails, it shows only the current version with no label (`src/screens/settings_version.rs`).
- `문의하기` stays disabled until its URL is decided. Set it in one place: `SUPPORT_URL` in `src/screens/settings_logic.rs`.

### AI-rewritten articles

`GET /v1/articles/:id` returns a `rewrite` object (a structured report plus rewritten paragraphs) or `null`. `src/types.rs` decodes it as `ArticleDetail`, and `src/screens/summaries.rs` renders it as a collapsed section inside the article summary card.

- The `AI 재작성 기사 보기` toggle (`aria-expanded`) fetches the article detail only on first open.
- When ready it shows the rewritten paragraphs and an `AI 보고서 보기` block (summary, key points, context, unconfirmed items). Without a rewrite it shows `AI 재작성 기사가 아직 없습니다.`; a failed fetch can be retried.
- The original title is used unchanged and the `원문 보기 ↗` link stays alongside. The crawled source body is never fetched or displayed.

This card is currently used only by `src/screens/issues.rs`, and `Screen::Issues` is reserved for later.

### Categories

The app shows three categories: `사회`, `과학·기술` and `교육` (`CATEGORIES` in `src/types.rs`). The API keeps the full eight-category taxonomy for stored data.

### iOS zoom lock

Pinch zoom is locked on iOS through the viewport meta in `index.html` (`maximum-scale=1, user-scalable=no`) together with `touch-action: manipulation` in `styles.css`. The trade-off: OS-level accessibility zoom still works. Desktop/macOS WKWebView behavior is not pinned by this policy.

## Booth mode

Opening `/?issue=<id>&booth=1` (or `booth=true`) starts the event-booth experience for one issue instead of the app shell (`src/booth.rs`).

1. Splash, nickname and booth consent (five required items).
2. 미션 안내 (mission intro).
3. STEP 1–5: briefing, the fixed-tree thought sheet, comments, opinion map and a one-minute survey.
4. The app's Home.

It reuses the anonymous session, issue, comment, opinion-map and v2 thought APIs. Only the survey answers and behavior-event logs go to prism-api's `/v1/booth/{issueId}/survey|events`. There is no gift step.

| What | Where |
| --- | --- |
| Static content (thought tree, survey, consent text) | `src/booth/content.rs` |
| Styles | `booth.css` |
| Per-device progress | localStorage `prism-booth-v1-<issue>` |

## Tech stack

| Area | Technology |
| --- | --- |
| UI | Leptos 0.8 (`csr`), `wasm-bindgen`, `web-sys`, `gloo-net` |
| Build and dev server | Trunk (`Trunk.toml`, port 1420) |
| Native shell | Tauri 2 (`src-tauri/`), `keyring` for the Apple keychain |
| Web hosting | Cloudflare Workers static assets (`wrangler.jsonc`, `prism-web`) |
| API | `../prism-api` (TypeScript Cloudflare Worker + D1) |
| Tests | `cargo test`, Python `unittest`, Playwright |

The root crate is `prism-ui` and the Tauri crate is `prism`; both live in one workspace.

## Get started

### Prerequisites

- Rust with the `wasm32-unknown-unknown` target
- Trunk
- Tauri CLI (`cargo tauri`), plus Xcode for iOS builds
- Python 3 (tests and release scripts)
- Node.js and npm if you run the API locally (`../prism-api`)

```sh
rustup target add wasm32-unknown-unknown
```

### Point the app at an API

By default the app talks to the hosted API at `https://prism.bdev.io`. To use another server, pass `PRISM_API_URL` at build time. It is a compile-time value, so it cannot change at runtime (`src/api.rs`).

```sh
PRISM_API_URL=http://127.0.0.1:8787 trunk serve
```

Run the local API from `../prism-api`. Apply the local D1 migrations first; `../prism-api/README.md` has the full steps. Remote or production migrations need separate explicit approval.

```sh
cd ../prism-api
npx wrangler d1 migrations apply prism-api --local
npx wrangler dev --port 8787
```

Allowed origins:

- The production CSP (`src-tauri/tauri.conf.json`) permits only `https://prism.bdev.io` as an API origin; `devCsp` also permits `http://127.0.0.1:8787`.
- The Worker CORS allowlist covers `tauri://localhost`, `https://tauri.localhost`, `http://tauri.localhost` and `http://localhost:1420`.

### Run

```sh
trunk serve                      # web dev server (http://localhost:1420)
cargo tauri dev                  # desktop Tauri shell
cargo tauri ios dev              # iOS simulator/device
```

`cargo tauri dev` starts `trunk serve` first through `beforeDevCommand`.

### Build

```sh
trunk build                      # debug web build → dist/
trunk build --release            # release web build
cargo tauri ios build            # iOS build
```

## Debug fixtures

In debug builds, append `?prism-frame=<id>` to the local URL to jump straight to the screen state of a Figma frame.

```text
http://localhost:1420/?prism-frame=home-member
```

- `src/debug.rs` parses the query. The module and every fixture route compile only with Rust `debug_assertions`, so release builds ignore them.
- Fixture sample issues, people, counts and copy are debug-only and absent from release WASM. Never treat them as real data.
- Start-flow fixtures selected by query skip the auth, session and interests API calls. Normal navigation from the start screen uses the real API.

`DebugFrame::parse` in `src/debug.rs` is the authoritative list of names. The tables below map them to Figma frames.

### Start and onboarding

| Frame/state | Query |
| --- | --- |
| SP01 splash | `sp01` |
| OB01/OB02/OB03 | `ob01`, `ob02`, `ob03` |
| Nickname, static document | `nickname`, `document` |
| IA01 start | `ia01` |
| IA02 login default/processing/failure | `ia02`, `ia02-processing`, `ia02-failed` |
| Extra password-entry/register steps (not Figma frames) | `login-password`, `register-password` |
| IA02-1 terms before/all agreed | `terms-before`, `terms-all` |
| IA03 interests none/some/all | `interests-none`, `interests-some`, `interests-all` |

The IA02 email view advances to an extra password-entry screen that uses the existing email/password API. These login screens are unreachable in the MVP. Terms use only the labels already in Figma and the repository; no legal body copy was invented.

### Home (section `4091:13920`)

Live Home uses `/v1/home`. Member cursors live in `/v1/me/home-view`; guests store their timestamp on the device.

| Figma frame | Query |
| --- | --- |
| `13:187` member Home | `home-member` |
| `13:422` guest Home | `home-guest` |
| `14:802` environment selected | `home-environment` |
| `35:3640` initial skeleton loading | `home-loading` |
| `35:3879` load more + new issue pill | `home-more-loading` |
| `35:3933` network error | `home-network-error` |
| `35:4139` education category empty | `home-empty-education` |
| `16:1673` category sheet | `home-category-sheet` |
| `16:1739` sort dropdown | `home-sort-sheet` |
| `19:1885` recommendation reason | `home-recommendation` |

The Figma handoff leaves notification behavior and the attendance-reward policy undecided, so those Home controls are inert.

### Search (section `4091:13925`)

Live Search uses `/v1/articles?q=...`; recent terms are kept in memory only.

| Figma frame | Query |
| --- | --- |
| `15:1281` recent terms | `search-recent` |
| `15:1381` no recent terms | `search-empty-recent` |
| `15:1437` typing | `search-typing` |
| `15:1505` results | `search-results` |
| `15:1650` no results | `search-no-results` |

### Briefing (section `4091:13928`)

Live Briefing uses `/v1/articles/:id/perspectives`. Neutral body text and unconfirmed content come from stored summaries, never from the private body column.

| Figma frame | Query |
| --- | --- |
| `18:1708` collapsed perspectives | `briefing-collapsed` |
| `35:4345` loading | `briefing-loading` |
| `35:4385` related error | `briefing-related-error` |
| `35:4491` unavailable | `briefing-unavailable` |
| `19:1944` + `19:1991` sources sheet | `briefing-sources-sheet` |

### Comments (section `4091:13932`)

Screen dispatch happens in `src/screens/comments.rs`. The live path is `src/screens/comments.rs` → `src/screens/comments_state.rs` / `src/screens/comments_view.rs` and `src/api.rs`. Empty, loading and error components are shared by live screens and fixtures (`src/components/comments_states.rs`). The error fixture's retry calls the real API.

| Figma frame | Query |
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

The reply-mode list has no Figma frame and opens with `reply-mode-list`.

Some comment policies are still undecided: allowed/blocked link domains, the accumulated-report auto-hide threshold, and report-result notifications. The diverse sort interleaves cached Opinion Map groups and falls back to latest when no analysis is cached.

### Opinion Map (section `4091:13946`)

The live screen is `src/screens/opinion_map.rs`; fixture samples are isolated in `src/screens/opinion_map_fixtures.rs`. Groups and public counts come from the API. The API contract, generation/cache rules and report-only correction behavior are in `../prism-api/README.md` under "Opinion Map (Phase 6)".

| Figma frame | Query |
| --- | --- |
| `4045:11891` IA16 default | `map-default` |
| `4046:12371` insufficient | `map-insufficient` |
| `4046:12462` loading | `map-loading` |
| `4045:11995` IA17 group detail | `map-group-detail` |
| `4045:12141` IA18 common points | `map-common-yes` |
| `4045:12295` IA18 no common points | `map-common-no` |
| `4046:12111` M13 reading guide | `map-how-to-read` |
| `4046:12220` M14 correction form | `map-correction` |
| `4046:12320` correction toast | `map-correction-done` |

### Thought buffer (M01) and My activity

A thought draft is transient until the explicit private save. Fixture people and content are not account data. The API contracts are in `../prism-api/README.md` under "Activity, M01, and structured Briefing (Phase 7)". Saving from Briefing uses `/v1/issues/:id/saved` and the activity list reads `/v1/me/saved-issues`. Legacy article clients keep using `/v1/me/saved` and `/v1/me/saved/:article_id`.

| Figma frame | Query |
| --- | --- |
| `4031:11131` M01 step 1 | `m01-step1` |
| `4031:11170` M01 step 2 | `m01-step2` |
| `4031:11209` M01 step 3 | `m01-step3` |
| `4031:11248` M01 saved | `m01-saved` |
| `4032:10494` M01 over Comments | `m01-from-comment` |
| `31:2859` IA19 saved | `activity-saved` |
| `31:2990` IA19 saved, no new update | `activity-saved-old` (compatibility alias `activity-unsaved`) |
| `31:3088` saved empty | `activity-saved-empty` |
| `31:3535` Activity guest | `activity-guest` |
| `31:3149` IA20 my comments | `activity-comments` |
| `31:3323` comments empty | `activity-comments-empty` |
| `31:3384` IA21 thoughts | `activity-thoughts` |
| `31:3474` thoughts empty | `activity-thoughts-empty` |
| `32:3487` IA22 read | `thought-read` |
| `32:3555` IA22 edit | `thought-edit` |
| `33:3580` custom chip edit | `thought-custom` |
| `35:4602` saving | `thought-saving` |
| `35:4678` save failure | `thought-failed` |

Extra states without a Figma mapping: `m01-step2-empty`, `m01-step2-unsure`, `m01-complete`, `thought-v2-read`, `thought-v2-edit`, `settings` and `settings-nickname`.

## Test

CI (`.github/workflows/ci.yml`) runs these four commands; use the same ones locally.

```sh
cargo test --workspace
cargo check --target wasm32-unknown-unknown
cargo clippy -p prism-ui --target wasm32-unknown-unknown --all-targets -- -D warnings
python3 -m unittest discover -s tests -v
```

On Linux, `cargo test --workspace` needs the Tauri 2 GTK/WebKitGTK packages because `src-tauri` is a workspace member. The CI file lists them.

The Python tests in `tests/` cover the asset inventory and references, SVG safety, iOS icon sizes, Figma tokens, version and build-number bumps, and the release scripts, among others.

### E2E

`e2e/` holds a Playwright suite for the MVP QA test cases. It runs the Trunk web build against a local prism-api E2E server.

```sh
cd e2e
npm ci
npm run install:browsers
npm test
```

`e2e/playwright.config.ts` starts both servers itself: `npm run e2e:serve` in `../../prism-api` (`http://127.0.0.1:8787`), and `trunk serve` built with `PRISM_API_URL=http://127.0.0.1:8787` (`http://localhost:1420`). Set `PRISM_API_DIR` if the API checkout lives elsewhere.

`e2e/native-route-smoke.py` is a deep-link smoke server meant only for a fresh QA simulator.

No simulator screenshot acceptance or full on-device UI acceptance has been run yet.

## Deploy and release

### Web

The web build ships as static assets of the Cloudflare Worker `prism-web` on `wprism.bdev.io`, with single-page-app fallback for unknown paths (`wrangler.jsonc`).

```sh
trunk build --release
npx wrangler deploy --config wrangler.jsonc
```

### iOS and Android release

Releases run through `major.sh`, `minor.sh` and `patch.sh` in the parent folder. Each one calls `scripts/release_ios.py`. `--dry-run` prints the plan without writing anything.

```sh
../patch.sh --dry-run
../patch.sh
```

One run does the following:

1. Bumps the app version and the iOS build number.
2. Archives, exports and verifies the iOS build.
3. Builds a debug-signed Android APK.
4. Uploads to TestFlight once.
5. Deploys the web (`prism-web`) and API Workers and sets the API's `LATEST_APP_VERSION` to the new version.

A failure or Ctrl-C before the upload starts restores every changed file byte for byte. Once the upload has started nothing is rolled back, and a re-run bumps the version again. Run records are kept under `target/release-ios/`.

Five files must carry the same version: `Cargo.toml`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/gen/apple/project.yml` and `src-tauri/gen/apple/prism_iOS/Info.plist`. To bump them on their own, use `scripts/bump_app_version.py` and `scripts/bump_ios_build_number.py`. The iOS build number's source of truth is `bundle.iOS.bundleVersion` in `tauri.conf.json`.

## Project layout

| Path | Contents |
| --- | --- |
| `src/app.rs`, `src/main.rs` | App shell and entry point |
| `src/screens/` | Screen components |
| `src/components.rs`, `src/components/` | Shared components (bottom nav, comments, map, settings items, …) |
| `src/booth.rs`, `src/booth/` | Booth mode |
| `src/api.rs`, `src/types.rs` | API client and response types |
| `src/core.rs`, `src/session.rs` | Routing decisions, nickname rule, device and session storage |
| `src/debug.rs` | Debug fixture routing |
| `*.css` | Per-screen styles on top of `design-system.css` and `components.css` |
| `public/` | Brand images, icons, fonts |
| `src-tauri/` | Tauri shell, keychain commands, iOS project (`gen/apple`) |
| `scripts/` | Version bump and release scripts |
| `tests/` | Python tests |
| `e2e/` | Playwright E2E |

## Design

### Figma source

The sole design source is the Figma file `Prism 디자인_전달용 (최종본)`. This repository does not publish the file link. The older design file is superseded. The MVP scope ("로그인 없음 · 닉네임만 입력", no login, nickname only) follows the `MVP 구현 기준` page of a separate Figma file.

| Page | Figma node | Contents |
| --- | --- | --- |
| Handoff | `38:4393` | Handoff and implementation notes |
| component | `38:4392` | Foundations `10:268`, Brand & System `7:2`, Icons `6:2`, Controls `8:9`, Content `10:135` |
| Prism UI | `3:311` | Nine implementation sections, based on 393×852 iPhone frames |

The Prism UI section map is the source of truth for further implementation.

| Section | Figma node | Screen/state group |
| --- | --- | --- |
| 01 | `4091:13913` | 시작·로그인 (splash, onboarding, login, interests) |
| 02 | `4091:13920` | 홈 |
| 03 | `4091:13925` | 검색 |
| 04 | `4091:13928` | 이슈 상세·브리핑 |
| 05 | `4091:13932` | 이슈 상세·댓글 |
| 06 | `4091:13946` | 이슈 상세·의견 지도 |
| 07 | `4091:13952` | 내 활동 (saved issues, comments, thought records) |
| 08 | `4091:13957` | 설정 |
| 09 | `4091:13965` | 공통 팝업·다이얼로그 |

### Design system

The shared foundation is `design-system.css`, `components.css` and `src/components.rs` with its submodules. It defines semantic colors, Pretendard typography, spacing (`0`–`48px`), radii (`8`–`999px`), sheet/floating shadows, 20px page gutters, 44px minimum touch targets and 52px buttons.

| Component | Figma node |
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

- User-approved Figma colors take priority over contrast adjustments, so some text falls below the WCAG AA contrast ratio.
- Empty and error state characters use the Figma EmptyState instance size (110×130, `object-fit: contain`); only the Home greeting character is 89×89.
- Never use sample names, counts, media or links as production data.

### Assets

- `public/brand/prism-symbol.png`, `prism-wordmark.png`, `prism-lockup.png`: exported from the Figma Brand & System `Logo/*` components. The symbol carries its original light raster background; it is not transparent vector geometry.
- `public/brand/character-*.png` and `spinner.png`: exported from the same Figma components and resized for the app. Re-export from the Figma originals.
- `public/brand/icons/*.svg`: 74 Figma `Icon/*` components (68 outline + 6 filled). The handoff attributes them as Lucide-derived, so check [Lucide's license](https://lucide.dev/license) before distributing derivative assets. The SVGs keep their original colors; apply semantic color tokens if you inline them later.
- `public/fonts/PretendardVariable.woff2`: bundled and loaded by `styles.css`.
- `src-tauri/icons/*` and `src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset/*`: generated at their existing sizes from the Figma symbol, including `.ico`, `.icns` and the iOS marketing icon. The iOS icon is opaque, as required.

The exported logo is raster-backed even where Figma offers an SVG wrapper. For a resolution-independent logo, get a true vector master from the designer; do not trace the raster and call it the original vector. Social brand symbols and sample photos are not bundled, because their usage rights and production sources need separate confirmation.

## Open work

- Sections 07–09 are follow-up work.
- The sort, reaction and recommendation-reason entry points are hidden.
- The Settings block-list route is deferred.
- Cross-article comment history, replies/likes on thought records, and production editorial summary/viewpoint contracts are still missing.
- Without deployed provider credentials, the feed stays empty.

## License

The source code in this repository is licensed under the [Apache License 2.0](LICENSE). The copyright notice is `Copyright 2026 NorangTongDal`; the contributor list and attribution notice are in [NOTICE](NOTICE). CSS and design-token files count as source code.

The license covers source code only. Prism and NorangTongDal characters, logos, app icons and design assets are not covered: they are Copyright 2026 NorangTongDal, all rights reserved. They are not licensed under the Apache License 2.0, and nothing here grants the right to copy, modify or redistribute them beyond building and running this repository as distributed.

- Characters: `public/brand/character-*.png`, `public/brand/demo/char-*.png`, `public/brand/demo/ob/char-*.webp`
- Logos and app icons: `public/brand/prism-symbol.png`, `public/brand/prism-wordmark.png`, `public/brand/prism-lockup.png`, `public/brand/demo/logo-*.png`, `src-tauri/icons/*`, `src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset/*`, `src-tauri/gen/android/app/src/main/res/mipmap-*/*`
- Other design assets: the remaining files under `public/brand/`, for example `public/brand/demo/*.svg`, `public/brand/demo/nav/*`, `public/brand/demo/ob/*`, `public/brand/images/briefing-hero.png`, `public/brand/spinner.png` and `public/brand/demo/my-ring.png`.

`public/brand/icons/*.svg` are Lucide-derived, so they follow [Lucide's license](https://lucide.dev/license). `public/fonts/PretendardVariable.woff2`, `public/leptos.svg`, `public/tauri.svg` and `public/issue-photos/*` follow their own licenses or separate terms, and this repository claims no rights in them.

Section 6 of the Apache License 2.0 grants no rights to trade names, trademarks, service marks or product names. Having this repository does not give you the right to present "Prism" or "NorangTongDal" names or logos as your own.
