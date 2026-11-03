---
project: prism-ui
created: 2026-10-08
updated: 2026-11-03
---

# TODO

## Current Session

- [ ] 2026-11-03 — API 브랜치 통합(`feat/issue-archive` → develop, `feat/activity` fast-forward 선행)과 배포 후 실기기에서 아카이브 이슈 탭·상세·피드 무한 스크롤을 확인한다 — 원격/통합 작업은 승인 필요. DEC-022.
- [x] 2026-11-03 — 이슈 상세 issue-id 조회(`HomeContext.selected_issue` → `/v1/issues/{id}`), 캐시 briefing 매핑, `MAX_ITEMS` 10,000 상향, 단위 테스트 5건 추가; clippy/test/trunk/diff-check 통과 on `feat/issue-archive` / DEC-022.

- [x] 2026-11-01 — Simulator 시각 수용을 실행 완료: iPhone 17에서 커밋 상태(`a67a0b0`)로 6화면(home · briefing · comments · 의견 지도 · 내 활동 · 설정)을 재캡처하고 전부 콘텐츠 렌더를 육안 확인했다(`sim/final2/`). 흰 화면 원인(타 워크트리 스테일 trunk, devUrl 경로·쿼리로 인한 Tauri iOS 자산 프록시 파손)도 규명·해소했다. 잔여: 실기기 픽셀·접근성 검증과 IA19/20/21 노드 단위 대조는 아래 항목으로 유지.
- [x] 2026-11-01 — `@security` MEDIUM finding 종결: `IssueLookupTicket`이 세션 토큰까지 결속해 순수 토큰 변경(로그아웃·계정 전환) 후 늦은 조회 응답이 stale issue id를 게시하지 못하도록 수정(`a67a0b0`) + 회귀 테스트 추가.

