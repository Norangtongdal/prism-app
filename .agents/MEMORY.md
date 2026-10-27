---
project: prism-ui
created: 2026-10-08
updated: 2026-10-27
---

# Memory

## Patterns

- API와 앱은 최종 Figma taxonomy를 동일한 순서로 유지한다: 정치, 사회, 경제, 국제, 환경, 과학·기술, 교육, 문화 (앱 DEC-010, parent DEC-009). Daum environment/education mapping이 검증되기 전 selectable-but-unmapped로 둔다.
- 기사 본문 수집·D1 저장 및 OpenRouter 기사/이슈 요약은 확정된 목표지만 아직 구현되지 않았다. 현재 API runtime은 migration 전 metadata-only 상태다 (`../.agents/HANDOFF.md`).
- 최종 전달용 Figma 파일 ID는 `tTZI0OhLwdCGmbT7RSi0Si`; Handoff `38:4393`, component `38:4392`, Prism UI `3:311`이다. 최신 화면 섹션 9개는 README 표에서 관리한다. 공용 CSS 변수는 `design-system.css`, 공유 컴포넌트 CSS는 `components.css`, Leptos primitives는 `src/components.rs`와 해당 하위 모듈에 둔다. 모든 Figma 색 조합을 그대로 유지하는 사용자의 일괄 대비 예외 결정은 DEC-009를 따른다.
- 컴포넌트의 `Logo/*` 이미지, `Character/*` 이미지, `Icon/*` SVG를 `public/brand/`에 보관한다. Tauri 번들 아이콘은 동일한 심볼에서 여러 크기로 만든다.
- iOS/macOS session token은 `keyring` Apple-native Keychain backend의 exact pin `=3.6.3`을 사용한다. 토큰 저장 외의 Web Storage 사용을 피하고, logout/401 삭제 시 기대 토큰과 현재 Keychain 값이 같은지 비교해 새 세션의 키를 지우지 않도록 한다 (DEC-007).
- CSS 기본 서체는 로컬 Pretendard 가변 WOFF2다. 디자인 원본에서 임시 서체가 보이면 크기/줄높이를 유지하고 서체만 Pretendard로 맞춘다.
- Phase 1 frame capture fixtures use `?prism-frame=<id>`; parser and entry routing are compiled only with `debug_assertions`. Keep debug fixtures free of API/session traffic and never place email credentials or tokens in the query.

## Heuristics

- 브랜드 갱신 시 헤더 이미지, 버튼 아이콘, 앱 번들 아이콘, iOS asset catalog까지 함께 확인한다.
- 디자인 예시 숫자·사람·이미지는 실제 데이터 모델·계약으로 승격하지 않는다.
- 세션별 API 응답과 Keychain 삭제는 요청 시작 시점의 세션 generation/token을 검증한다. 늦게 도착한 401이나 logout 작업이 교체된 계정을 종료하지 않도록 한다.

## Anti-patterns

- 과거 brand-kit의 보라/핑크/라임 삼각형을 새 전달용 디자인의 로고로 재사용하지 않는다.
- SVG 파일 안에 이미지가 임베드된 경우 벡터 원본이라고 표기하지 않는다.
- Figma 프로토타입 링크만으로 인증, 추천, 알림 기능의 서비스 동작을 확정하지 않는다.

## Gotchas

- Figma `Logo/Symbol`은 흰색에 가까운 불투명 배경을 포함한다. 어두운 배경의 투명 자산으로 그대로 사용하면 사각 배경이 보인다.
- UI 텍스트 스타일의 일부는 원본에서 임시 Noto Sans KR이다. 현재 코드에 번들된 Pretendard와 파일 내부 서체를 구분한다.
- 이전 앱 환영/인사 명령은 Figma 제품 흐름이 아니라 초기 프로토타입이다.
- Vitest/workerd의 Argon2id wall benchmark(~93ms)는 production GraphQL CPU P99(~1.46s)보다 약 15배 낮았다. 암호화 비용 판단에는 `workersInvocationsAdaptive`의 `cpuTimeP99`를 사용하고, smoke window 안에 dummy-login 요청을 포함한다.

## Environment Notes

- Tauri 2 + Leptos CSR + Trunk, Rust wasm32 대상. `cargo check --target wasm32-unknown-unknown`, `cargo test`로 정적 검사한다.
- API는 형제 디렉터리 `../prism-api`의 Cloudflare Worker + D1이다. 운영 origin은 `https://prism.bdev.io`, 로컬은 `wrangler dev --port 8787`이며 API 제공자 자격증명이 없으면 기사 목록은 비어 있다.
- 비밀번호 해시는 `node:crypto` scrypt `N=2^15,r=8,p=3`, keylen 32, salt 16 bytes, maxmem 64 MiB를 쓴다. KDF limiter는 정규화된 이메일 SHA-256 digest별 key를 쓰고, 기존 D1 IP 제한을 유지한다. limiter 실패는 fail-closed다; 분산된 계정/IP의 aggregate KDF 공격 부하는 잔여 위험이며 Cloudflare binding은 근사·eventually consistent하다.
- Release profile은 workspace root `Cargo.toml`에 둔다. CI에서 action은 major tag로 고정하고 native credentials 없이 Rust/WASM/Python 검사를 수행한다.
- `src-tauri/tauri.conf.json`의 데스크톱 아이콘 경로와 `src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset/Contents.json`의 iOS 슬롯을 함께 갱신한다.
- TODO↔Issue 모드 `balanced`는 사용자 결정이다. 루트 `AGENTS.md`는 현재 없다.
