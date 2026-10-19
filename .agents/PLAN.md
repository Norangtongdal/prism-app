---
project: prism-ui
created: 2026-10-08
updated: 2026-10-19
current_phase: 3
---

# Plan

## Context / Problem / Goal / Non-Goals / Constraints

- **Context**: 최종 전달용 Figma에 `Handoff`, `component`, `Prism UI` 3개 페이지가 있다(README의 노드 ID 참고).
- **Problem**: 기존 앱은 환영 화면만 표시했다. 현재 기초 화면과 로컬 API는 연결했으나 디자인 전체 상태와 기기 검증은 남았다.
- **Goal**: 자산·문서를 Figma 원본으로 동기화한 뒤 iOS 화면과 동작을 단계적으로 구현·검증한다.
- **Non-Goals**: 알림·보상·약관 MockUp을 실제 서비스로 표기하거나 기사 본문·요약을 수집하지 않는다.
- **Constraints**: Tauri 2/Leptos, Pretendard, iPhone 393×852 기준, 안전 영역, 44px 터치 타깃, 52px 버튼; 원본이 래스터인 로고를 벡터라고 표기하지 않는다.

## Approach

기존 삼각형 SVG를 재착색하는 접근과 Figma의 `Logo/*`, `Character/*`, `Icon/*` 컴포넌트를 직접 내보내는 접근을 비교했다. 후자는 실제 형상·그라디언트·아이콘 구성을 보존하므로 선택했다(DEC-001). 현재 환영 화면의 브랜드 적용은 완료했으나, 제품 화면 전환은 별도 단계다.

## Phases

1. **완료 — 디자인 확인**: 세 페이지와 화면/상태, 토큰, 컴포넌트, 미정 항목 목록화.
2. **완료 — 브랜드 자산·문서 동기화**: 공개 이미지/아이콘 및 번들 앱 아이콘 교체, 문서 갱신, 정적 빌드·테스트.
3. **진행 — 화면·API 구현**: 01~07을 각각의 `src/screens/` 컴포넌트로 분리하고 `../prism-api` 로컬 데이터/인증/출처 링크에 연결했다. 탐색 분야 단독 조회, 검색 길이 계약, 요청 순서, 공통 상태/다이얼로그는 검증했다. 디자인 개별 상태·API 미지원 기록 기능·페이지네이션·기기 수용 테스트 보강이 남았다(DEC-002).
4. **대기 — 기기 검증**: Docker 실행 및 iOS 시뮬레이터/기기에서 크기·안전 영역·서체·자산·성공/실패 흐름 확인.

## Milestones

| Milestone | Target | Status |
| --- | --- | --- |
| 최종 Figma 3개 페이지 검토 | 2026-10-19 | done |
| 로고/캐릭터/아이콘과 문서 동기화 | 2026-10-19 | done; iOS device verification remains |
| 제품 화면·상태 구현 | 미정 | partial; UI/API 기초 흐름 구현, 실제 콘텐츠·기기 검증 남음 |
| iOS 실제 화면 검증 | 미정 | pending |