- [ ] ASC export/upload 재개 — **재시도(35936eb 이후 두 번째 원실행)도 동일 차단**: Xcode 계정 세션 부재(No Accounts)와 Apple Distribution 인증서+개인키 부재가 **동시에** 남아 있음(login·System keychain 모두 0개). 재개 조건: Xcode GUI에서 ①ASC 계정 로그인 ②Manage Certificates에서 + Apple Distribution 생성(이 머신 CSR 필요 — 웹 생성 인증서는 개인키 없음) → 재시도 승인 → export → IPA 검증 → 1회 업로드. 원실행: `ios_020_export_ipa.*`, `ios_020_export_retry2.*`(exit=70, 동일 2 error), `ios_020_export_retry2_identities.txt`.
- [x] 2026-10-30 — 엔드포인트 컴파일 구성 증거 체인 완성: archive 커맨드 `env -u PRISM_API_URL` + option_env! 폴백 + prod/local wasm 문자열·해시 대조(prod는 bdev만, local은 local만, 해시 상이) + prod 재빌드 결정론(f6ccef59 재현). version 0.2.0 5소스+archive plist 최종 검증.
- [x] 2026-10-30 — 복귀 draft 복원 수정(마운트 draft=committed query, fixture 우선·typing 격리 유지) + 하니스 18/18(재제출 없는 복귀 렌더·input 동일성·첫 진입 빈 검색·복귀 후 load-more 성공/실패) + 전체 스윙 재통과. **수정 HEAD 4913383 운영 엔드포인트 iOS archive 재생성(원실행 보존) — 부모 final review 전 export/upload HOLD. 이전 archive 전부 obsolete.**
- [x] 2026-10-30 — 독립 리뷰 no-ship 2건 재현·수정: 카테고리 전용 검색 렌더+페이징(memo has_category 실값·가드 단일화·원시 query 키, 5/5), 폐기 화면 패닉 제거(부모 epoch 소유권+await 직후 screen 게이트, 13/13 — 수정 전 패닉/무반응 재현 확증). Home 탭 쿼리 리셋은 설계 동작으로 분류. **archive 2건(0aa5161·dfa8634) obsolete — 재아카이브 필수** / 35936eb.
- [x] 2026-10-30 — 독립 리뷰 no-ship 2건 재현·수정: 카테고리 전용 검색 렌더+페이징(memo has_category 실값·가드 단일화·원시 query 키, 5/5), 폐기 화면 패닉 제거(부모 epoch 소유권+await 직후 screen 게이트, 13/13 — 수정 전 패닉/무반응 재현 확증). Home 탭 쿼리 리셋은 설계 동작으로 분류. **archive 2건(0aa5161·dfa8634) obsolete — 재아카이브 필수** / 35936eb.
- [x] 2026-10-29 — 독립 리뷰 no-ship 2건 수정: 검색 요청 경로 단일 발원(`articles_search_path` — 페이지-1/load-more가 offset 외 동일 URL, 실측 6/6), load-more 완료의 소유권+문맥 게이트(Discard 시 spinner 포함 무기록, 실측 8/8), wasm-opt off 릴리스 아티팩트 스모크 7/7. **archive(0aa5161 트리)는 수정 이전 산출물로 업로드 금지 — 게이트 통과 후 수정 HEAD로 재아카이브 필수** / DEC-018.
- [x] 2026-10-29 — 0.2.0 릴리스 체크포인트: 5파일 버전 bump 일관성 검증, 전체 체크 통과, wasm-opt 빌드 결함 우회(data-wasm-opt=0, binaryen 123-133 검증 실패 기록), iOS `prism_iOS.xcarchive` 생성 + 코드서명/버전/export-compliance 증거. 업로드는 부모 검증 게이트 대기 (e956f85, cb3e5fb).
- [x] 2026-10-29 — 검색 load-more stale 응답 차단 완료(독립 리뷰 결함): 전체 요청 키 캡처(term+filter+sort+refresh+offset)와 성공/실패 양쪽 적용 전 단일 폐기 게이트, 순수 함수 회귀 테스트, route-hold 브라우저 증거 11/11(S1 성공-스테일 차단·S2 실패 무해·S3 대조 병합 유지) / DEC-016 원칙 적용.
- [x] 2026-10-29 — 댓글 POST 양 분기(연결/미연결)+reply 경로 근원 수정 완료: `CommentPostOutcome` 이중 계약 파싱 + `author_id` alias 중복 제거(연결 기사 GET 목록도 함께 복구), 고유 시드(기사 46 미연결/47 연결) 실브라우저 4/4, DB 확증(연결 답글 parent_id 영속·미연결 parent_id 드롭), 263e6fd 범위 과대 서술 정정 / DEC-017.
- [x] 2026-10-29 — Figma 충실도 패스 1차: 그림자 토큰화(시트/오버레이/메뉴), 미정의 `--prism-font-heading-20` 교체, 전역 600 정리, 30px pill+44px 타깃 패턴(DEC-014), 시트 닫기 계약 표준화(DEC-015), 다이얼로그/배지/설정 아이콘/톤 칩 수정 — `fix/figma-sheet-shadow` 14커밋, e2e 실측 증거 포함, 로컬 전용.
- [x] 2026-10-27 — Phase 2 Home Figma states, account/guest cursors, server-wide issue count, successful-load cursor update, interest-match reasons, API/app tests, and local-only migration complete; merged to develop / DEC-012.
- [x] 2026-10-27 — Phase 3 Search section 4091:13925 implemented: recent/empty/typing/results/no-results frames, Home IssuePost card reuse, 5 debug fixtures, API q tests; clippy warning-free follow-up (SORTS/sort_label/pagination dead code removed) on develop.
- [x] 2026-10-27 — Phase 4 Briefing section 4091:13928 implemented: collapsed/expanded/loading/related-error/unavailable/sources-sheet frames, tabs, perspectives, related cards, sources sheet; 6 debug fixtures; clippy warning-free.
- [x] 2026-10-28 — Phase 5 Comments live screen, API integration, AI budget/fallback, `edited_at`, draft flow, and 38 debug fixtures implemented on `feat/comments-live`; local migration only. Local develop fast-forward is part of this documentation rollout.
- [x] 2026-10-27 — Complete Phase 0 shared UI foundation on `feat/design-system`, run all five app checks, merge to `develop`, and return checkout to `develop`.
- [x] 2026-10-27 — Replace app/API category contract with Figma taxonomy, validate local migration, and merge both repos; no remote D1 migration / DEC-010.
- [x] 2026-10-27 — Implemented 13 Phase 1 frame states and debug fixtures on `feat/onboarding-auth`; feature commit `386beac` and aspect-ratio fix `eecb4d7` fast-forward merged, all five app checks pass on `develop` / DEC-011.

