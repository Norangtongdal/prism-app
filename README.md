# Prism

Prism is an iOS-oriented Tauri 2 + Leptos application. Screens are split into components under `src/screens/` and use the sibling `../prism-api` where available. Phase 1 implements the final Figma start/login journey. Phase 2 Home is implemented from Figma section `4091:13920`; its member cursor, guest device timestamp, all-issue count, update timing, and recommendation contract are in `.agents/DECISION.md` DEC-012. Phase 3 Search is implemented from Figma section `4091:13925` and reuses the Home IssuePost card. Phase 4 Briefing is implemented from Figma section `4091:13928` (IA08–10, M04 sources sheet). Phase 5 Comments is implemented from Figma section `4091:13932` with 38 debug fixtures and live API-backed flows. Phase 6 Opinion Map is implemented from `4091:13946`; frame maps and remaining gaps are recorded below and in `.agents/TODO.md`. The 2026-12-10 demo alignment changed the bottom-nav labels, re-enabled 저장한 이슈, widened nicknames to 2–12자, renamed the fourth consent item to `[필수] 댓글 공개·AI 분석 이용 동의`, and capped comments at 500자 (DEC-261210-demo-web-align-app-6d2b). Sections 07–09 remain follow-up work. MVP 2~4순위(DEC-261119-mvp-tier2-4-7c2e) re-exposes the reply flow (inline oldest-first two, 답글 더 보기, reply mode), the 6-4 common-intersection toggle, the 4-6 sources sheet from the home card source count and briefing header, private thought save (4-11), the 8-6 nickname sheet, and the 5-4 tone-filter toggle with `허용 범위 내 보기`. 설정 › 버전 정보 shows `최신 버전이에요`/`업데이트가 있어요` from `GET /v1/app/version`, and only the current version when that fetch fails. 문의하기 stays disabled until its URL is decided. 정렬·반응·추천 이유 entry points remain hidden (빼기 목록).

Every authenticated screen shares one floating bottom nav (Figma BottomNav `9:218`): 홈·내 활동·설정 in `src/components/bottom_nav.rs`; 내 활동 opens 저장한 이슈. 저장한 이슈 is active again and is the first activity tab (demo alignment, DEC-261210-demo-web-align-app-6d2b). All empty/error state characters use the Figma EmptyState illustration instance size (110×130, `object-fit: contain`); the Home greeting keeps its 89×89 instance. On iOS, pinch zoom is locked via the viewport meta (`maximum-scale=1, user-scalable=no`) plus `touch-action: manipulation`; the trade-off is that OS-level accessibility zoom still applies. Desktop/macOS WKWebView behavior is not pinned by this policy.

## Booth mode (DEC-261202-booth-mode)

`/?issue=<id>&booth=1` opens the event booth experience for one issue instead of the app shell. The flow is:

1. Splash, nickname and booth consent (five required rows).
2. 미션 안내.
3. STEP 1–5: 브리핑, the fixed-tree 내 생각 정리 sheet, 댓글, 의견 지도 and 1분 설문.
4. The app's Home.

It reuses the anonymous session, issue, comment, opinion-map and v2 thought APIs. The survey answers and behaviour-event logging go to prism-api `/v1/booth/{issueId}/survey|events`. There is no gift step. Static booth content (thought tree, survey, consent text) is in `src/booth/content.rs`, styles in `booth.css`, and per-device progress in localStorage `prism-booth-v1-<issue>`.

## Design source

