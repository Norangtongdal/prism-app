---
project: prism-ui
created: 2026-10-19
updated: 2026-10-19
---

# Implementation handoff

## Read this first

This is the starting point for a **new implementation session**, not a claim that the product UI is already built. Read `README.md`, `.agents/{GOAL,PLAN,TODO,PROGRESS,DECISION,MEMORY}.md`, and `git status --short --branch` before editing. The 2026-10-19 Figma/asset/documentation update is **uncommitted** on `main` (tracking `origin/main` at `5491356`): modified documents, `index.html`, `styles.css`, `src/app.rs`, desktop/iOS icons; deleted `public/prism-symbol.svg`; untracked `public/brand/` and `tests/`. These are intentional existing work. Do **not** reset, clean, overwrite, or assume that `HEAD` contains the new assets. Recheck this status on entry because it may change between sessions. Do not commit or push without the user's request/approval.

## Source of truth and coverage

- Final design: [Prism design handoff](https://www.figma.com/design/kJ0dQTLBozbP1P5T2S0FQo/Prism-%EB%94%94%EC%9E%90%EC%9D%B8_%EC%A0%84%EB%8B%AC%EC%9A%A9), file key `kJ0dQTLBozbP1P5T2S0FQo`. Do not use the earlier three-color `brand kit` as the current logo or palette.
- Pages: `Handoff` `38:4393` (developer notes, tokens, unresolved contracts), `component` `38:4392` (Foundations, Icons, Brand & System, Controls, Content), `Prism UI` `3:311` (actual screens). See the section-to-node table in `README.md:15-25` before implementing each section.
- Screen groups: 01 splash/onboarding `41:4346`; 02 signed-in/out home `13:186`; 03 category/sort/search `14:670`; 04 briefing/perspectives/sources `18:1707`; 05 start/login/interests/terms `25:2206`; 06 saved issues/comments/thought records/details `31:2858`; 07 loading/network errors/empty/dialog `35:3639`. Inspect the actual Figma nodes and handoff for each screen and interaction; these labels are a map, not an implementation specification.
- Baseline: iPhone 393×852, safe areas, Pretendard, blue/500 `#6478FF`, blue/100 `#DCEBFF`, 20px horizontal spacing, minimum 44px touch targets, 52px buttons. Some Figma text styles use placeholder Noto Sans KR: retain specified type sizing/leading but use bundled Pretendard. Treat sample names, counts, media, and links as **fictional**, not production API data.
- `DEC-001` in `.agents/DECISION.md` records the authoritative design decision; `.agents/TODO.md` holds the outstanding work. The user chose TODO↔Issue mode `balanced`; the repository currently has no root `AGENTS.md` recording it.

## What exists in the repository

- Frontend: Tauri 2 + Leptos 0.8 CSR + Trunk. `src/app.rs` is a **greeting prototype**, not Figma onboarding or a working product flow; `src-tauri/src/lib.rs` only registers the `greet` command. `styles.css` supplies local Pretendard, new brand tokens, and initial responsive/safe-area styling. `index.html` loads the frontend; `src-tauri/tauri.conf.json` wires the Tauri build and icons.
- `public/brand/`: Figma-exported symbol, wordmark, lockup, 11 character poses, spinner, and 74 SVG icons (68 outline + 6 filled). `public/fonts/PretendardVariable.woff2` is bundled. The logo is raster-backed with a light opaque background; do not present it as a transparent vector or draw an invented replacement. The 18 iOS icon catalog slots and Tauri desktop icons have been regenerated from it.
- `tests/test_brand_assets.py` checks asset inventory, local image references, SVG safety, and iOS icon dimensions; **it does not test screen interactions**. No Rust UI tests currently exist.

## Next-session execution order

1. Reconcile the uncommitted tree and read the documents above. Confirm the user wants implementation of the entire `Prism UI` flow or an explicitly bounded first slice; never silently reinterpret a full request as a mockup. For a bounded start, section 01 splash/onboarding is the first group in `.agents/PLAN.md:26`, but that ordering is **not** permission to omit sections 02–07 if the user requests them.
2. Review Handoff/product unknowns before defining domain states, navigation, and persistence: authentication/terms, notification and rewards behavior, recommendation/data-source contracts, and production rights/sources for social symbols and example photos. Ask the user for decisions when needed; mark explicitly deferred components instead of inventing behavior. Prototype links are not a backend specification.
3. Implement from types/state and pure navigation/validation logic through I/O adapters to screen entry points. Preserve the existing asset update and keep effects at boundaries. Replace or clearly retire the greeting prototype when implementing the real entry flow; do not relabel `greet` as sign-in. Handle command errors and malformed responses without the existing `unwrap()` calls (`src/app.rs:35-37`).
4. Build/test each vertical slice with a deterministic success and failure case; then validate the full requested flow and iOS simulator/device UI, safe areas, text rendering, controls, and bundled icon. Update the six living `.agents/` documents when their respective subject changes.

## Verification and known risks

Last reported checks after the asset update (2026-10-19): `trunk build`, `cargo check --target wasm32-unknown-unknown`, `cargo clippy --all-targets --target wasm32-unknown-unknown -- -D warnings`, `cargo test`, `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s tests -v` (4 passing tests), and `git diff --check` passed. **Run them again in the new session**; this is historical evidence, not a guarantee about the current tree. `cargo test` ran 0 tests, and Cargo warned that profiles in the non-root `src-tauri/Cargo.toml` are ignored. No iOS simulator/device check or full screen E2E success/failure check has run.

Outstanding issues: `src-tauri/tauri.conf.json:21-23` has `csp: null` (pre-existing; assess before shipping any untrusted content); the current greet bridge can panic on failed/invalid output; raster logo transparency/vector master and third-party asset rights are unresolved. See `.agents/TODO.md:11-26` for acceptance criteria. Do not treat passed asset tests or a browser build as iOS product acceptance.