TODO↔Issue 모드: `balanced` (사용자가 지정, 아직 저장소 루트 `AGENTS.md`에는 기록하지 않음). 새 이슈 생성은 승인받고, 여기에는 기존 이슈 번호를 추측해 붙이지 않는다. 2026-10-29 신규 TODO 9건(아래 High Priority)은 `/ticket` 연동이 아직 이뤄지지 않았다 — balanced 모드에서는 신규 TODO가 티켓 절차를 거쳐야 하므로, 승인 후 `/ticket`로 연동하기 전까지 이 항목들은 미연결 상태임을 명시한다.

## High Priority

- [ ] Xcode 계정의 Team `SVRJUE76G4` App Store Connect 접근 오류를 해결한 뒤 기존 0.1.6 archive 업로드를 재시도한다 — `xcodebuild -exportArchive`에서 `Failed to Use Accounts`로 중단; version bump/rebuild 없이 업로드 성공 확인 후 ASC processing·Export Compliance·TestFlight 가용성을 별도 확인.

- [ ] `fix/figma-sheet-shadow`(3caa9ea..f533094) 독립 재검토를 통과시킨 뒤 사용자 승인을 받아 develop에 fast-forward-only 병합한다 — 재검토 범위 전체 hunk 분류와 병합 후 5가지 앱 체크 재실행 / DEC-013.
- [x] 2026-10-29 — 댓글 작성 바를 Figma CommentComposer 4009:539 구조로 재구성 완료(40px pill 성장형 필드+생각/전송 44px 타깃·36px 시각 pill, 다중 줄·제안·답글 흐름 보존, a4676e8) / DEC-014.
- [ ] 활동 화면(IA19 `31:2859`)의 저장 목록을 IssuePost(Saved=Yes) 카드 구조로 교체한다 — 타이틀 크기(`.activity h1` Title/20-Bold)는 2026-10-29 수정 완료; 남은 부분은 기존 article-card 소비처(saved-item) 정리와 저장 해제/빈 상태 흐름 보존이다. Figma 도구 재접근 후 행 노드 세부를 먼저 확인한다 / DEC-013.
- [ ] IA20(내 댓글)·IA21(생각 기록) 프레임과 구현을 노드 단위로 대조한다 — ThoughtItem `30:2846`, ActivityComment 변형 라인 대조 포함.
- [x] 2026-10-30 — 브리핑 출처 시트와 댓글 계열 시트에 Figma Sheet/Header(`10:260`) 핸들+44px 닫기를 공유 `.prism-sheet-*` 클래스로 통일 적용 완료(사용자 결정 "통일 적용") / DEC-015.
- [x] 2026-10-30 — 검색 필터 행(Figma `15:1522`, `category-filter`)을 구현 완료: `category_filter_label` + 기존 `home_context.category`/HomeOverlay 재사용.
- [x] 2026-10-29 — 라이브 댓글 플로우 전 경로 실브라우저 검증 완료(성공/실패/재시도/thought, 12/12, 고유 body로 이번 실행 직접 증명): 검증 중 live Composer `retryable` prop 누락(51e5064)과 댓글 POST 응답 파싱 결함(263e6fd)을 근원 수정.
- [x] 2026-10-29 — 검색 offset load-more 무한 GET 루프 근원 규명·수정 완료: 격리 재현 실측으로 writer=app.rs 전역 Effect(자기 완료의 offset 동일값 write가 재발화, src=app 마커 396/396)를 확정했고, 수정은 offset 채널 제거+요청 키 가드(DEC-016)다. load-more는 explore 로컬 소유로 복원(스냅샷 복원·실패 인라인 경고·fixture API 차단). 실브라우저 16/16(유휴 0 fetch, 20→23, 중복 제출 0회, 양 실패 경로 회복).
- [ ] 형제 API 저장소 문서 불일치를 정리권한자에게 전달한다 — `../prism-api/README.md:57`의 "원격 미적용" 목록이 `:98`(0014 운영 적용, pending 없음)과 모순된다(API 소유 문서).
- [ ] `lightbulb-filled.svg`를 선택 상태의 brand 아이콘으로 재익스포트를 디자이너에게 요청한다 — 현재 fill이 #262626이라 4007:384와 다르다.
- [x] 2026-10-30 — 데드 CSS 5건(`.chips` 3규칙, `.pill-button`, `.briefing-head`, `.briefing-header h1`, `.sources-updates`)을 src 사용처 0건 재감사 후 제거 완료.
- [ ] `.page h1`(28px)와 전역 `h1`(32px)의 Figma 출처를 확인한다 — 출처가 확인되면 스케일 값으로 정렬, 없으면 현행 유지 / DEC-013.
- [ ] `.page label`/`.ai-summary a`의 font-weight 600에 대한 Figma 프레임 근거를 확인한다 — 근거가 생기면 스케일 값으로 정렬, 없으면 유지 / DEC-013.
- [x] 2026-10-29 — 운영 D1 migration 상태 갱신: API 기록 기준 0009–0014가 운영에 적용됐다(0014는 승인·검증 백업·리허설 후 적용, `wrangler d1 migrations list --remote` pending 없음 — `../prism-api/README.md:98`, `../prism-api/.agents/PROGRESS.md:14`). 이전 "none applied remotely" 기록은 폐기된 과거 기록이었다. 이후 원격 작업은 개별 승인을 유지한다.
- [ ] Decide unsafe-link allowed domains, accumulated-report auto-hide criteria, and report-result notifications; current Figma policy is unspecified.
- [x] 2026-10-30 — Settings 08 + 차단 목록 진입 구현 완료: 설정 화면(IA23 설정 메인 + IA26 차단 목록 조회/해제), BottomNav 설정 버튼 실제 이동, 댓글 필터 시트 "차단한 사용자 관리" 행 연결. 잔여는 IA25 추천 설정·IA27 계정 관리·공지사항(정책 확정 필요).
- [x] 2026-10-30 — Settings IA25(추천 설정) 구현 완료: 사용자 결정 "추천 설정 전체"/"기존 기준 전체"/"개인화만 끄기"로 범위 확정 — 개인화 on/off 토글(`GET/PUT /v1/me/recommendation`)과 관심 분야 기준 변경 진입(기존 Interests 화면), Home 복귀 시 피드 재조회 / DEC-021.
- [x] 2026-10-30 — Settings IA27(계정 관리) 구현 완료: 사용자 결정 "로그아웃만" — 계정 삭제·이메일 변경은 범위 밖, 기존 `Logout` 서버 revoke·실패 처리를 공유 `LogoutContext`로 재사용(헤더 진입과 동일 상태) / DEC-021.
- [x] 2026-10-30 — 공지사항 구현 완료: 사용자 결정 "앱 내 정적 목록"+"초기 빈 목록" — API 없이 앱 내 정적 `NOTICES`(초기 `&[]`)와 빈 상태, 로그인 없이 열람 가능 / DEC-021.
- [x] 2026-10-30 — Briefing 저장/해제를 공유 `HomeState.saved`에 전파 완료(`spawn_issue_save` 사용, 자체 `fetch_saved_issues` 제거).
- [x] 2026-10-30 — 보안 갭(이전) 해소: 사용자 결정 "별도 공개 닉네임"/"중립 기본값 + 변경"/"중복 허용"으로 공개 닉네임을 이메일과 분리했다 — 댓글·답글·프로필·차단 목록이 `users.nickname`을 직렬화하고 이메일 local part 파생이 제거됐으며, control/format 문자는 서버에서 거부한다. 잔여: 원격 migration 필요(아래 항목) / prism-api DEC-011, 앱 DEC-019.
- [ ] API `0015_public_profile.sql` 원격 적용 + Worker 배포 — 그 전까지 추천 설정·공개 닉네임·차단 목록은 로컬·테스트 API에서만 동작한다(운영에는 `/v1/me/profile`·`/v1/me/recommendation` 부재, `users.nickname` 없으면 차단 목록 조회 500). 승인·백업·preflight 후 진행 / prism-api TODO.
- [ ] 설정 화면 재진입 경합·동시 차단 해제·로그아웃 세대 전환을 실브라우저/기기에서 수용 검증한다 — 현재 순수 상태 기계 단위 테스트·구조 pin으로만 고정(하네스 부재) / DEC-020.
- [ ] Implement Opinion Map group generation/contract in Phase 6; diverse-comment sort currently falls back to latest order when no groups exist.
- [ ] Review Comments README's frame table against simulator screenshots; no simulator/device visual acceptance was run.

