---
project: prism-ui
created: 2026-10-08
updated: 2026-10-29
current_phase: 4
---

# Plan

## Context / Problem / Goal / Non-Goals / Constraints

- **Context**: 최종 전달용 Figma에 `Handoff`, `component`, `Prism UI` 3개 페이지가 있다(README의 노드 ID 참고).
- **Problem**: 기존 앱은 환영 화면만 표시했다. 현재 기초 화면과 로컬 API는 연결했으나 디자인 전체 상태와 기기 검증은 남았다.
- **Goal**: Figma 원본에 맞춰 iOS 화면, 앱/API 흐름, 인증 보안, 접근성을 단계적으로 구현·검증한다.
- **Non-Goals**: 알림·보상·약관 MockUp을 실제 서비스로 표기하거나 API가 제공하지 않는 콘텐츠를 생성하지 않는다.
- **Constraints**: Tauri 2/Leptos, Pretendard, iPhone 393×852 기준, 안전 영역, 44px 터치 타깃, 52px 버튼; 원본이 래스터인 로고를 벡터라고 표기하지 않는다.

## Approach

기존 삼각형 SVG를 재착색하는 접근과 Figma의 `Logo/*`, `Character/*`, `Icon/*` 컴포넌트를 직접 내보내는 접근을 비교했다. 후자는 실제 형상·그라디언트·아이콘 구성을 보존하므로 선택했다(DEC-001). 현재 환영 화면의 브랜드 적용은 완료했으나, 제품 화면 전환은 별도 단계다.

## Phases

0. **완료 — 공용 디자인 기반**: 최종 Figma의 의미 기반 컬러/타이포그래피/간격/반경/그림자 토큰과 재사용 Leptos primitives를 추가했다. 기존 화면은 온보딩 Primary 버튼만 기반 컴포넌트로 연결했고, 화면별 재설계와 기기 시각 비교는 후속 범위다.
0.1. **완료 — 앱/API Figma category contract**: 앱·API 분류를 정치·사회·경제·국제·환경·과학·기술·교육·문화로 교체하고 API migration `0008_figma_categories.sql`을 로컬 D1에만 적용했다 (app DEC-010, parent DEC-009).
**Redesign Phase 1 (시작·로그인, feature 구현 완료)**: 최종 Figma 섹션 `4091:13913`의 13개 화면 상태와 debug-only 진입점을 구현했다. IA02 이메일 화면 뒤에 기존 비밀번호 API를 쓰는 추가 암호 입력 단계를 두고 SSO는 notice-only로 유지한다 (DEC-011). develop 병합/검증은 progress에 기록한다.
1. **완료 — 디자인 확인**: 세 페이지와 화면/상태, 토큰, 컴포넌트, 미정 항목 목록화.
2. **완료 — 브랜드 자산·문서 동기화**: 공개 이미지/아이콘 및 번들 앱 아이콘 교체, 문서 갱신, 정적 빌드·테스트.
3. **완료 — 앱/API P4 구현**: plain-text AI 기사·이슈 요약, `GET /v1/issues` 비교 화면, 20개 단위 pagination, Keychain session restore/401 처리, API error mapping, 다이얼로그 focus/scroll 처리를 구현했다(DEC-007). 자동 테스트와 WASM 검사 통과.
4. **진행 — 기기 검증**: iOS/macOS의 실제 Keychain 저장·복원·삭제, VoiceOver/키보드 focus, 배경 scroll lock, 성공·실패 사용자 흐름을 시뮬레이터/기기에서 확인한다.

5. **완료 — P5 운영 자동화**: Actions CI에서 workspace test, wasm check, wasm Clippy와 Python unittest를 실행하고, release profile을 Cargo workspace root로 옮겼다. 이는 기기 수용 검증을 대체하지 않는다.
6. **진행 — Figma 충실도 패스**: 사용자 요청(그림자·폰트 조화)에 따라 섹션·컴포넌트 노드 ID 근거로 CSS/마크업 충실도를 수정하는 패스다(DEC-013~015). 브리핑·댓글·지도·온보딩·검색·공통(다이얼로그/배지/칩)까지 완료했고, 브랜치 `fix/figma-sheet-shadow`(fdfb49d 기반 14커밋, 로컬 전용)에서 독립 재검토를 기다린다. compose 작성 바·활동 구조(IA19~21) 등 렌더 재작성 수반 항목은 TODO에 남았다. 기기 수용 검증(Phase 4)을 대체하지 않는다.

## Milestones

| Milestone | Target | Status |
| --- | --- | --- |
| 최종 Figma 3개 페이지 검토 | 2026-10-19 | done |
| 로고/캐릭터/아이콘과 문서 동기화 | 2026-10-19 | done; iOS device verification remains |
| P4 앱/API 계약 구현 | 2026-10-27 | 완료; 자동화 검증 통과 |
| iOS/macOS 실제 화면·Keychain 검증 | 미정 | pending; 기기 테스트 제외 |
| P5 CI 및 Cargo workspace 경고 제거 | 2026-10-27 | 완료; 자동 검증 통과 |
| Phase 0 공용 디자인 기반 | 2026-10-27 | 완료; 앱 자동 검증 및 develop 병합 기록은 PROGRESS 참조 |