[Prism 디자인_전달용 (최종본)](https://www.figma.com/design/tTZI0OhLwdCGmbT7RSi0Si) is the sole design source. The prior `kJ0dQTLBozbP1P5T2S0FQo` reference is superseded. It has three pages:

| Page | Figma node | Contents |
| --- | --- | --- |
| Handoff | `38:4393` | Handoff and implementation notes. |
| component | `38:4392` | Foundations `10:268`, Brand & System `7:2`, Icons `6:2`, Controls `8:9`, Content `10:135`. |
| Prism UI | `3:311` | Nine implementation sections, each based on 393×852 iPhone frames. |

Prism UI section map (the source of truth for subsequent implementation):

| Section | Figma node | Screen/state group |
| --- | --- | --- |
| 01 | `4091:13913` | 시작·로그인 (splash, onboarding, login and interests). |
| 02 | `4091:13920` | 홈. |
| 03 | `4091:13925` | 검색. |
| 04 | `4091:13928` | 이슈 상세·브리핑. |
| 05 | `4091:13932` | 이슈 상세·댓글. |
| 06 | `4091:13946` | 이슈 상세·의견 지도. |
| 07 | `4091:13952` | 내 활동 (saved issues, comments and thought records). |
| 08 | `4091:13957` | 설정. |
| 09 | `4091:13965` | 공통 팝업·다이얼로그. |

### Phase 1 debug fixtures (debug builds only)

Run `trunk serve`, then append `?prism-frame=<id>` to the local URL. The `debug` module is compiled only with Rust `debug_assertions`; release builds ignore these fixture routes. All query-selected fixtures bypass auth/session/interest API calls; normal navigation from the app start screen uses the real API.

The IA02 email-only Figma view advances to an extra password-entry screen that uses the existing email/password API. The Kakao, Google, and Apple buttons are intentionally nonfunctional and only show `준비 중` (DEC-011). Terms use the existing Figma/repository labels only; no legal body copy is fabricated.

### Phase 2 Home debug fixtures (debug builds only)

Section `4091:13920` frames are available with the same `?prism-frame=<id>` route; sample issue titles, comment/source counts, attendance streak, and sample member copy are debug-only and are absent from release WASM. Live Home uses `/v1/home`; authenticated cursors use `/v1/me/home-view`, while guests persist their timestamp locally.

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

### Phase 3 Search debug fixtures (debug builds only)

Section `4091:13925` frames are available with the same `?prism-frame=<id>` route; sample issue titles and search terms are debug-only and are absent from release WASM. Live Search uses `/v1/articles?q=...`; recent terms are kept in memory only.

| Figma frame | Query |
| --- | --- |
| `15:1281` recent terms | `search-recent` |
| `15:1381` no recent terms | `search-empty-recent` |
| `15:1437` typing | `search-typing` |
| `15:1505` results | `search-results` |
| `15:1650` no results | `search-no-results` |

### Phase 4 Briefing debug fixtures (debug builds only)

Section `4091:13928` frames are available with the same `?prism-frame=<id>` route; sample issue title, summary, perspectives, and related links are debug-only and absent from release WASM. Live Briefing uses `/v1/articles/:id/perspectives`; neutral body paragraphs and unconfirmed content come from stored summaries, never the private body column (DEC-005).

| Figma frame | Query |
| --- | --- |
| `18:1708` collapsed perspectives | `briefing-collapsed` |
| `18:1820` expanded perspectives | `briefing-expanded` |
| `35:4345` loading | `briefing-loading` |
| `35:4385` related error | `briefing-related-error` |
| `35:4491` unavailable | `briefing-unavailable` |
| `19:1944` + `19:1991` sources sheet | `briefing-sources-sheet` |

### Phase 5 Comments fixtures and render paths (debug builds only)

The 38 frame queries parse in `src/debug.rs:125-162`; screen dispatch is `src/screens/comments.rs:13-24`. Fixture-only copy/data are compiled under debug assertions. Shared live/debug empty, loading and error state components are `src/components/comments_states.rs:5-27`.

| Figma frame | Fixture query | Fixture / live render path |
| --- | --- | --- |
| `4010:4448` | `comments-default` | `debug.rs:125`; `comments_fixture_data.rs:137-162`; `comments_fixtures.rs:65-207` |
| `4011:4707` | `comments-hidden-expanded` | `debug.rs:126`; `comments_fixture_data.rs:7-15`; `components/comments.rs:134-151` |
| `4011:5082` | `comments-guest` | `debug.rs:127`; `comments_fixture_data.rs:17-21`; `comments_fixtures.rs:177-202` |
| `4011:5281` | `comments-empty` | `debug.rs:128`; `components/comments_states.rs:5-12` (also live `comments_view.rs:180-185`) |
| `4011:5478` | `comments-loading` | `debug.rs:129`; `components/comments_states.rs:14-19` (also live `comments_view.rs:163-167`) |
| `4011:5718` | `comments-error` | `debug.rs:130`; `comments_fixtures.rs:217-246`; shared `components/comments_states.rs:21-27` |
| `4072:13346` | `comments-deleted-placeholder` | `debug.rs:131`; `comments_fixture_data.rs:70-79`; `components/comments.rs:111-118` |
| `4038:10084` | `comments-url-posted` | `debug.rs:132`; `comments_fixture_data.rs:90-100`; `comments_fixture_states.rs:16` |
| `4011:4977` | `comments-sort-menu` | `debug.rs:133`; `comments_fixture_states.rs:7`; live `comments_controls.rs:15-39` |
| `4046:12532` | `comments-sort-diverse` | `debug.rs:134`; `comments_fixture_states.rs:8`; live fallback `comments_controls.rs:15-39` |
| `4011:5021` | `comments-filter-sheet` | `debug.rs:135`; `comments_fixture_states.rs:9`; live `comments_controls.rs:21-62` |
| `4015:5788` | `comments-profile` | `debug.rs:136`; `comments_fixture_data.rs:80-89`; `comments_fixture_states.rs:10` |
| `4020:5875` | `replies-default` | `debug.rs:137`; `comments_fixture_data.rs:22-26`; `comments_fixtures.rs:21-25,86-93` |
| `4072:13572` | `replies-original-deleted` | `debug.rs:138`; `comments_fixture_data.rs:27-32`; `components/comments.rs:111-118` |
| `4072:13770` | `replies-unavailable` | `debug.rs:139`; `comments_fixtures.rs:10,191-197`; live `comments_view.rs:176-185` |
| `4028:8359` | `compose-empty` | `debug.rs:140`; `comments_fixtures.rs:14-50`; `components/comments_interactions.rs:30-107` |
| `4028:8437` | `compose-typing` | `debug.rs:141`; `comments_fixtures.rs:14-50`; `components/comments_interactions.rs:30-107` |
| `4029:10536` | `compose-tone-suggestion` | `debug.rs:143`; `comments_fixtures.rs:14-50`; `comments_fixture_states.rs:11` |
| `4028:8593` | `compose-suggestion-applied` | `debug.rs:144`; `comments_fixtures.rs:14-50`; `comments_fixture_states.rs:12` |
| `4028:8677` | `compose-posting` | `debug.rs:145`; `comments_fixtures.rs:14-50`; `comments_fixture_states.rs:14` |
| `4028:8756` | `compose-failed` | `debug.rs:146`; `comments_fixtures.rs:14-50`; `comments_fixture_states.rs:15` |
| `4028:8843` | `compose-posted` | `debug.rs:147`; `comments_fixture_data.rs:90-100`; `comments_fixture_states.rs:16` |
| `4028:8275` | `compose-m01-draft` | `debug.rs:148`; `comments_fixtures.rs:14-50`; live thought draft `comments_state.rs:235-241`, `records.rs:41-43,80-88` |
| `4072:13722` | `compose-leave` | `debug.rs:149`; `comments_fixtures.rs:14-50`; `comments_fixture_states.rs:18`; live guard `comments_view_sheets.rs:70-87` |
| `4023:7673` | `reply-empty` | `debug.rs:151`; `comments_fixtures.rs:14-50`; live reply routing `comments.rs:200-221` |
| `4041:9711` | `menu-others` | `debug.rs:153`; `comments_fixture_states.rs:21`; live `components/comments_interactions.rs:111-141` |
| `4041:9752` | `menu-mine` | `debug.rs:154`; `comments_fixture_states.rs:22`; live `components/comments_interactions.rs:111-141` |
| `4041:9821` | `edit-active` | `debug.rs:155`; `comments_fixture_data.rs:54-61`; live `comments_render.rs:34-83` |
| `4041:10105` | `edit-done` | `debug.rs:156`; `comments_fixture_data.rs:61-68`; live `components/comments.rs:130-139` |
| `4041:10386` | `delete-confirm` | `debug.rs:157`; `comments_fixture_states.rs:24`; live `comments_view.rs:229-238` |
| `4041:10459` | `delete-done` | `debug.rs:158`; `comments_fixture_states.rs:16`; live `comments_view.rs:135-145` |
| `4042:11032` | `report-reasons` | `debug.rs:159`; `comments_fixture_states.rs:25-58`; live `components/comments_interactions.rs:150-195` |
| `4042:11127` | `report-done` | `debug.rs:160`; `comments_fixture_states.rs:26`; live `comments_render.rs:26-32` |
| `4042:11357` | `block-confirm` | `debug.rs:161`; `comments_fixture_states.rs:27`; live `comments_view.rs:240-250` |
| `4042:11399` | `block-done` | `debug.rs:162`; `comments_fixture_states.rs:16`; live `comments.rs:165-180` |

The Comments renderer column names the debug fixture path; the live path is `src/screens/comments.rs` → `src/screens/comments_state.rs` / `src/screens/comments_view.rs` and `src/api.rs`. The Error fixture retries a real API fetch. Fixture sample content remains debug-only. Migrations `0009`–`0012` are local/test-only and none has been applied remotely.

Phase 5 policy gaps remain: allowed/blocked link domains, accumulated-report auto-hide thresholds, and report-result notifications are undecided. Diverse sort interleaves cached Opinion Map groups and falls back to latest when no analysis is cached. The Settings block-list route is deferred. No simulator screenshot acceptance has been run.

### Phase 6 Opinion Map fixtures and render paths (debug builds only)

Debug frame queries are parsed in `src/debug.rs:167-175`; `src/screens/opinion_map.rs` is the live API-backed screen. Fixture sample comments/groups are isolated in `src/screens/opinion_map_fixtures.rs` and all fixture routing is compiled only with `debug_assertions`.

| Figma frame | Fixture query | Fixture data / live renderer |
| --- | --- | --- |
| `4045:11891` IA16 default | `map-default` | `debug.rs:167`; fixture groups `opinion_map_fixtures.rs:24-53`; map and bubbles `opinion_map.rs:221-238` |
| `4046:12371` insufficient | `map-insufficient` | `debug.rs:168`; sample comments `opinion_map_fixtures.rs:30-44`; shortage/progress/cards `opinion_map.rs:203-213` |
| `4046:12462` loading | `map-loading` | `debug.rs:169`; gray bubbles and loading copy `opinion_map.rs:51-60,198-201` |
| `4045:11995` IA17 group detail | `map-group-detail` | `debug.rs:170`; half-height sheet, claim/reasons and group-filter CTA `opinion_map.rs:261-266`, `opinion_map_detail.rs:6-23` |
| `4045:12141` IA18 common points | `map-common-yes` | `debug.rs:171`; pair data and paged intersection `opinion_map.rs:66-70,241-255` |
| `4045:12295` IA18 no common points | `map-common-no` | `debug.rs:172`; no-common copy `opinion_map.rs:244-245` |
| `4046:12111` M13 reading guide | `map-how-to-read` | `debug.rs:173`; help sheet `opinion_map.rs:273`, `opinion_map_detail.rs:64-78` |
| `4046:12220` M14 correction form | `map-correction` | `debug.rs:174`; owner-only detail action and report form `opinion_map.rs:261-270`, `opinion_map_detail.rs:26-62` |
| `4046:12320` correction toast | `map-correction-done` | `debug.rs:175`; success toast `opinion_map.rs:274` |

Live groups and public counts come from the sibling API; the API contract, generation/cache rules, report-only correction behavior, and local-only migration 0013 are listed in `../prism-api/README.md` under “Opinion Map (Phase 6)”.

### M01 and Activity fixtures (debug builds only)

All 18 named fixtures are parsed by `src/debug.rs:176-194` and render only under `debug_assertions`. Thought draft data is transient until the explicit private save action; debug fixture people and content are not account data.

| Figma frame | Fixture query | Renderer / sample data |
| --- | --- | --- |
| `4031:11131` M01 step 1 | `m01-step1` | `screens/thought_buffer.rs:35-47,117-135`; choices use issue perspective keywords |
| `4031:11170` M01 step 2 | `m01-step2` | `screens/thought_buffer.rs:39-41,137-142`; 500-character reason and counter |
| `4031:11209` M01 step 3 | `m01-step3` | `screens/thought_buffer.rs:42-43,143-156`; opposing-concern choices |
| `4031:11248` M01 saved | `m01-saved` | `app.rs:46-52`; saved confirmation toast in `thought_buffer.rs:162-164` |
| `4032:10494` M01 over Comments | `m01-from-comment` | `debug.rs:194`; `screens/comments.rs` fixture guard and `screens/thought_buffer.rs` overlay |
| `31:2859` IA19 saved | `activity-saved` | `screens/saved.rs:19-32,103-116`; `HomeIssueCard` Saved=Yes/new-story state |
| `31:2990` IA19 saved/old (no new issue update) | `activity-saved-old` (`activity-unsaved` compatibility alias) | `screens/saved.rs`; saved card without the new-story label |
| `31:3088` saved empty | `activity-saved-empty` | `screens/saved.rs:103-107`; Figma empty action |
| `31:3535` Activity guest | `activity-guest` | `screens/saved.rs:25-31,91-99`; login gate copy |
| `31:3149` IA20 my comments | `activity-comments` | `screens/activity_comments.rs:158-169`; `ActivityCard` sample |
| `31:3323` comments empty | `activity-comments-empty` | `screens/activity_comments.rs:158-169`; empty state |
| `31:3384` IA21 thoughts | `activity-thoughts` | `screens/activity_thoughts.rs:36-58,121-135`; private record list |
| `31:3474` thoughts empty | `activity-thoughts-empty` | `screens/activity_thoughts.rs:36-58,121-125`; empty state |
| `32:3487` IA22 read | `thought-read` | `screens/activity_thoughts.rs:137-154`; three private answers and linked issue |
| `32:3555` IA22 edit | `thought-edit` | `screens/activity_thoughts.rs:36-58,171-195`; selected-answer form |
| `33:3580` custom chip edit | `thought-custom` | `screens/activity_thoughts.rs:36-58,171-195`; custom answer text fields |
| `35:4602` saving | `thought-saving` | `screens/activity_thoughts.rs:36-58,162-168`; disabled processing state |
| `35:4678` save failure | `thought-failed` | `screens/activity_thoughts.rs:36-58,160-168`; retained input and error copy |

Activity and M01 API contracts are listed in `../prism-api/README.md` under “Activity, M01, and structured Briefing (Phase 7)”. The Briefing save action uses `/v1/issues/:id/saved`, Activity reads `/v1/me/saved-issues`, and legacy article clients continue to use `/v1/me/saved` and `/v1/me/saved/:article_id`.

The Figma handoff leaves notification behavior and attendance-reward policy undecided; those controls are inert in live Home. Issue save/comment/opinion-map actions route to separate product sections/contracts and remain noninteractive from this Home implementation.

| Frame/state | Query value |
| --- | --- |
| SP01 splash | `sp01` |
| OB01/OB02/OB03 | `ob01`, `ob02`, `ob03` |
| IA01 start | `ia01` |
| IA02 login default/processing/failure | `ia02`, `ia02-processing`, `ia02-failed` |
| Extra password-entry/register steps (not Figma frames) | `login-password`, `register-password` |
| IA02-1 terms before/all agreed | `terms-before`, `terms-all` |
| IA03 interests none/some/all | `interests-none`, `interests-some`, `interests-all` |

The shared foundation is in `design-system.css`, `components.css`, and `src/components.rs` with its `src/components/` submodules. It includes semantic tokens and reusable Controls, Content, Comments, opinion-map, and settings primitives. The source defines semantic colors, Pretendard typography, spacing (`0`–`48px`), radii (`8`–`999px`), sheet/floating shadows, 20px page gutters, 44px minimum touch targets, and 52px buttons. Component mappings: Button `8:54`; InterestChip `9:52`; IssuePost `10:216`; CommentCard `4009:528`; ReplyCard `4017:692`; ReactionChip `4007:418`; SuggestBar `4030:596`; MapBubble `4044:501`; SettingsItem `4059:492`; SettingsToggleItem `4059:507`; ActivityCard `4071:13411`. User-approved Figma color fidelity takes precedence over contrast adjustments; see `.agents/DECISION.md` DEC-009 for the blanket sub-AA contrast exception. Do not treat sample names, counts, media, or links as production data.

## Assets

- `public/brand/prism-symbol.png`, `prism-wordmark.png`, `prism-lockup.png`: exported from Figma Brand & System `Logo/*` components; the symbol contains its original light raster background, not transparent vector geometry.
- `public/brand/character-*.png` (11 poses) and `spinner.png`: exported from the same Figma components and resized for application delivery. The original Figma source is authoritative for re-export.
- `public/brand/icons/*.svg`: 74 Figma `Icon/*` components (68 outline + 6 filled). These icons are attributed as Lucide-derived in the handoff; review [Lucide's license](https://lucide.dev/license) when distributing derivative assets. Individual SVGs retain the original component colors; apply semantic color tokens if converted to inlined icons later.
- `public/fonts/PretendardVariable.woff2`: already bundled and loaded by `styles.css`.
- `src-tauri/icons/*` and `src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset/*`: generated at their existing sizes from the new Figma symbol, including `.ico`, `.icns`, and iOS marketing icon. The iOS icon is opaque as required.

The exported logo is raster-backed even when Figma offers an SVG wrapper. Use a designer-provided true vector master for a resolution-independent logo; do not trace the raster and claim it is the original vector. Social brand symbols and example photo media are not bundled: their usage rights and production sources require separate confirmation.

## MVP identity and onboarding (1순위)

MVP 전제는 "로그인 없음 · 닉네임만 입력"이다 (Figma `495qN4sBhMZJT9Uooy7LUf`의 `MVP 구현 기준` 페이지, DEC-261116-mvp-rework-anonymous-identity-4db0).

- 흐름: 스플래시(1.2초) → 온보딩(최초 1회, X=건너뛰기) → 닉네임 → 동의 → 홈. 재실행 시 닉네임이 저장돼 있으면 곧바로 홈으로 간다.
- `src/core.rs::splash_destination(onboarded, has_nickname, consented)`가 목적지를 정하고, `src/session.rs`가 `prism-nickname`·`prism-consented` 로컬 마커와 기기 id(키체인 `device-id`, 브라우저에서는 localStorage)를 관리한다.
- 닉네임은 2~10 코드포인트(트림, 제어/포맷 문자 거부)이며 `core::valid_nickname`과 설정 화면 `nickname_candidate`가 같은 규칙을 쓴다. API도 같은 경계를 검증한다.
- 앱은 닉네임 저장 시 `POST /v1/auth/anonymous`로 익명 세션 토큰을 발급받아 기존 키체인 세션에 보관한다. 같은 기기 id 재호출은 같은 계정을 돌려주므로 댓글·기록이 유지된다. 세션이 만료되면 로그인 화면 대신 같은 기기로 조용히 재발급한다.
- 로그인·회원가입·둘러보기·관심 분야 화면과 로그인 필요 팝업은 도달 불가 상태로 코드만 남아 있다(마감 후 삭제 패스 대상). `core::require_account`는 삭제했다.
- 동의 화면은 서비스 이용약관 / 개인정보 수집·이용 / 만 14세 / 베타 테스터 댓글 수집·활용 4개 필수 항목이며, 수락은 기기에 1회만 기록하고 서버 레코드는 만들지 않는다.
- 설정은 닉네임 / 약관·정책 / 문의하기(URL 확정 전까지 비활성) / 버전 정보(앱 버전만)로 축소했고, 약관·개인정보·오픈소스 문서는 앱 내 정적 문서로 렌더링한다(운영·법무 검토 중 표기).
- 하단 메뉴는 홈·설정 2개다. 홈 피드는 마지막 카드 뒤 sentinel이 보이면 다음 페이지를 자동으로 불러온다.

## Derived AI rewrite display

`GET /v1/articles/:id` returns a `rewrite` object (structured report plus rewritten paragraphs) or `null`. `src/types.rs` decodes it as `ArticleDetail` — the flattened list-contract `Article` plus `Option<ArticleRewrite>` — and `src/screens/summaries.rs` renders it as a collapsed, lazily fetched section inside the existing article summary card. The toggle “AI 재작성 기사 보기” (`aria-expanded`) requests the article detail only on first open; the ready state shows the rewritten paragraphs under `aria-label="AI 재작성 기사"` with an “AI 보고서 보기” `details` block (summary, key points, context, unconfirmed), the empty state shows “AI 재작성 기사가 아직 없습니다.”, a failed fetch stays retryable, and the existing “원문 보기 ↗” source link is kept next to it. The original article title is used unchanged, and the crawled source body is never returned or displayed (prism-api DEC-261116-article-rewrite-pipeline-4a7e).

## Develop and verify

The Prism API is deployed as a TypeScript Cloudflare Worker at `https://prism.bdev.io`, backed by D1; its source and local development instructions are in `../prism-api/README.md`. App/API categories now share the final Figma contract `정치, 사회, 경제, 국제, 환경, 과학·기술, 교육, 문화` (app DEC-010, parent DEC-009). Daum `환경` and `교육` remain selectable but unmapped until a reliable permitted source is verified. Run `npx wrangler dev --port 8787` there for local API development (apply the local D1 migration first); remote/production migrations require separate explicit approval. The app defaults to the hosted HTTPS origin; compile-time `PRISM_API_URL` remains available. The production CSP permits only `https://prism.bdev.io`; Tauri `devCsp` additionally permits `http://127.0.0.1:8787`. The Worker CORS allowlist covers `tauri://localhost`, `https://tauri.localhost`, `http://tauri.localhost`, and Trunk's `http://localhost:1420`. Provider credentials are not deployed, so the feed remains empty until configured. With Rust/WebAssembly target and Trunk: `trunk serve`, `trunk build`, `cargo check --target wasm32-unknown-unknown`, `cargo test`, and `python3 -m unittest discover -s tests -v` (asset inventory, references, SVG safety and iOS icon sizes). No full UI or device acceptance test has been completed yet. Outstanding design/data gaps include cross-article comment history, thought edit/delete and replies/likes, and production editorial summary/viewpoint contracts.

Project scope, milestones, decisions and unresolved handoff questions are tracked in `.agents/`.
