---
project: prism-ui
created: 2026-10-19
updated: 2026-10-21
---

# Implementation handoff

## Read this first

Read `README.md`, `.agents/{GOAL,PLAN,TODO,PROGRESS,DECISION,MEMORY}.md`, and `git status --short --branch` before changing anything. The last observed checkout (2026-10-21) was clean on `feat/basic` at `6d7a5f4`, tracking `origin/feat/basic`; this is historical context, not permission to assume the next checkout is unchanged. Existing brand, screen, and icon changes are committed in this checkout. Never reset, clean, overwrite, or commit/push unrelated user work.

Follow the current global `AGENTS.md` issue-driven workflow: work on a branch in the **current checkout**, not a separate worktree. `/work-issue N` creates or switches to its issue branch here; do not switch branches over uncommitted changes—stop and let the user commit, stash, or abort. If already on the issue branch, continue in place. The workflow ends with PR merge/versioning and branch cleanup, not worktree cleanup. This handoff does not supersede the global policy. No root `AGENTS.md` exists in this repository; TODO↔Issue mode `balanced` is recorded in `.agents/TODO.md`.

## Design and product contracts

- Design source: [Prism design handoff](https://www.figma.com/design/kJ0dQTLBozbP1P5T2S0FQo/Prism-%EB%94%94%EC%9E%90%EC%9D%B8_%EC%A0%84%EB%8B%AC%EC%9A%A9), file key `kJ0dQTLBozbP1P5T2S0FQo`; pages `Handoff` `38:4393`, `component` `38:4392`, and `Prism UI` `3:311`. See `README.md:15-25` for section-to-node mapping. Inspect actual nodes; labels and prototype links do not specify backend behavior.
- Sections: 01 splash/onboarding `41:4346`; 02 home `13:186`; 03 categories/search `14:670`; 04 briefing/sources `18:1707`; 05 account/interests/terms `25:2206`; 06 saved/comments/thought records `31:2858`; 07 loading/errors/empty/dialogs `35:3639`.
- Baseline: iPhone 393×852, safe areas, Pretendard, `#6478FF` and `#DCEBFF`, 20px horizontal spacing, minimum 44px touch targets, 52px buttons. Figma's sample people, counts, media, and links are fictional.
- `DEC-001` covers Figma assets; `DEC-002` covers the research API and product contract. Only article title, publisher, category, URL, and publication date are stored/displayed; no article body, synthesized summary, or verified opposing-stance claim. Naver news search and Kakao web search for Daum links require provider credentials. Terms, notifications, and rewards are explicitly mock-only; SSO is button-only. Email/password accounts omit email verification and recovery by user decision.

## Current implementation

- Tauri 2 + Leptos 0.8 CSR + Trunk frontend: `src/app.rs` composes all seven screen groups from `src/screens/{onboarding,home,explore,briefing,account,saved,states}.rs` and activity views in `src/records.rs`; `src/types.rs`, `src/core.rs`, and `src/api.rs` hold schema, pure transitions, and the HTTP adapter. The old greeting prototype is no longer the UI entry flow. `src-tauri/tauri.conf.json` has a restrictive **localhost-development** CSP, not a configured production API origin.
- Sibling `../prism-api` is separate from this Git repository: Docker Compose, Python standard-library HTTP API, SQLite, and provider-specific metadata ingestion. Its README describes required environment variables and endpoints. Do not commit secrets or assume an empty feed means provider access works.
- `public/brand/` holds Figma-exported raster logos, character images, spinner, and SVG icons; fonts and Tauri/iOS icon slots are bundled. The logo has an opaque light raster background, not a transparent vector master.
- Automated checks cover Rust logic, HTTP API behavior, and asset safety but **not** pixel accuracy, device rendering, or full user journeys. The most recent documented implementation checks and known blockers are in `.agents/PROGRESS.md`; rerun checks on the current tree.

## Next steps and verification

1. Start with the unresolved acceptance criteria in `.agents/TODO.md:11-29`. Preserve the metadata-only contract rather than inventing summaries or article claims. Complete missing activity endpoints only after confirming their behavior and authorization rules.
2. Obtain a running Docker engine and provider credentials through environment configuration (never in source); verify actual news metadata ingestion and API success/failure paths. For iOS or hosted use, provision a reachable HTTPS API origin and configure frontend `PRISM_API_URL`, CSP, and API CORS together.
3. Validate all requested Figma states on an iOS simulator/device, including safe areas, bundled icons, text, controls, keyboard/accessibility, and a success and failure path. Confirm the 8-design/5-API category mismatch and remaining dialog/new-issue behavior explicitly.
4. Re-run `CARGO_INCREMENTAL=0 cargo clippy -p prism-ui --all-targets --target wasm32-unknown-unknown -- -D warnings`, `CARGO_INCREMENTAL=0 cargo test -p prism-ui`, `CARGO_INCREMENTAL=0 trunk build`, app and sibling API Python test suites, `docker compose config --quiet` under `../prism-api`, and `git diff --check`. A valid Compose configuration is not proof that a container ran. Report all residual gaps rather than declaring the product complete.