- [ ] App Store Connect 0.1.3 processing·Export Compliance·TestFlight availability를 확인한다 — upload 성공과 실제 테스트 배포 가능 상태를 구분해 기록.
- [ ] App Store Connect 0.1.2 processing·Export Compliance와 TestFlight 접근 상태를 확인한다 — 업로드 성공과 처리·배포 가능 여부를 별도로 기록.
- [ ] App Store Connect의 0.1.1 processing 및 Export Compliance 상태를 확인하고 TestFlight 접근 가능 여부를 확인한다 — ASC 처리/준수 상태와 빌드 접근을 기록.
- [ ] iPhone TestFlight에서 0.1.1 설치 후 `https://prism.bdev.io` 피드 성공·네트워크 실패 경로를 smoke-test한다 — 0.1.1 기기 결과 기록(0.1.0 로그인 성공은 사용자 확인, 0.1.1은 미확인).
- [ ] Figma `Prism UI`의 01~07 개별 상태·성공/실패 흐름을 완성한다 — 섹션별 화면·공통 상태·다이얼로그는 연결; 실제 기기에서 화면별 재시도·출처 비교·탐색 맥락과 접근성 확인 / DEC-002.
- [ ] Activity·M01·Briefing을 실제 iOS 기기에서 Figma와 픽셀/접근성 비교한다 — 저장·댓글·비공개 생각 조회/편집/삭제, 3단계 버퍼 성공·실패, 스크롤·안전 영역을 기기에서 확인; 현재는 fixture matrix와 코드/빌드만 검증.
- [ ] 네이버·카카오 API 자격증명을 별도 승인 후 설정한다 — 실제 제공자 메타데이터 적재 및 네트워크 실패 검증 / DEC-003.
- [ ] iOS 시뮬레이터/기기에서 번들 아이콘·Pretendard·안전 영역과 44px 터치 타깃을 검증한다 — 성공·실패 화면 포함 증거 확보 / DEC-001.

