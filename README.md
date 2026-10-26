# Prism

Prism is an iOS-oriented Tauri 2 + Leptos application. Sections 01–07 are split into individual components under `src/screens/` and connected to a local API in the sibling `../prism-api` directory. The UI includes onboarding, guest/member home, category-only browsing and search, metadata-only briefing/source links, account/interests, saved issues/records, and loading/error/empty/dialog states. This is not a pixel-accurate or device-validated realization of every design state.

## Design source

[Prism design handoff](https://www.figma.com/design/kJ0dQTLBozbP1P5T2S0FQo/Prism-%EB%94%94%EC%9E%90%EC%9D%B8_%EC%A0%84%EB%8B%AC%EC%9A%A9) (reviewed 2026-10-19) has three pages:

| Page | Figma node | Contents |
| --- | --- | --- |
| Handoff | `38:4393` | Developer board: typography, tokens, assets, prototype flows, open questions and screen mapping. |
| component | `38:4392` | Foundations, 74 icons, Brand & System, Controls and Content. |
| Prism UI | `3:311` | Splash/onboarding; home; categories/search; briefing; authentication/interests/terms; activity/thought records; loading/error/empty/dialog states. |

Prism UI screen sections (the source of truth for subsequent implementation):

| Section | Figma node | Screen/state group |
| --- | --- | --- |
| 01 | `41:4346` | Splash and three onboarding steps. |
| 02 | `13:186` | Home, signed-in and signed-out. |
| 03 | `14:670` | Categories, sorting and search. |
| 04 | `18:1707` | Briefing, perspectives and sources. |
| 05 | `25:2206` | Start, login, interests and terms. |
| 06 | `31:2858` | Saved issues, comments, thought records and details. |
| 07 | `35:3639` | Loading, network errors, empty states and dialogs. |

The handoff specifies a 393×852 iPhone reference, Pretendard (the Figma file currently uses placeholder Noto Sans KR in some text styles), `#6478FF` as blue/500, `#DCEBFF` as blue/100, 20px horizontal padding, 44px minimum touch targets, and 52px buttons. Do not treat sample names, counts, media, or links as production data. The previous three-color triangle logo and palette belong to an older brand-kit file, not this handoff.

## Assets

- `public/brand/prism-symbol.png`, `prism-wordmark.png`, `prism-lockup.png`: exported from Figma Brand & System `Logo/*` components; the symbol contains its original light raster background, not transparent vector geometry.
- `public/brand/character-*.png` (11 poses) and `spinner.png`: exported from the same Figma components and resized for application delivery. The original Figma source is authoritative for re-export.
- `public/brand/icons/*.svg`: 74 Figma `Icon/*` components (68 outline + 6 filled). These icons are attributed as Lucide-derived in the handoff; review [Lucide's license](https://lucide.dev/license) when distributing derivative assets. Individual SVGs retain the original component colors; apply semantic color tokens if converted to inlined icons later.
- `public/fonts/PretendardVariable.woff2`: already bundled and loaded by `styles.css`.
- `src-tauri/icons/*` and `src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset/*`: generated at their existing sizes from the new Figma symbol, including `.ico`, `.icns`, and iOS marketing icon. The iOS icon is opaque as required.

The exported logo is raster-backed even when Figma offers an SVG wrapper. Use a designer-provided true vector master for a resolution-independent logo; do not trace the raster and claim it is the original vector. Social brand symbols and example photo media are not bundled: their usage rights and production sources require separate confirmation.

## Develop and verify

The Prism API is deployed as a TypeScript Cloudflare Worker at `https://prism.bdev.io`, backed by D1; its source and local development instructions are in `../prism-api/README.md`. Run `npx wrangler dev --port 8787` there for local API development (apply the local D1 migration first). The app defaults to the hosted HTTPS origin; compile-time `PRISM_API_URL` remains available. The production CSP permits only `https://prism.bdev.io`; Tauri `devCsp` additionally permits `http://127.0.0.1:8787`. The Worker CORS allowlist covers `tauri://localhost`, `https://tauri.localhost`, `http://tauri.localhost`, and Trunk's `http://localhost:1420`. Provider credentials are not deployed, so the feed remains empty until configured. With Rust/WebAssembly target and Trunk: `trunk serve`, `trunk build`, `cargo check --target wasm32-unknown-unknown`, `cargo test`, and `python3 -m unittest discover -s tests -v` (asset inventory, references, SVG safety and iOS icon sizes). No full UI or device acceptance test has been completed yet. Outstanding design/data gaps include cross-article comment history, thought edit/delete and replies/likes, editorial summaries and verified viewpoint claims (not generated from link metadata), and the Figma eight-category versus API five-category mismatch.

Project scope, milestones, decisions and unresolved handoff questions are tracked in `.agents/`.
