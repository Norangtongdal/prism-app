# Prism

Prism is an iOS-oriented Tauri 2 + Leptos application. Screens are split into components under `src/screens/` and use the sibling `../prism-api` where available. Phase 1 implements the final Figma start/login journey. Phase 2 Home is implemented from Figma section `4091:13920`; its member cursor, guest device timestamp, all-issue count, update timing, and recommendation contract are in `.agents/DECISION.md` DEC-012. Phase 3 Search is implemented from Figma section `4091:13925` and reuses the Home IssuePost card. Phase 4 Briefing is implemented from Figma section `4091:13928` (IA08–10, M04 sources sheet). Phase 5 Comments is implemented from Figma section `4091:13932` (38 frames). Sections 06–09 remain follow-up work.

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

### Phase 5 Comments debug fixtures (debug builds only)

Section `4091:13932` frames are available with the same `?prism-frame=<id>` route; sample thread copy is debug-only and absent from release WASM. Live Comments use `/v1/issues/:id/comments`.

| Figma frame | Query |
| --- | --- |
| `4010:4448` default | `comments-default` |
| `4011:4707` hidden expanded | `comments-hidden-expanded` |
| `4011:5082` guest | `comments-guest` |
| `4011:5281` empty | `comments-empty` |
| `4011:5478` loading | `comments-loading` |
| `4011:5718` error | `comments-error` |
| `4072:13346` deleted placeholder | `comments-deleted-placeholder` |
| `4038:10084` url posted | `comments-url-posted` |
| `4011:4977` sort menu | `comments-sort-menu` |
| `4046:12532` sort diverse | `comments-sort-diverse` |
| `4011:5021` filter sheet | `comments-filter-sheet` |
| `4015:5788` profile | `comments-profile` |
| `4020:5875` replies default | `replies-default` |
| `4072:13572` replies original deleted | `replies-original-deleted` |
| `4072:13770` replies unavailable | `replies-unavailable` |
| `4028:8359` compose empty | `compose-empty` |
| `4028:8437` compose typing | `compose-typing` |
| `4028:8515` compose phrase applied | `compose-phrase-applied` |
| `4029:10536` compose tone suggestion | `compose-tone-suggestion` |
| `4028:8593` compose suggestion applied | `compose-suggestion-applied` |
| `4028:8677` compose posting | `compose-posting` |
| `4028:8756` compose failed | `compose-failed` |
| `4028:8843` compose posted | `compose-posted` |
| `4028:8275` compose m01 draft | `compose-m01-draft` |
| `4072:13722` compose leave | `compose-leave` |
| `4029:10616` m07 phrases | `m07-phrases` |
| `4023:7673` reply empty | `reply-empty` |
| `4023:7998` reply phrase applied | `reply-phrase-applied` |
| `4041:9711` menu others | `menu-others` |
| `4041:9752` menu mine | `menu-mine` |
| `4041:9821` edit active | `edit-active` |
| `4041:10105` edit done | `edit-done` |
| `4041:10386` delete confirm | `delete-confirm` |
| `4041:10459` delete done | `delete-done` |
| `4042:11032` report reasons | `report-reasons` |
| `4042:11127` report done | `report-done` |
| `4042:11357` block confirm | `block-confirm` |
| `4042:11399` block done | `block-done` |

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

## Develop and verify

The Prism API is deployed as a TypeScript Cloudflare Worker at `https://prism.bdev.io`, backed by D1; its source and local development instructions are in `../prism-api/README.md`. App/API categories now share the final Figma contract `정치, 사회, 경제, 국제, 환경, 과학·기술, 교육, 문화` (app DEC-010, parent DEC-009). Daum `환경` and `교육` remain selectable but unmapped until a reliable permitted source is verified. Run `npx wrangler dev --port 8787` there for local API development (apply the local D1 migration first); remote/production migrations require separate explicit approval. The app defaults to the hosted HTTPS origin; compile-time `PRISM_API_URL` remains available. The production CSP permits only `https://prism.bdev.io`; Tauri `devCsp` additionally permits `http://127.0.0.1:8787`. The Worker CORS allowlist covers `tauri://localhost`, `https://tauri.localhost`, `http://tauri.localhost`, and Trunk's `http://localhost:1420`. Provider credentials are not deployed, so the feed remains empty until configured. With Rust/WebAssembly target and Trunk: `trunk serve`, `trunk build`, `cargo check --target wasm32-unknown-unknown`, `cargo test`, and `python3 -m unittest discover -s tests -v` (asset inventory, references, SVG safety and iOS icon sizes). No full UI or device acceptance test has been completed yet. Outstanding design/data gaps include cross-article comment history, thought edit/delete and replies/likes, and production editorial summary/viewpoint contracts.

Project scope, milestones, decisions and unresolved handoff questions are tracked in `.agents/`.