## Medium Priority

- [ ] 래스터 로고의 벡터 원본과 배경 없는 심볼 제공 여부를 디자이너에게 확인한다 — 원본을 확보하거나 래스터 사용을 승인받음 / DEC-001.
- [ ] 소셜 브랜드 심볼과 예시 사진의 사용 권한·실제 콘텐츠 출처를 확인한다 — 서비스 데이터 및 배포 권리 확인 / DEC-001.
- [ ] TODO↔Issue `balanced` 정책을 프로젝트 규칙에 기록하고 결정 문서 동기화 워크플로를 확인한다 — 루트 규칙 문서 또는 팀 정책에 명시 / DEC-001.
- [x] 2026-10-26 — Worker 운영 origin `https://prism.bdev.io`, Tauri production/dev CSP, Worker CORS origin을 구성했다. 실제 기기 검증은 별도 / DEC-003.
- [x] 2026-10-27 — Figma category contract를 정치·사회·경제·국제·환경·과학·기술·교육·문화로 교체하고 legacy `IT과학`·`생활`·`스포츠` 변환/제거 local migration을 추가했다. 원격 적용은 별도 승인 전 금지 / DEC-010.
- [x] 2026-10-27 — 새 이슈 개수 계약을 확정했다: account별 last-home-view, 전체 이슈 서버 집계, 피드 로드 성공 후 갱신 / DEC-012.
- [x] 2026-10-27 — 공통 확인 다이얼로그에 닫힘 시 opener 포커스 복귀와 열린 동안 body 스크롤 잠금을 구현했다 — 실기기 키보드/모바일 검증은 미완료.

