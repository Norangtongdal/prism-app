---
project: prism-ui
created: 2026-10-08
updated: 2026-10-19
---

# Memory

## Patterns

- 최종 전달용 Figma 파일 ID는 `kJ0dQTLBozbP1P5T2S0FQo`; 최상위 페이지는 Handoff `38:4393`, component `38:4392`, Prism UI `3:311`이다. 화면 섹션 노드 `01`~`07`은 README 표에 정리한다.
- 컴포넌트의 `Logo/*` 이미지, `Character/*` 이미지, `Icon/*` SVG를 `public/brand/`에 보관한다. Tauri 번들 아이콘은 동일한 심볼에서 여러 크기로 만든다.
- CSS 기본 서체는 로컬 Pretendard 가변 WOFF2다. 디자인 원본에서 임시 서체가 보이면 크기/줄높이를 유지하고 서체만 Pretendard로 맞춘다.

## Heuristics

- 브랜드 갱신 시 헤더 이미지, 버튼 아이콘, 앱 번들 아이콘, iOS asset catalog까지 함께 확인한다.
- 디자인 예시 숫자·사람·이미지는 실제 데이터 모델·계약으로 승격하지 않는다.

## Anti-patterns

- 과거 brand-kit의 보라/핑크/라임 삼각형을 새 전달용 디자인의 로고로 재사용하지 않는다.
- SVG 파일 안에 이미지가 임베드된 경우 벡터 원본이라고 표기하지 않는다.
- Figma 프로토타입 링크만으로 인증, 추천, 알림 기능의 서비스 동작을 확정하지 않는다.

## Gotchas

- Figma `Logo/Symbol`은 흰색에 가까운 불투명 배경을 포함한다. 어두운 배경의 투명 자산으로 그대로 사용하면 사각 배경이 보인다.
- UI 텍스트 스타일의 일부는 원본에서 임시 Noto Sans KR이다. 현재 코드에 번들된 Pretendard와 파일 내부 서체를 구분한다.
- 이전 앱 환영/인사 명령은 Figma 제품 흐름이 아니라 초기 프로토타입이다.

## Environment Notes

- Tauri 2 + Leptos CSR + Trunk, Rust wasm32 대상. `cargo check --target wasm32-unknown-unknown`, `cargo test`로 정적 검사한다.
- 로컬 연구 API는 형제 디렉터리 `../prism-api`의 Python 표준 라이브러리 + SQLite다. API 키가 없으면 기사 목록은 비어 있으며, Docker 엔진이 실행되지 않으면 compose 구성 검사만 가능하다.
- `src-tauri/tauri.conf.json`의 데스크톱 아이콘 경로와 `src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset/Contents.json`의 iOS 슬롯을 함께 갱신한다.
- TODO↔Issue 모드 `balanced`는 사용자 결정이다. 루트 `AGENTS.md`는 현재 없다.