## Low Priority

- [ ] 사용하지 않는 Tauri/Leptos 템플릿 SVG의 참조를 확인하고 별도 정리한다 — 참조 없음 검증 후 제거 / DEC-001.

## Completed

- [x] 2026-10-29 — Activity/M01/Briefing을 issue-level 저장·생각으로 연결하고, Activity 댓글/생각 편집·삭제, legacy article API 호환, Briefing 캐시 출처 일치 검증을 구현했다. 관련 app/API 테스트 및 로컬 migration 검증 통과; 실제 기기 수용/배포는 미실행.

- [x] 2026-10-27 — 앱 0.1.2 / iOS `CFBundleVersion` 0.1.2로 archive를 생성하고 기존 Xcode 인증으로 App Store Connect에 업로드했다(`Upload succeeded`); 기존 `origin/feat/basic`에 `77af374..1042e1d` push, processing/기기 확인은 별도.
- [x] 2026-10-27 — P5 앱 CI workflow를 추가하고 release profile을 workspace root로 옮겼다. workspace 26 tests, wasm check/Clippy 및 Python 8 tests 통과; 기기 수용 검증은 별도 잔여.
- [x] 2026-10-27 — P4 앱 요약/이슈 비교, 20개 단위 피드 pagination, Keychain session restore/401 처리, API 오류 매핑을 구현하고 workspace/WASM/Python 검증과 보안 재리뷰를 통과했다. iOS/macOS 기기·시뮬레이터 Keychain 및 접근성 수용 검증은 잔여 / DEC-007.

- [x] 2026-10-26 — 승인된 가상 샘플 기사 6개를 production D1에 넣고 `https://prism.bdev.io` API에서 확인했다. 별도 승인 전까지 공개 샘플을 유지한다.
- [x] 2026-10-26 — 0.1.1 Apple Distribution archive를 App Store Connect로 전송했다(Team `SVRJUE76G4`, UUID `299e0b39-5334-4812-8ee6-17eebf17c559`); ASC processing/TestFlight 접근은 별도 확인.
- [x] 2026-10-26 — 전역 hash-execution rate limit을 유지하고 Argon2id를 OWASP 동등 설정 native scrypt로 교체했다. 운영 CPU telemetry와 location별 제한 trade-off를 기록했다 / DEC-005.
- [x] 2026-10-19 — 01~07 화면을 각각 서브에이전트가 작성한 컴포넌트로 연결하고 공통 로딩·오류·빈 상태·다이얼로그, 분야 단독 탐색·검색 길이 계약·관심사 요청 경합을 점검했다 / DEC-002.
- [x] 2026-10-19 — 이메일/비밀번호 가입·로그인(이메일 인증·복구 제외), 네이버 뉴스·카카오 웹 검색 기반 다음 링크 메타데이터, 출처별 링크 비교, 약관·알림·보상 MockUp의 계약을 사용자와 확정했다 / DEC-002.
- [x] 2026-10-19 — 01~07의 기초 화면/API, 로컬 SQLite·Docker 구성을 추가하고 Rust/백엔드 단위·HTTP 테스트를 실행했다(기기·실제 공급자 실행은 별도) / DEC-002.
- [x] 2026-10-19 — 전달용 Figma의 세 페이지와 7개 화면/상태 섹션을 조사하고 로고·캐릭터·아이콘 원본을 내보냈다 / DEC-001.
- [x] 2026-10-19 — 자산·앱 이미지 경로·SVG 안전성·iOS 아이콘 슬롯의 자동 검증 4개를 추가하고 빌드·진단을 통과했다 / DEC-001.
