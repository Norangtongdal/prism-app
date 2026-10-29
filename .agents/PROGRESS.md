---
project: prism-ui
created: 2026-10-08
updated: 2026-10-30
---

# Progress

## 2026-10-30 — ASC export 재시도도 동일 차단: 인증서 미설치·계정 세션 없음 (NEEDS_INPUT 유지)

### Completed

- 사용자의 "설치 완료·재시도 승인"에 따라 export를 재시도했다(원실행 보존, 기존 실패 파일 미덮어쓰기): **exit=70 — 동일 bounded error 2건 지속** (`error: exportArchive No Accounts` 2행 / `error: exportArchive No signing certificate "iOS Distribution" found` 5행). 증거: `ios_020_export_retry2.{stdout,stderr,exit}.*`.
- 사전 검증(read-only, 비밀 추출 없음): `security find-identity` — **login·System 양쪽 keychain 모두 Apple Distribution identity 0개**(Apple Development 2개뿐), provisioning profiles 디렉터리도 비어 있음. 즉 인증서 생성이 이 머신의 개인키와 함께 이루어지지 않았거나 다른 keychain/계정에 설치되었다. 직전 실패의 두 오류 라인(2행 No Accounts / 5행 인증서)도 원본에서 확정. 증거: `ios_020_export_retry2_identities.txt`.
- 업로드는 실행하지 않았다(export 실패로 도달 불가 — 원격 변이 0 유지).

### Blockers

- **NEEDS_INPUT(경계 명확화)**: ① Xcode 계정 세션 부재 — Xcode GUI에서 Settings → Accounts → ASC 권한 있는 Apple ID 로그인 필요; ② Apple Distribution 인증서+개인키 부재 — 반드시 **Xcode의 Manage Certificates에서 + Apple Distribution 생성**(ASC 웹에서 이 머신 CSR 없이 생성하면 개인키가 이 머신에 없어 identity가 안 잡힘 — 이번 실패의 유력 원인). ①② 완료 후 재시도 승인 → export 재시도 → IPA 검증 → 1회 업로드.

### Notes

- export 시도는 로컬 연산; 재시도도 파라미터 동일한 새 시도로 기록. upload 1회 원칙·원실행 보존 유지.

## 2026-10-30 — 복귀 draft 복원 수정과 0.2.0 재아카이브 (업로드 HOLD 유지)

### Completed

- 사용자 승인(export+1회 upload)으로 ASC export를 시도했다: `xcodebuild -exportArchive`(method app-store-connect, destination export, teamID SVRJUE76G4, -allowProvisioningUpdates) → **exit=70 EXPORT FAILED — `No signing certificate "iOS Distribution" found`**. keychain read-only 확인(비밀값 추출 없음): codesigning identity가 **Apple Development 2개뿐** — Distribution 인증서(개인키)가 없어 **기존 Xcode 인증만으로는 ASC export/upload 불가**. 원실행 증거 보존: `ios_020_export_ipa.{stdout,stderr,exit}.*`, `ios_020_keychain_identities.txt`. 업로드는 실행하지 않았다(원격 변이 0).
- 부모 요구의 **엔드포인트 컴파일 구성 증거 체인 완성**: archive 커맨드는 `env -u PRISM_API_URL`(기록) → `option_env!` 폴백으로 운영 base 선택; prod-config 재빌드가 archive 시점 해시 `f6ccef59`를 그대로 재현(빌드 결정론 확증); **prod-config wasm에는 `prism.bdev.io`만 존재하고 local URL은 컴파일러 상시접힘으로 부재**, local-config wasm은 정반대 — 해시도 상이. 증거: `ios_020_endpoint_compile_evidence.txt`, `ios_020_endpoint_{prod_rebuild,local}_hash.txt`, `ios_020_endpoint_dist_prod_hash.txt`, prod wasm 보존 사본. 한계: archive 임베드는 압축 저장이라 바이트 직접 추출 불가 — 커맨드 기록+의미론+결정론 체인으로 증명.
- version 최종 검증 통합: 5소스 전부 0.2.0 + 최종 archive plist 0.2.0/0.2.0/compliance false(`ios_020_final_version_check.txt`) — 재bump/임의 0.2.1 없음.

### Blockers

- **NEEDS_INPUT — Apple Distribution 인증서(개인키 포함, Team SVRJUE76G4) 부재**: 사용자 조치 필요 — Xcode → Settings → Accounts → 해당 Apple ID → Manage Certificates → + Apple Distribution 생성(또는 ASC 웹 CSR 후 설치). 승인되면 동일 커맨드로 export 재시도(새 원실행 파일) → IPA 검증(Distribution 서명/0.2.0/compliance) → `destination=upload`로 1회 업로드.

### Notes

- 업로드 성공 ≠ processing 완료 ≠ TestFlight 제공 — 단계별로 구분 기록. ASC 처리 상태는 이 세션에서 read-only 조회 불가(인증 미승인).
- export 시도는 로컬 연산(원격 변이 아님) — 실패 후 재시도는 파라미터 변경된 새 시도로 문서화; upload 1회 원칙은 유지.
- `/sync-decisions` 실행 불가 환경(커맨드 미노출) — 다음 세션 동기화 대기.

### Next

- 인증서 승인 수신 → export/IPA 검증 → 1회 업로드 → 업로드/processing/TestFlight 구분 보고.

## 2026-10-30 — 복귀 draft 복원 수정과 0.2.0 재아카이브 (업로드 HOLD 유지)

### Completed

- 최종 리뷰(6b9921f) 잔여 no-ship 해소: Saved→Search 복귀 시 committed query가 유지되지만 마운트 draft가 빈 문자열이라 classify(Typing)가 결과를 가렸다. 발원 수정: 마운트 초기 draft를 committed query에서 복원(`query.get_untracked()`, 양 cfg 분기) — 디버그 fixture 우선순위 유지, typing 중 미제출 draft 격리와 clear/cancel은 기존 그대로, 첫 진입은 committed가 비어 있어 기존과 동일. 커밋 `4913383`.
- 브라우저 하니스 18/18(`evidence/verify_dispose_and_aba.*`): A 첫 진입 빈 검색(요청 0+Initial 뷰), B **재제출 없이** Search→Saved→Search 복귀 20행 렌더+input 동일성('검색 경계')+복귀 전 지연 응답 폐기+신귝 load-more 가용, C same-key ABA 지연 폐기+실API 병합 23, D 복귀 후 load-more 실패(목록 보존+인라인 경고+스냅샷 복원)→API 복구 후 재시도 23. 전체 스윙: category-only 5/5, filter-pages 6/6, stale-ownership 8/8, loop-fix 16/16.
- 검사 통과 후 **수정 HEAD 4913383에서 운영 엔드포인트 iOS archive 재생성(원실행 1회, exit=0)**: `src-tauri/gen/apple/build/prism_iOS.xcarchive` — 증거 `ios_020_head_fixed_archive.{stdout,stderr,exit}.*`, 코드서명(Apple Development 9J34UESP87/Team SVRJUE76G4, verify-deep Designated Requirement 충족) `ios_020_head_fixed_codesign_*`, 버전 0.2.0/0.2.0+ITSAppUsesNonExemptEncryption=false `ios_020_head_fixed_plist.txt`, 운영 엔드포인트 문자열 확인 `ios_020_head_fixed_endpoint_prod.txt`, 프론트엔드 `prism-ui-f6ccef59e1d85481_bg.wasm`(HEAD 빌드, wasm-opt absent) `ios_020_head_fixed_frontend_hash.txt`, 소스 HEAD 기록 `ios_020_head_fixed_source_head.txt`.
- **archive 상태**: 이전 archive 3건(0aa5161·dfa8634 트리와 그 이전)은 모두 obsolete(업로드 금지). **현행 유효 archive = 4913383 트리 산출물** — 부모 final review/검증 전 export/upload HOLD 유지. git push/태그/원격 병합/운영 DB/secret 없음. API Worker 배포는 API child 담당.

### Blockers

- 부모 final review/export-upload 게이트 대기. ASC 상태 조회 불가(인증 미승인) — 업로드 시점 (0.2.0, 0.2.0) 중복 여부는 기록 근거 기반.

### Notes — 0.2.0 알려진 갭 (과장 금지)

- Figma MCP 도구 부재 미대조 항목(saved-list IssuePost/IA20/IA21/시트 헤더/필터 행), 톤체크 플래그 경로 미검증, 미연결 기사 댓글 작성자 공백·parent_id 드롭(API 셰이프 한계), TODO `/ticket` 연동 대기, 검색 필터 행(15:1522) 미구현 — **0.2.0은 전체 완성이 아닌 체크포인트**.

## 2026-10-30 — 독립 리뷰 no-ship 2건 재현·수정: 카테고리 전용 검색과 폐기 화면 패닉 (로컬 전용)

### Completed

- **재현 우선, 추정 금지** 원칙으로 두 청구를 실측했다(`evidence/probe_category_and_dispose.*`). (A) 카테고리 전용: 홈 분야 선택→검색에서 page-1 fetch는 발화(`category=사회&q=&offset=0`)했지만 UI는 Initial(최근 검색어) 뷰 유지 — `cards=0, resultCount=0` 실측. 원인: state memo가 `has_category=false` 하드코딩 — classify의 기존 계약 테스트(`classify("","",true,…)`가 Initial을 건너뜀)가 원본 의결을 증명해 memo를 실제 값으로 수정. (B) 폐기 신호: route-hold로 unmount 후 지연 완료를 재현 — `panicked at reactive_graph traits.rs:361 (explore.rs disposed 접근)` + `PAGEERROR: unreachable` 콘솔 실측, ABA(같은 키 지연)에선 **이후 검색 내비게이션이 무반응**(사용자 가시 결함, 추정 아님).
- **발원 수정(35936eb)**: (1) memo에 실제 `!category.get().is_empty()` 전달, (2) load-more 가드를 부모 page-1 조건과 단일화(`has_active_search_key(query, filter)` — 카테고리 전용도 페이징, load-more term은 원시 committed query로 page-1 키와 동일), (3) 소유권 기준을 부모 수명 `request_epoch`(search_epoch prop)으로 교체하고 완료의 await 직후 첫 읽기를 부모 소유 `screen` 신호로 — **폐기 신호 접근이 구조적으로 불가능**해짐(leave는 screen 변경 또는 epoch bump 둘 중 하나로 감지).
- 회귀: 단위 — `has_active_search_key` 카테고리 전용 커버, stale/ownership 전표 갱신(cargo **54**), unittest **92**, clippy 기존 terms.rs 1건만 보존. 실브라우저 — 카테고리 전용 전체 페이징 20→40→52(마지막 이슈) 5/5(`verify_category_only_search.*`), dispose/ABA 13/13(패닉 0·ABA 폐기·신귝 화면 실API 병합, `verify_dispose_and_aba.*`), 기존 스윕 filter-pages 6/6·stale-ownership 8/8·loop-fix 16/16 전부 재통과.
- **ABA 분류**: Saved 탭 경로(쿼리 보존)의 same-key 지연 응답은 **실제 위험(수정 전 패닉+무반응 재현)**; Home 탭 경로는 BottomNav가 query를 리셋하는 **설계 동작**(키 자체가 소멸)으로 구분 — `if target == Screen::Home { query.set(String::new()) }`.
- 검색어 쿼리 리셋 조사 중 발생한 환경 사고도 기록: 운영 엔드포인트로 빌드한 dist가 trunk serve에 재서빙되어 로그인이 운영 API로 향한 적 있음(401, 오염 없음) — dist 재빌드 후 복구. **이전 archive 2건(0aa5161·dfa8634 트리)은 본 수정 이전 산출물로 obsolete — 업로드 금지, 게이트 통과 후 수정 HEAD 재아카이브 필수.**

### Blockers

- 업로드 HOLD 유지(부모 검증 게이트). 독립 재리뷰(ses_e782f00…) 진행 중 — 결과 대기.

## 2026-10-29 — 독립 리뷰 no-ship 수정: 검색 경로 단일 발원+소유권 게이트, 업로드 HOLD 유지

### Completed

- 부모 독립 리뷰 no-ship 2건을 근원 계층에서 수정했다(0f73976). (1) **경로 발원 단일화**: app.rs 페이지-1은 category&q&sort&offset=0, api::search_articles는 q&offset만 보내 필터링된 검색의 다음 페이지가 무필터로 병합될 수 있었다 — `api::articles_search_path(filter, term, order, offset)` 공용 순수 빌더를 발원으로 두고 페이지-1과 load-more가 모두 `api::search_articles(filter, term, order, offset)` 하나를 호출한다(퍼센트 인코더를 home_feed에서 api로 이동해 네이티브 테스트 가능). (2) **소유권 게이트**: stale completion이 `loading_more=false`로 새 load-more의 소유 상태를 내려 더블클릭 창과 페이지 스킵을 열 수 있었다 — 리셋 Effect가 generation을 bump하고, 완료는 `classify_load_more_completion(run, generation, key, LoadMoreContext)` 단일 분류기로 소유권+문맥을 판정해 **Discard 시 아무것도 쓰지 않는다(spinner 포함)**.
- 회귀: 단위 테스트 — 빌더 출력, 페이지-1/페이지-2가 offset 외 동일, 소유권+문맥 판정 전표(cargo 53). 실브라우저 — (A) 카테고리 필터 실제 요청: 사회 필터 page-1(offset=0)과 load-more(offset=20) URL이 **offset 외 동일**(category=%EC%82%AC%ED%9A%8C&sort=newest), 병합 결과 22 사회행·경제 0행·마지막 이슈(6/6, `evidence/verify_search_filter_pages.*`, 고유 시드 22 사회+12 경제 추가 전용). (B) 소유권 경합: A load-more 보류→B 쿼리 전환·page-1→B load-more(spinner)→**A 늦게 완료해도 B spinner 유지·버튼 은닉·스테일/경고 0**, 이후 소유자 B 병합 정상(8/8, `evidence/verify_search_stale_ownership.*`, route-hold 방식).
- **릴리스 아티팩트 스모크(wasm-opt off)**: trunk --release(dist, 로컬 엔드포인트 임베드)를 정적 서빙해 실브라우저에서 부팅→로그인→홈 피드→검색 20행→load-more 병합(23)→댓글 화면까지 7/7 PASS, pageerror 0(`evidence/verify_release_smoke.*`, `release_dist_smoke_build.*`, release-smoke-final.png) — dev-only 검증 한계 해소.
- 업로드 HOLD 기록: **현재 `prism_iOS.xcarchive`는 0aa5161 트리(이번 수정 이전)산출물로 업로드 금지**. 부모 검증 게이트 통과 후 **수정 HEAD(현 0f73976 이후)로 새 archive 필수** — 동일 커맨드·원실행 보존 원칙. 스모크 빌드와 archive의 유일한 차이는 임베드된 엔드포인트 상수(스모크=로컬, archive=운영 https)다.

### Blockers

- 업로드는 부모 검증 게이트 대기(원실행 보존·재실행 금지 원칙 동일 적용). ASC 조회 불가(인증 미승인)는 기존대로.

## 2026-10-29 — 0.2.0 릴리스 체크포인트: 버전 bump·전체 체크·iOS archive (업로드는 게이트 대기)

### Completed

- 사용자 지시 "이쯤에서 한번 0.2.0 으로 빌드하고 배포까지 진행해줘야돼"(대상: iOS와 API Worker) — 앱 측 0.2.0 릴리스 체크포인트 수행. 신규 기능 확장 중단, 진행 중 major 수정(댓글 양 분기 47c213a/fa24b49·검색 루프+stale 54b5dc9/4904855)만 완료 후 릴리스 준비.
- 버전 bump(0.1.6→0.2.0, fdfb49d 컨벤션 동일 5파일): `Cargo.toml`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/gen/apple/project.yml`(CFBundleShortVersionString+CFBundleVersion), `src-tauri/gen/apple/prism_iOS/Info.plist`(동일 2키) — e956f85. 일관성 검증: 5파일 7키 전부 0.2.0, 잔여 0.1.6 없음. ASC 빌드 번호 중복 회피: 과거 업로드(0.1.1~0.1.6, PROGRESS 기록)는 빌드번호==마케팅버전 관례이므로 (0.2.0, 0.2.0) 쌍은 신규 — ASC 상태 자체는 인증 없이 조회 불가(secret_exec 미승인)라 기록 근거 기반 추정으로 보고.
- 릴리스 체크: unittest 91, `cargo test --workspace` 50, clippy(기존 terms.rs:58 1건만), wasm check, `git diff --check` 전부 통과.
- **wasm-opt 빌드 결함과 우회(cb3e5fb)**: release 프론트엔드 빌드가 trunk wasm-opt 단계에서 실패 — rustc 1.99.1(2026-10-13)의 memory.copy 출력을 binaryen이 검증 거부(123/124/126/133 전부 "error validating input"; 0.1.6 이후 도구체인/출력 변화). rustc 다운그레이드는 코드 요구 버전 미달로 불가. `index.html`의 `data-wasm-opt="z"`→`"0"`으로 wasm-opt 단계 비활성 — 출하 wasm은 최적화되지 않은 rustc release 출력(브라우저 검증은 dev와 동일, 크기만 증가, 동작 동일). binaryen이 현 도구체인 출력을 수용하면 재검토. 1차 archive 실패 증거 보존: `evidence/ios_020_archive.{stdout,stderr,exit}.*`.
- **iOS archive 성공(원 실행 1회, stdout/stderr/exit 원본 보존)**: `cargo tauri ios build --ci --archive-only --export-method app-store-connect` exit=0 — `src-tauri/gen/apple/build/prism_iOS.xcarchive` 생성. 증거: `evidence/ios_020_archive_attempt2.{stdout,stderr,exit}.*`. 코드서명(read-only): `Apple Development: Dogyun Kim (9J34UESP87)`, TeamIdentifier `SVRJUE76G4`, `codesign --verify --deep` = valid on disk + Designated Requirement 충족(`evidence/ios_020_codesign_dv.txt`, `ios_020_codesign_verify.txt`). 아카이브 Info.plist: CFBundleShortVersionString=0.2.0, CFBundleVersion=0.2.0, ITSAppUsesNonExemptEncryption=false 유지(`evidence/ios_020_plist_versions.txt`). 서명 Authority는 Apple Development — App Store export 단계(`xcodebuild -exportArchive`)에서 Apple Distribution으로 재서명되는 기존 0.1.2 플로우와 동일하며 export는 부모 게이트 이후.
- **업로드 게이트 유지**: 사용자가 업로드를 승인했으나 부모 검증 게이트 전까지 업로드/export·원격 변이 없음. git push/태그 push/원격 병합/운영 DB 없음. API Worker 배포는 API child 담당(파일 겹침 없음).

### Blockers

- ASC 빌드 번호/처리 상태의 read-only 조회는 인증 필요(secret_exec 미승인) — 불가 능력 보고. 업로드 시점에 (0.2.0, 0.2.0)이 거부되면 빌드번호 상향이 후속 결정.

### Notes — 0.2.0 알려진 갭 (과장 금지)

- Figma MCP 도구 부재로 미대조: saved-list IssuePost 교체, IA20/IA21, 시트 핸들/헤더, 검색 필터 행.
- 톤체크 플래그 경로 미검증(로컬 워커에 OPENROUTER_API_KEY 없음 — 이번 실측도 비플래그 경로만).
- 미연결 기사 댓글의 작성자 공백·parent_id 드롭은 API 레코드 셰이프 한계(prism-api 과제 후보, DEC-017 기록).
- TODO의 High Priority 항목(독립 재검토·develop 병합·나머지 Figma 항목)은 0.2.0에 미포함 — 전체 완성이 아님.

### Next

- 부모 검증 게이트 통과 후: Apple Distribution export/upload(원 실행 증거 보존 원칙 동일), develop fast-forward-only 병합은 별도 승인 절차 유지.

## 2026-10-29 — 검색 load-more stale 응답 차단(독립 리뷰 결함 수정) (로컬 전용)

### Completed

- 독립 리뷰 결함: load-more가 query/목록 길이만 비교해 category/sort 변경 후 동일 길이의 새 목록에 이전 조건의 지연 응답이 병합될 수 있고, 실패 경로도 새 요청이 소유한 상태를 되돌릴 수 있었다. 수정: 클릭 시 전체 요청 키(`LoadMoreKey` = term+filter+sort+refresh+offset)를 캡처하고 완료 시 성공/실패 **양쪽 적용 전** `load_more_is_stale` 단일 게이트로 판정 — 불일치 시 목록·스냅샷·경고 어디도 건드리지 않고 폐기(DEC-016 가드 원칙의 load-more 방향 적용).
- 결정론 회귀: 순수 함수 단위 테스트가 모든 키 구성요소(query/category/sort/refresh/목록 교체)를 고정 — cargo test 50(+1).
- 브라우저 증거(route hold 방식 — 응답 착지 시점 완전 제어, 타이밍 경쟁 없음): S1 카테고리 전환 후 동일 20행 페이지에 캔버스 스테일 응답 폐기(20행, 캔버스 행 부재), S2 스테일 실패 무해(경고·오염 없음), S3 대조군 — 문맥 불변 시 병합 유지(23행, 캔버스 행 포함). 11/11 PASS(`evidence/verify_search_stale_guard.{py,stdout.txt}`, stale-s*.png).
- 로컬 커밋(`54b5dc9`). push/병합/배포 없음.

### Next

- 0.2.0 릴리스 체크포인트: 버전 정합성(Cargo/tauri/iOS marketing·build), 전체 체크, iOS release archive/codesign 증거 — 업로드는 부모 검증 게이트 후.

## 2026-10-29 — 댓글 POST 양 분기(연결/미연결)·reply 경로 근원 수정과 실측 (로컬 전용)

### Completed

- 사용자 지시(최우선): "이슈 연결/미연결 기사 모두의 POST 응답과 reply 경로를 정확하게 처리하고 각각 고유 데이터로 실측·영구 테스트, 과대 문서 정정" — router.ts:125-166 근거로 수행했다. 상태 확인에서 **로컬 D1의 기사 45건 전부 `issue_articles` 미연결**임을 확인해, 지금까지의 실측(12/12, 8/8)이 미연결 분기(200+Items)만 통과했고 연결 분기(201+단일)는 전혀 검증되지 않았음을 확정했다.
- 근원 수정 2건: (1) `api.rs`에 `CommentPostOutcome{Refreshed, Created}` 도입 — 응답 본문에 `items` 키 존재로 분기를 분류하고 양쪽 모두 전체 타입 역직렬화로 검증(`parse_comment_post` 순수 함수). 호출부(comments.rs 루트/답글)는 양 분기를 성공으로 명시 매치하고 목록 권위는 기존 GET 재조희를 유지. (2) **`types.rs`의 `Comment.author_id`에서 `alias = "user_id"` 제거** — API의 `toComment`는 `user_id`와 `author_id`를 **둘 다** 보내므로 serde alias가 동일 필드 중복으로 전체 응답을 거부했다. 이 결함은 연결 기사의 **GET 목록 파싱도 함께 깨고 있었다**(새 캡처 테스트가 발견).
- 영구 테스트: 미연결 분기(263e6fd 캡처 재사용) + 연결 분기(toComment 셰이프 캡처, parent_id/user_id+author_id 병존 포함) 회귀 2건 — cargo test 49(+1). 기존 테스트명도 분기 범위를 정확히 하도록 갱신(`..._unlinked_branch_...`).
- 고유 데이터 실측(추가 전용 시드, 기존 데이터 보존): 미연결 기사 46·연결 기사 47(신규 이슈 1)을 추가하고 실브라우저 4/4 PASS — 미연결 루트/답글 게시 오류 없음+렌더, **연결 루트/답글 게시 오류 없음+렌더(수정 전이면 파싱 실패+재시도 버튼)**, POST 1회씩(중복 없음). DB 확증: 연결 답글 `parent_id=루트 id`, `issue_id=1` 영속 — 서버 측 네스팅 정상; 미연결 답글은 `parent_id NULL`(recordRoute가 parent_id를 저장하지 않는 API 계약)로 루트 기록 — 앱은 재조회 목록을 그대로 렌더해 오류를 만들지 않았다. 증거: `evidence/verify_comment_branches.{py,stdout.txt}`, 스크린샷 branch-*.png.
- 과대 문서 정정: 위 263e6fd 범위 정정 2건 + `api.rs` post_comment 주석의 "The API answers with the refreshed comment list" 단일 계약 서술을 양 분기 문서로 교체. DEC-017 신설.

### Blockers

- 기존 유지: Figma MCP 부재, 톤체크 플래그 경로 미검증(로컬 워커 키 없음 — 이번 실측도 톤체크는 비플래그 경로만 통과), TODO `/ticket` 연동 대기.

### Notes

- API 측 관찰(앱 수정 대상 아님, prism-api 과제 후보): 미연결 기사의 comments GET/POST 응답이 최소 레코드 셰이프(id, article_id, body, created_at, title — 작성자/답글/반응 필드 없음)라 댓글 UI 작성자 표시가 비고 있고 parent_id가 드롭된다. 기록만 남긴다.
- 시드 추가: 기사 2건 + 이슈 1건 + issue_articles 1행(로컬 전용, 기존 45건·댓글 보존).

### Next

- 검색 load-more의 stale 응답 차단(독립 리뷰 결함: explore.rs load-more가 query/목록 길이만 비교 — category/sort 변경 후 새 목록에 이전 조건의 지연 응답 병합 가능) — 성공/실패 양쪽 차단, 결정론 회귀, 브라우저 증거.

## 2026-10-29 — 검색 GET 루프 근원 규명·수정과 offset load-more 복원 (로컬 전용)

### Completed

- 격리 재현 워크트리(`search-loop-repro`, 2b6b079)에서 네트워크+signal 인과를 실측으로 확정했다: 루프 writer는 app.rs 전역 Effect(호출 위치 마커 `src=app` 396/396, ~8ms 간격, offset=0 고정), explore 로컬 fetch는 무관(E=3/F=1), Explore 재생성 없음(B=1), home 가드 경로는 2초 0 fetch. 메커니즘: Effect가 추적하는 `offset`을 자기 완료가 `accept_page`로 동일값 write하면 Leptos 0.8이 통지해 재발화 — 추적 deps 6종 전부 불변인데 400회 재실행된 A-line 에코로 입증(이전 보고의 추정 원인들은 배제됨).
- 근원 수정: app.rs Effect에서 offset 추적/쓰기 채널 제거(page-1 전용, offset=0 고정) + `SearchKey`/`should_refetch` 요청 키 가드(home_feed::connect 패턴 준용) + 죽은 `offset`/`previous_feed` 신호 제거. explore.rs는 이중 writer였던 로컬 page-1 fetch를 삭제하고 오프셋 load-more를 로컬 소유로 복원했다: 클릭 스냅샷→실패 시 복원(페이지 스킵 방지), 부모 page-1 재요청마다 로컬 리셋, 실패 인라인 경고는 home `cursor_error` 패턴 재사용, fixture는 API 도달 차단. b3bba0d 잔여 디버그 콘솔 로그 제거.
- 영구 테스트: `should_refetch` 동일 키 불재요청 회귀(cargo test 46→48), unittest 구조 핀을 새 아키텍처로 갱신(부모 Effect offset-free+가드, explore load-more+스냅샷 복원) — unittest 91/91, wasm check/clippy 신규 경고 없음(기존 terms.rs:58 1건만 유지).
- 실브라우저 회귀 16/16 PASS(증거: `evidence/verify_search_loop_fix.{py,stdout.txt}`): 유휴 3초 0 fetch(수정 전 ~140 req/s), 세션 총 4 fetch, load-more 20→23(offset=20 1회)+마지막 이슈입니다+버튼 소멸, 중복 제출 0회, 쿼리 변경 1회, load-more 실패 시 목록 보존+경고+API 복구 후 재시도 성공, page-1 실패 ErrorState+다시 시도 회복.
- 로컬 커밋만 수행. push/병합/배포 없음. 원격 D1/운영 변경 없음(로컬 합성 시드 23건 그대로 사용).

### Blockers

- 기존 유지: Figma MCP 도구 부재(saved-list IssuePost/IA20/IA21/시트 헤더/필터 행 대조 불가), 톤체크 플래그 경로 미검증(로컬 워커 키 없음), 신규 TODO `/ticket` 연동 대기.

### Notes

- 미해명 소소 항목: 공통 fetch URL의 후행 `&`(home/articles 공통 — API 파싱 무해, 원인 미특정, 기록만 남김).
- 재현 워크트리 `search-loop-repro`(2b6b079+계측, 미커밋)는 인과 증거 보존용으로 남긴다.

### Next

- `fix/figma-sheet-shadow` 전체 독립 재검토 → 사용자 승인 후 develop fast-forward-only 병합(기존 계획 유지).

## 2026-10-29 — Figma 충실도 패스 on `fix/figma-sheet-shadow` (로컬 전용)

### Completed

- 사용자 요청 "그림자나 폰트가 너무 단초롭고 조화롭지가 못함"을 Figma 노드 근거 기반 충실도 패스로 진행했다. Foundations `10:268`, Content `10:135`, Controls `8:9`, 브리핑/댓글/지도/온보딩/검색 프레임과 컴포넌트 노드를 대조해 styles/components/comments/opinion-map/home/auth CSS와 briefing·feedback·comments_render 마크업을 수정했다. 스코어: Foundations 텍스트 스케일에 600이 없음을 확인해 전역 버튼/입력/탭 무게를 정렬하고, 이슈 헤더의 미정의 토큰 `--prism-font-heading-20`(상속 16px 렌더 버그)을 `Title/18-Bold` 토큰으로 교체했다.
- 그림자: 브리핑 출처 시트 15%→공유 `--prism-shadow-sheet` 토큰, comments/map/dialog 오버레이를 `--prism-color-bg-overlay`로 정규화, 메뉴 드롭다운을 Floating elevation+16px 반경으로 정렬, 지도 버블 레거시 하드코딩 팔레트 삭제(components.css 베이스가 `4044:490-499` 4상태와 일치).
- 44px 터치 불변량 유지: ReactionChip/ToneFilterChip을 30px 시각 pill + 44px 투명 타깃 구조로 재작업(DEC-014), more-replies/source-link 44px 회복, comments-filter-trigger의 기존 44px 미만 결함 수정.
- 시트 닫기 계약 표준화: briefing 출처 시트가 `home_sheet::lock_body/restore_sheet`(pub(crate) 공개)를 재사용해 opener 캡처·스크롤 잠금·닫기 버튼 포커스·복원을 수행(DEC-015). Escape/내부 클릭 차단/오버레이 닫기 포함.
- 댓글 작성 바(4009:539) 재구성: 필드를 bg/subtle 40px pill(입력에 따라 120px까지 성장, 다중 줄 보존)로, 액션을 생각/전송 44px 타깃+36px 시각 pill 쌍으로 교체하고 상단 보더를 추가했다. suggest/reply/counter/error 흐름 보존.
- 댓글 POST 응답 파싱 근원 결함 수정(실측 중 발견): API의 `POST /v1/articles/:id/comments`는 이슈 미연결 기사에 한해 갱신된 댓글 목록(`{items:[…]}`)을 반환하고, 앱이 단일 `Comment`로 파싱해 **미연결 기사의 게시(메인·답글)가 성공임에도 실패로 보고**되었고, 재시도 버튼이 중복 게시를 낳았다(로컬 D1에 동일 댓글 4건 확인). `post_comment`를 `Items<Comment>` 파싱으로 수정(263e6fd) — 수정 후 실측: 게시 시 오류 부재 + 댓글 즉시 렌더. **범위 정정(2026-10-29 이후): 이 수정과 그 실측은 이슈 미연결 분기만 다룬다 — 당시 로컬 D1의 모든 기사가 미연결이라 연결 분기는 검증 대상에 없었다.**
- 댓글 POST 응답 계약 상충을 고유 식별자 실측으로 해소: 독립 리뷰 간 "단일 comment vs 목록" 상충 — 실측 당시 도달한 미연결 분기는 **200 + `{items:[갱신 목록]}`**(recordRoute, router.ts:245-253)이고, `issue_articles`로 연결된 기사는 **201 + 단일 comment**(createComment, adapters/comments.ts:115)를 반환한다. **과대 서술 정정: "앱 파싱 수정(263e6fd)이 실호 엔드포인트 기준으로 옳음"은 연결 분기까지 확정한 것으로 읽혀서는 안 된다 — 32c37f2의 캡처 응답도 미연결 분기 고정이었다.** 양 분기는 같은 앱 엔드포인트(router.ts:125-166)의 연결 여부 분기이며, 연결 분기는 2026-10-29 분기 실측(아래)까지 파싱 결함 상태로 남아 있었다.
- 답글 재시도 계약 대칭 구현(재검토 지적): reply Composer에 `retryable`/`on_retry`가 없어 답글 실패 시 재시도가 불가했다 — `reply_retryable` 신호 추가, 실패 시 재시도 버튼, 재시도가 답글 제출을 재실행(6a820d1).
- 검색(Explore) 라이브 fetch 구현: GET `/v1/articles?q=&offset=`(기존 공용 pagination 모듈, PAGE_SIZE 20/상한 1000)을 연결해 라이브 검색이 결과를 렌더하도록 했다 — offset load-more 와이어링은 무한 재렌더/GET 루프를 재현하여 UI를 안전 상태(1페이지)로 되돌렸고 근원 규명을 TODO로 남겼다.
- 활동 타이틀(IA19 `31:2863`)을 `Title/20-Bold`로 수정(`.activity h1`) — 이전 TODO의 "타이틀 미렌더"는 saved.rs에 h1이 존재해 크기 문제로 정정했다.
- 검증: unittest 91/91, cargo test 46, wasm check 통과. playwright(시스템 Chrome) 실브라우저 검증: 시트 계약 11/11+확장 14/14(반복 open/unmount 6사이클 포함), 톤 칩 geometry 7/7, 다이얼로그 실렌더 5/5, 작성 바 14/14, 작성 버튼 타깃 7/7, 자동 성장 6/6, 검색 페이지네이션, **라이브 댓글 플로우 12/12(고유 body로 이번 실행 직접 증명)**, **답글 플로우 8/8(성공/실패/재시도)** — raw stdout/exit 코드를 `/Users/hacker/.local/state/opencode/worktrees/evidence/`에 저장. `cargo clippy --all-targets`는 기존 경고 1건(`src/screens/terms.rs:58:1` items after a test module)만 보고.
- 로컬 커밋(`3caa9ea`…`26aa51b`)을 `fix/figma-sheet-shadow` 브랜치에 쌓았다. push/병합/배포 없음. 부모 .agents 문서는 교차 프로젝트 내용이 없어 수정하지 않았다.
- 로컬 격리 검증 데이터: 합성 시드(0006 legacy 패턴 준용, 로컬 전용 — 이슈 9001+샘플 기사 6건)와 테스트 계정으로 전 경로를 검증했다. 파싱 결함 수정 전의 재시도로 로컬 D1에 동일 댓글 4건 중복 존재 — 정리 방법은 prism-api `.wrangler/state/v3/d1` 삭제(로컬 전용). 톤 체크 플래그 경로는 로컬 워커에 OPENROUTER_API_KEY가 없어 skip되어 미검증.

### Blockers

- 검색 offset load-more의 무한 재렌더/GET 루프 미규명 — 첫 와이어링을 안전 상태로 되돌렸고, 루프 재현·근원 추적이 필요하다(TODO 참조).
- 톤 체크 플래그 경로 검증은 OPENROUTER_API_KEY 구성이 필요하다(사용자 승인·secret_exec 경로).

### Notes

- 워크트리 위치가 tmp에서 안정 경로로 바뀌었다: `/Users/hacker/.local/state/opencode/worktrees/prism-release/app`. 세션 재시작 때 tmp가 두 번 초기화됐었고, 이후 편집은 즉시 커밋해 보호했다. 증거 스크린샷 일부는 초기화로 유실되어 재생성분만 존재한다.
- 독립 재검토 3회(357d782..4b8b4b3, 598db06, 2f4c043/f533094, 이후 지적)의 블로커를 모두 근원 수정했고, e2e 드라이버는 저장소 stdlib-only 컨벤션 유지를 위해 저장소 외부에 둔다.

### Next

- 독립 재검토(범위 `3caa9ea..26aa51b` + 문서 커밋) 통과 후 사용자 승인을 받아 fast-forward-only 병합을 검토한다. push/원격 작업은 별도 승인이 필요하다.
- 잔여 Figma 범위(저장 목록 IssuePost 교체, IA20/IA21 세부, 시트 핸들/헤더 구조, 데드 룰 정리, `.page label`/`.ai-summary a` 600 근거 확인, lightbulb-filled 재익스포트 요청)는 TODO 참조.

### Notes

- 워크트리 위치가 tmp에서 안정 경로로 바뀌었다: `/Users/hacker/.local/state/opencode/worktrees/prism-release/app`. 세션 재시작 때 tmp가 두 번 초기화됐었고, 이후 편집은 즉시 커밋해 보호했다. 증거 스크린샷 일부는 초기화로 유실되어 재생성분만 존재한다.
- 독립 재검토 3회(357d782..4b8b4b3, 598db06, 2f4c043/f533094, 이후 지적)의 블로커를 모두 근원 수정했고, e2e 드라이버는 저장소 stdlib-only 컨벤션 유지를 위해 저장소 외부에 둔다.

### Next

- 독립 재검토(범위 `3caa9ea..f1c4460` + 문서 커밋) 통과 후 사용자 승인을 받아 fast-forward-only 병합을 검토한다. push/원격 작업은 별도 승인이 필요하다.
- 잔여 Figma 범위(저장 목록 IssuePost 교체 — Figma 도구 재접근 필요, IA20/IA21 세부, 시트 핸들/헤더 구조, 데드 룰 정리, `.page label`/`.ai-summary a` 600 근거 확인, lightbulb-filled 재익스포트 요청)는 TODO 참조.

## 2026-10-29 — Activity, M01, structured Briefing on `feat/activity`

### Completed

- Figma frame/fixture matrix: Activity saved/new-old/empty/guest (`31:2859`, `31:2990`, `31:3088`, `31:3535`), comments/empty (`31:3149`, `31:3323`), private thoughts/empty/read/edit/custom/saving/failure (`31:3384`, `31:3474`, `32:3487`, `32:3555`, `33:3580`, `35:4602`, `35:4678`), and M01 steps/saved/comment overlay (`4031:11131`, `4031:11170`, `4031:11209`, `4031:11248`, `4032:10494`). Debug fixture names remain in `README.md`.
- Connected Activity saved issues, own comments, private thoughts, M01 prompt and structured issue Briefing to live API routes; preserved article clients by using `/v1/me/saved-issues` for Activity. Comment navigation/API failures surface errors; buffer issue lookup distinguishes unavailable vs missing and can retry.
- Briefing save/unsave now calls issue-level mutations and updates from the authoritative Activity list; related Briefing retry re-fetches live issue data. Debug saved-old fixture matches Figma's saved/no-new-story state and retains `activity-unsaved` as a query alias.
- Follow-up review confirmed Q3 `kind:"custom"` is accepted and Q3 create/edit is API-tested; Activity comment edit/delete target `/v1/comments/:id`. The app helper now takes only `comment_id`, eliminating placeholder article ID `0`.
- App API helper regression test pins the comment-ID route. After removing article-ID guards from edit/delete, debug/release WASM checks, 42 Rust tests and plain WASM Clippy pass.
- App verification: debug and release WASM `cargo check`, 42 Rust tests, plain WASM Clippy `-D warnings`, Trunk build, and Python 8 tests passed. `cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings` still flags existing `src/screens/terms.rs` test-module ordering.

### Blockers

- Pixel/device acceptance is pending. No iOS build or device was run.
- Release commit `f240c01` was merged into `feat/activity` as `9fd53f9`; the separate `develop` worktree was not changed. Pixel/device acceptance remains pending.

### Notes

- Customer value: [Assumption] GIST student returning to a course-related issue to find saved items, comments, and private thoughts; [Assumption] noncommercial, incremental payment `$0`, no price anchor; [Risk] time-saving baseline unmeasured. No savings estimate is claimed.
- App/API remain separate git repositories. No push, deploy, remote migration, or remote seed occurred.

### Next

- Commits: Activity `80af4f1`; local release integration `9fd53f9`; comment-ID routing fix `612c8d3`. API-side commits are recorded in sibling `../prism-api/.agents/PROGRESS.md`. No push/deploy; continue with device acceptance only when a target is available.

## 2026-10-28 — Phase 5 Comments completion on `feat/comments-live`

### Completed

- Replaced the comments placeholder with an API-backed Comments tab: issue-resolved list, threaded replies, lightbulb reactions, edit/delete, report/block, profile stats, tone filter/reveal, AI tone/rewrite/SuggestBar, caret insertion, leave guard, and in-memory M01 draft handoff.
- Added all 38 `?prism-frame=` query mappings and the frame→fixture→renderer table in `README.md`; fixture sample data is debug-only.
- App commits on `feat/comments-live`: `8b0517c`, `53afe74`, `828b2ce`, `4137ae3`, `6ea80de`, `d43a2a1`, `f99af90`, `3a7305b`, `a34c4a3`, `6d7788e`, `7b95f53`. API contract/edited timestamp commits are listed in sibling `../prism-api/.agents/PROGRESS.md`.
- Verification on the current feature tree: `cargo check --target wasm32-unknown-unknown`, `cargo clippy --target wasm32-unknown-unknown -- -D warnings`, 44 Rust tests, `trunk build`, and 8 Python tests passed. Local D1 migration `0012_comments_edited_at.sql` was applied; remote migration/deploy was not.

### Blockers

- Remote D1 migrations `0009`–`0012` remain unapplied.
- Unsafe-link allowed-domain policy, accumulated-report auto-hide criteria, and report-result notification behavior are undecided in the Figma/product contract.
- Settings block-list navigation remains deferred. Diverse-opinion groups are an Opinion Map Phase 6 dependency and sort falls back to latest order without groups.
- Pixel-perfect simulator acceptance was not run.

### Notes

- Parent commit `8dfbe8c` had described the earlier placeholder as complete; the parent history is corrected by a later documentation commit without rewriting that commit.

### Next

- Add the documentation commits, run the required feature-branch checks, then fast-forward-only merge to local `develop`; no push or remote migration.

## 2026-10-27 — Phase 2 Figma Home 구현

### Completed

- Figma Home section `4091:13920`의 7개 화면 상태 및 IA05/M02/M03 sheet를 실제 node tree와 인계 메모에 맞춰 구현했다. Notification bell/reward 정책은 미정이므로 live 동작은 inert이고, issue save/comment/opinion-map 액션은 후속 section으로 남겼다.
- API `0009_home_view_cursors.sql`, `GET /v1/home`, authenticated `POST /v1/me/home-view`를 구현했다. 전체 active-generation 이슈 수는 페이지/카테고리와 무관하게 집계하고, interest match인 경우에만 추천 근거를 제공한다. Migration은 local D1에서만 적용했다.
- App Home feed runner에서 회원의 서버 cursor, guest-local cursor, 첫 페이지 성공 후 cursor advance, Figma filters/sheets/states와 debug-only fixtures를 연결했다. Sample copy/counts는 release WASM에서 제외됨을 검사했다.
- App checks: WASM check, Clippy, 39 Rust tests, Trunk build, Python 8 tests 통과. API typecheck 및 8 files/84 tests 통과. `cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings`는 기존 `src/screens/terms.rs` lint 때문에 실패했으나 기본 Clippy command는 통과했다.
- Commits: API `TBD`; App `TBD`; local feature branches fast-forward to each `develop`. No push, remote D1 apply, or Worker deploy.

### Blockers

- Figma memo leaves notification and attendance rewards behavior unspecified; Home does not activate them. Issue-level save target remains undecided because current API saves articles, and comments/opinion-map routes are later sections.
- Screenshot/simulator acceptance is out of scope and still pending.

### Notes

- The 393×852 iPhone Home frame uses final Figma semantic tokens. Debug fixtures are reachable via `?prism-frame=home-*` only in debug builds.

### Next

- Start Search section `4091:13925` as the next independent feature phase; keep the unresolved Home actions inactive until policy is decided.

## 2026-10-27 — 0.1.3 release preparation

### Completed

- Set app package, Tauri config, generated iOS Info.plist and XcodeGen project version/build metadata to `0.1.3`.
- Pre-commit validation passed: `cargo check --target wasm32-unknown-unknown`, `cargo clippy`, `cargo test` (31), `trunk build`, Python tests (8), `cargo check --workspace`, `cargo test --workspace` and `git diff --check`.
- The approved API category migration and Worker deployment are recorded in sibling `../prism-api/.agents/PROGRESS.md`.
- The first archive attempt hit the documented `memory.copy` wasm-opt limitation. For the retry, temporarily added `data-wasm-opt-params="--enable-bulk-memory-opt"` to the Rust link in `index.html`; the archive succeeded and the original file was restored.
- Archive: `src-tauri/gen/apple/build/prism_iOS.xcarchive`; bundle ID `com.norangtongdal.prism`; `CFBundleShortVersionString=0.1.3`, `CFBundleVersion=0.1.3`. `codesign --verify --deep --strict` reported the app valid on disk and satisfying its designated requirement.
- `xcodebuild -exportArchive` completed the App Store Connect upload: `Upload succeeded` / `** EXPORT SUCCEEDED **`. The final upload output said `Uploaded package is processing.`

### Blockers

- App Store Connect processing completion, Export Compliance, and TestFlight availability have not been independently confirmed. Upload acceptance alone does not establish release availability.

### Notes

- App version metadata is aligned at `0.1.3` and pushed. The temporary `index.html` parameter was restored; no persistent source/version change was made for the wasm-opt workaround. API migration/deployment completed separately.

### Next

- Check App Store Connect for 0.1.3 processing completion, Export Compliance, and TestFlight availability; then perform device acceptance before claiming the release is available.

## 2026-10-27 — Phase 2 홈 결정 및 준비

### Completed

- Phase 2 계약을 사용자 문구 그대로 기록했다: 계정별 서버 cursor, 전체 이슈 서버 집계, 성공한 피드 로드 후 cursor 갱신, 관심사 일치 시에만 추천 이유 (DEC-012; parent DEC-010, API DEC-002).
- Release build가 debug-only failure fixture를 참조하지 않도록 `#[cfg(debug_assertions)]`를 fixture 주입부에 적용하고 Release 경고도 제거했다.

### Blockers

- Phase 2 구현은 시작하지 않았다. UI·API·migration 및 계약 테스트가 후속이다.

### Notes

- 원격 D1 및 Worker 배포는 범위 밖이다.

### Next

- `feat/home`에서 Figma 홈 구현, API cursor contract 연동, 게스트 로컬 cursor를 구현하고 오류·성공 경로를 테스트한다.

## 2026-10-27 — Final Figma category contract (category-contract)

### Completed

- Replaced the app category constants and contract test with `정치, 사회, 경제, 국제, 환경, 과학·기술, 교육, 문화` (DEC-010; cross-project parent DEC-009).
- Updated the API source mapping and local D1 migration `0008_figma_categories.sql`: `/tech`→`과학·기술`; `환경`/`교육` stay selectable but unmapped; legacy `IT과학` is converted and `생활`/`스포츠` values/articles are removed where no user FK dependents prevent it.
- Applied migrations through `0008` to local D1 only. Migration tests verify conversion, legacy removal, and atomic failure preserving comments/interests when a retired article has user references.
- API `npm run typecheck`, `npm test` (79), local-only Wrangler migration and post-migration category query passed. App `cargo check`, `cargo clippy`, `cargo test` (26) passed on `feat/category-contract`; commit `cb0e8e2` was fast-forward merged into `develop`, where all five required app checks passed.

### Blockers

- No category-code blocker. `환경` and `교육` remain unmapped to Daum sources; old referenced unsupported articles cause the migration to fail atomically instead of deleting user data. Remote apply is not approved or performed.

### Notes

- The category contract was isolated on matching `feat/category-contract` branches in app and API; API merge commit is `2385d95`, app merge commit is `cb0e8e2`, and parent decision commit `01bc3b7` is separate.

### Next

- Phase 1 is blocked before implementation by the email-only/SSO Figma login controls versus the existing email+password API contract. Resolve that flow before creating `feat/onboarding-auth`.

## 2026-10-27 — Phase 1 start/login frames (feature branch)

### Completed

- Implemented the 13 section `4091:13913` screen states, added the IA01 screen, and routed first-run/returning users through Start. Onboarding copy and its Figma 1/3–3/3 sequence are updated to the final handoff.
- Reused the existing email/password API after an email-first login screen and additional password step; signup uses password → terms → interests. Kakao/Google/Apple buttons display Figma labels and show `준비 중` without making a request.
- Rebuilt the terms and interests surfaces with final Figma copy/layout and the shared primitives. Agreement rows remain research/mock labels already present in the repo; no legal terms are invented. Interests persist through existing GET/PUT endpoints.
- Added debug-only `?prism-frame=` entry points for all 13 Figma frame states plus password-step fixtures; local debug fixtures bypass auth/session/interest network requests. Release WASM build completed and a string check found the fixture route tokens absent.
- Feature commit `386beac` was fast-forward merged into `develop`; follow-up fix `eecb4d7` corrects Figma character aspect ratios and was also fast-forward merged. All five app checks passed on final merged `develop`: wasm check, Clippy, 31 Rust tests, Trunk build, 8 Python tests. Release target check/build passed; a string scan confirms debug fixture tokens are absent from optimized WASM.

### Blockers

- No product/API decision blocker. Actual social sign-in is a user-approved nonfunctional placeholder. Legal-text/detail navigation remains unavailable in Figma/repo; no legal copy was invented. Final visual 393×852 screenshot comparison remains a later phase.

### Notes

- Figma-specified sub-AA combinations remain per user blanket exception DEC-009; known extra disabled-state examples include tertiary `#A9A7B1` on white `2.37:1` / disabled fill `#E6E6E9` `1.91:1`, danger `#E5484D` on white `3.91:1`, and brand `#6478FF` on white `3.70:1`.
- `cargo fmt -- --check` was separately inspected; stable rustfmt cannot honor existing nightly-only repository settings and reports formatting differences in older sources. Only newly added helper files were formatted; no broad repository reformat was applied.

### Next

- Screenshot acceptance for this and remaining sections is scheduled for the final phase. Both feature and develop branches are local; no push was performed.

## 2026-10-27 — Phase 0 shared design foundation

### Completed

- Replaced the superseded Figma reference with final file `tTZI0OhLwdCGmbT7RSi0Si`, recorded the 9 UI sections, and added semantic tokens for Figma colors, Pretendard type sizes/line heights, spacing, radii, and shadows.
- Added reusable button, card, chip, comment/reply/activity, reaction/suggestion, opinion-map bubble, and settings row/toggle Leptos components. The onboarding Primary CTA uses the shared button primitive; other screens remain unchanged.
- Phase 1 on `feat/onboarding-auth`: added Start, final onboarding copy/illustration states, Figma-layout email login and API-backed password step, signup password→terms→interests, Figma SSO buttons with notice-only behavior, terms all-required checkbox state, and interests GET/PUT UI.
- Added all 13 debug-only query fixtures (`?prism-frame=<id>`); release wasm build succeeds and has none of the fixture route tokens in its strings.
- Pre-merge checks passed on the feature branch: wasm check, Clippy, 30 Rust tests, Trunk build, and 8 Python tests. Release check/build also passed.
- The user approved retaining every Figma-specified color combination verbatim (“전부 Figma 그대로 (일괄 예외)”). Known sub-AA examples and blanket policy are recorded in DEC-009.
- Commits `c6161f7`, `ca6eae8`, and `781f8e0` are on `develop` after a fast-forward merge from `feat/design-system`. Final `develop` verification passed: WASM check, Clippy, 26 Rust tests, Trunk build, and 8 Python tests.

### Blockers

- No code blocker. Full 393×852 simulator screenshot comparison remains deferred to the final design acceptance round.

### Notes

- `cargo fmt -- --check` was separately attempted; existing repository-wide formatting differences and stable-rustfmt warnings make it fail. No broad reformat was applied. The separate initial Info.plist commit used `chore(app):` per the user instruction; later work follows repository `type<scope>:` history.

### Next

- The 393×852 iOS simulator visual comparison remains scheduled with the other section acceptance checks. The checkout is `develop`; no remote push was performed.

## 2026-10-27 — 0.1.2 iOS archive 및 App Store Connect 업로드

### Completed

- 기존 0.1.1보다 높은 앱 버전/`CFBundleVersion` 0.1.2를 설정하고 `b3c6088 chore<app>: bump iOS release to 0.1.2`로 커밋했다.
- 기존 `origin/feat/basic`의 `77af374`에서 앱 업로드 기록 `1042e1d`까지 push했다. API `main`도 `d692824..ff747da`로 기존 origin에 push됐다.
- `cargo check --workspace`, `cargo test --workspace` (26 tests), `git diff --check`를 통과했다. `cargo tauri ios build --ci --archive-only --export-method app-store-connect`로 0.1.2 archive를 생성하고 `xcodebuild -exportArchive`의 App Store Connect 업로드가 `Upload succeeded` / `** EXPORT SUCCEEDED **`를 보고했다.

### Blockers

- App Store Connect processing 완료, Export Compliance, TestFlight 설치·기기 수용 검증은 확인하지 않았다. 업로드 성공만 확인했다.

### Notes

- Trunk `wasm-opt` 123/126이 Rust 출력의 `memory.copy`를 기본 설정에서 거부했다. Archive 시에만 `index.html`에 `data-wasm-opt-params="--enable-bulk-memory-opt"`를 임시 지정해 최적화를 유지했고, 성공 후 원본으로 복원했다. 현재 저장소 기본 설정으로 같은 archive를 재생성하면 오류가 재현될 수 있다.
- 첫 export는 `rsync`의 서로 다른 버전(`/usr/bin/rsync`와 Homebrew 3.5.1)이 충돌해 `Copy failed`였다. 재시도에서 system binaries가 먼저 선택되도록 `PATH`를 설정해 업로드했다. 새 인증정보를 생성하거나 읽지 않았다.

### Next

- App Store Connect의 0.1.2 processing·준수 상태를 확인하고 publisher 권리 재확인 및 iOS 기기 수용 검증을 마친 뒤 배포 범위를 결정한다.

## 2026-10-27 — P5 운영 검증 및 CI

### Completed

- 앱 GitHub Actions에서 workspace 테스트, wasm32 check, `prism-ui` wasm Clippy deny warnings, Python unittest를 실행하도록 구성했다. CI에는 secret을 사용하지 않는다.
- 변경 없이 release profile 설정을 non-root `src-tauri/Cargo.toml`에서 workspace root `Cargo.toml`로 옮겼다. `cargo test --workspace`에서 무시되는 profile 경고가 사라졌다.
- 검증: workspace tests 26개, wasm check, wasm Clippy `-D warnings`, Python tests 8개, `git diff --check` 통과.

### Blockers

- CI/profile 차단 사항은 없다. iOS/macOS 기기의 Keychain·접근성 수용 검증은 P4 잔여다.

### Notes

- API 소유 session cleanup, database index, auth limiter, cron metrics는 부모 handoff와 API 저장소에 기록한다. 앱 commit에는 앱 소유 파일만 포함한다.

### Next

- 배포 전 simulator/device에서 iOS/macOS Keychain 복원, 만료 세션 로그인 라우팅, modal focus/scroll 동작을 확인한다.

## 2026-10-27 — P4 앱 요약·이슈·세션·접근성

### Completed

- Article and issue summaries now render only when text is present and `ai_generated` is true; text is ordinary escaped Leptos text, with explicit AI labels, safe source links, and metadata fallback. Added the public multi-outlet issue comparison screen using `GET /v1/issues`.
- Added 20-item home/explore pagination with a 1000-item cap, load-more/end states, page replacement on retry, and `RequestEpoch` stale-response protection.
- Added iOS/macOS Keychain token persistence through exact-pinned `keyring = 3.6.3` (`apple-native`), launch restore, compensating logout if storage fails, generation-bound 401 handling, and token-matched Keychain deletion. No token enters localStorage. DEC-007 records the user's choice.
- Mapped API error codes to distinct Korean copy, added pure tests for error mapping, summary visibility, pagination, and session restore/expiry. Confirmed `greet` had no remaining references and removed it.
- Added dialog focus restoration to opener and body scroll lock/unlock including component cleanup. Added progress and decision records; parent P4 status is coordinated in `../.agents/HANDOFF.md`.
- Automated verification: workspace Rust tests, wasm target check, prism-ui wasm Clippy with `-D warnings`, Python tests and `git diff --check` passed. Device/simulator accessibility and Keychain tests were not run.

### Blockers

- No code blocker. iOS/macOS Keychain behavior and visual/keyboard/VoiceOver accessibility still require a device or simulator acceptance check.

### Notes

- Browser-only Trunk preview explicitly reports that its session lasts only for that run; no browser storage fallback is used. Native iOS/macOS Tauri mode requires the Keychain command to succeed before accepting the session.
- Reviews found and the implementation fixed stale 401/session-generation, browser-preview persistence ambiguity, server-session compensation after Keychain write failure, saved-list account-generation checks, URL authority validation, same-process Keychain deletion races, and a forgeable page-event session-expiry boundary. Final focused security re-review found no remaining Critical/High/Medium finding. Process-local serialization does not claim cross-process atomicity.
- P4 당시 non-root Cargo profile 경고는 P5에서 workspace root로 옮겨 해결했다.

### Next

- Verify iOS/macOS Keychain persistence, expired-session route to login, and modal focus/scroll behavior on simulator/device before distribution.

## 2026-10-26 — 8개 공통 카테고리 계약 (DEC-006)

### Completed

- API와 앱의 카테고리를 정치·경제·사회·국제·IT과학·문화·생활·스포츠 순으로 통일하고 `src/types.rs` 계약 테스트를 추가했다.
- 부모 `.agents/HANDOFF.md`에 제품 방향/구현 단계/위험을 기록했다. API 쪽에서는 legacy `기술` rows를 옮기는 신규 migration을 작성하고 로컬 test DB에서 articles/interests 및 중복 관심사 병합을 검증했다.
- 검증: API Vitest 30개와 TypeScript typecheck 통과, workspace Rust tests 18개 통과.

### Blockers

- API의 `0002_eight_categories.sql`은 운영 D1에 적용하지 않았다. 원격 migration은 별도 승인 전 금지한다.
- 직접 크롤러·본문 저장·clustering·OpenRouter summaries는 다음 구현 단계다. 크롤링 권리/robots/약관도 미확정이다.

### Notes

- API Git 저장소는 이미 독립 `.git`과 기존 commit/`origin` remote가 확인되어 재초기화 또는 원격 작업하지 않았다.

### Next

- `.agents/HANDOFF.md`의 P1에서 법적/robots/host allowlist 조건을 확인한 후 크롤러를 구현한다.

## 2026-10-26 — 공개 샘플 피드 및 iOS 0.1.1 업로드

### Completed

- Production D1에 승인된 가상 샘플 기사 6개(id 1–6)를 넣었고 `https://prism.bdev.io` API에서 확인했다. 공개 클라이언트에도 보인다. 별도 승인이 있기 전까지 유지하며 삭제하거나 재시드하지 않는다.
- `src-tauri/tauri.conf.json`의 0.1.1 설정으로 Apple Distribution 서명 Team `SVRJUE76G4`의 archive를 App Store Connect 전송 단계까지 업로드했다(업로드 UUID `299e0b39-5334-4812-8ee6-17eebf17c559`).
- 앱 검증: Rust 테스트 17개 및 wasm Clippy 통과. API 검증: 테스트 29개 통과. iPhone 0.1.0 로그인이 사용자 확인으로 성공했다.

### Blockers

- App Store Connect의 처리 완료, TestFlight 제공 여부/접근 및 Export Compliance 상태는 확인되지 않았다. 업로드 성공은 처리 완료나 배포 가능 상태를 뜻하지 않는다.
- iPhone에서 0.1.1 설치 및 운영 API 피드 smoke는 아직 확인되지 않았다. 사용자 확인은 0.1.0 로그인에 한정된다.

### Notes

- 앱의 기본 API host는 이미 `https://prism.bdev.io`이며 Tauri production CSP도 이를 허용한다. 이전 네트워크 실패 원인은 확인되지 않았으므로 추측성 API 변경은 하지 않았다.
- `cargo audit`의 Tokio 경고가 현재 코드에서 도달 가능한 경로인지 검증되지 않았다.

### Next

- App Store Connect processing 상태와 Export Compliance를 확인하고, TestFlight에서 0.1.1 설치 후 iPhone 피드/API 성공 및 실패 경로를 smoke-test한다.

## 2026-10-26 — production native scrypt 교체

### Completed

- Production D1에서 deploy 직전 사용자 수 0을 확인했다. `node:crypto` scrypt `N=2^15,r=8,p=3`, key 32 bytes, salt 16 bytes, `maxmem=64 MiB`로 바꾸고 Argon2id legacy code 및 `@noble/hashes`를 제거했다. hash format은 `scrypt$ln=15,r=8,p=3$...`이며 입력 파라미터는 승인된 OWASP 프로파일만 허용한다.
- Vitest workerd에서 scrypt hash는 98ms wall time으로 성공했다. `npm run typecheck`, 전체 테스트 23개, `npm audit`, `npm audit --omit=dev`가 통과했다.
- Worker version `91d64e39-0202-4936-b8fb-c8182e2ae638`를 기존 D1·Rate Limit binding·`prism.bdev.io`·cron 설정으로 재배포했다.
- Production GraphQL window `2026-10-26T06:31:00Z`–`06:32:00Z`: requests 8, CPU P50 746µs, CPU P99 235,184µs, wall P99 481,220µs. Nonexistent-email login 401, curl total 0.971196s. Window에는 그 login 한 건과 일반 smoke 요청 7건이 있었다.

### Blockers

- GraphQL P99는 혼합된 8개 production requests의 percentile이며 KDF 단일 span은 제공하지 않는다. 따라서 235,184µs는 dummy scrypt login의 production CPU proxy다.
- Rate Limit binding은 location별 approximate/eventually consistent이다. Provider keys는 미설정이며 실제 ingestion은 확인하지 않았다.

### Notes

- 93ms/hash 기존 Argon2id test benchmark는 production CPU P99 1,460,756µs를 약 15배 과소평가했다. Current scrypt limiter 30/min을 production P99 proxy로 계산하면 약 7.06 CPU seconds/minute/location이다.
- Test runtime의 예전 `2025-09-02` compatibility fallback warning은 Vitest plugin upgrade 이후 재현되지 않았다.

### Next

- Provider secrets는 별도 승인 후 설정한다. 만료된 session row 정리 및 실제 기기 흐름은 별도 범위다.

## 2026-10-26 — Worker 보안 검토 후속 및 전역 해시 제한

### Completed

- 리뷰·보안 지적을 반영해 interests 교체를 D1 batch transaction으로 묶고, 요청 body를 Content-Length 없이 스트리밍 제한하며, Bearer token 형식을 엄격히 검증했다. Python `html.unescape`와 일치하도록 HTML5 named/numeric entity decoding을 추가했다. 중복 가입은 Python과 같이 409를 반환하되 해시는 한 번만 수행한다.
- D1 IP 제한 뒤 고정 키 Workers Rate Limiting binding(`PASSWORD_HASH_LIMITER`, namespace `2414291535942553`, 30회/60초/location)을 추가했다. 사용자 승인 trade-off: 대규모 공격 중 정상 사용도 잠시 429를 받을 수 있다.
- Vitest plugin을 `@cloudflare/vitest-plugin` 1.4.7 / Vitest 5.0.5로 올리고 의존성 보안 업데이트를 적용했다. Vitest 22개, typecheck 및 npm audit 모두 통과했다.
- Worker version `f8df1efe-26e7-4e92-9b08-6b0f746d9d9c`를 `prism.bdev.io`에 재배포했다. Production smoke: health 200 + 보안 헤더, saved 401, Tauri preflight 204, evil origin 403, categories 200, 존재하지 않는 계정 login 401 (`time_total=2.135820s`), 잘못된 Bearer 401.

### Blockers

- Cloudflare Rate Limiting은 location별 근사·eventually consistent 제한이므로 임계값을 넘길 수 있다. 별도 KDF CPU span은 없고 GraphQL 결과는 혼합 요청 percentile이다.
- 제공자 키는 여전히 승인 범위 밖이며 live ingestion은 확인하지 않았다.

### Notes

- 10개 기존 Worker의 최신 version bindings를 Cloudflare API로 read-only 확인했고 `ratelimit` binding은 발견하지 않았다. 이전 Argon2id production CPU P99는 약 1.46s/hash였고, scrypt 교체 결과 및 현재 rate cap 추정치는 이 파일 상단의 최신 entry를 따른다.
- duplicate registration은 HTTP 409로 이메일 등록 여부를 노출한다. Python API와 동작 일치를 유지하기 위해 이 enumeration risk를 수용했다.
- npm 보안 검사는 `npm audit` 및 `npm audit --omit=dev` 모두 취약점 0건. 현재 vitest 실행에서 compatibility-date fallback warning은 재현되지 않았다.

### Next

- 제공자 secret은 별도 승인 후 설정한다. iOS/실기기 앱 흐름은 별도 검증한다.

## 2026-10-26 — Cloudflare Worker API 전환

### Completed

- 형제 프로젝트의 Python/Docker API를 TypeScript Cloudflare Worker, D1 스키마, 매시간 Cron Trigger 및 Worker API 테스트로 대체했다. 앱 기본 API는 `https://prism.bdev.io`이며 운영·개발 CSP에서 배포 API와 로컬 Wrangler 주소를 분리했다.
- 제공자 자격증명은 명시된 범위에 따라 배포하지 않았다. 키를 설정할 때까지 API는 빈 피드를 반환한다.

### Blockers

- 실제 자격증명을 통한 제공자 수집은 검증하지 않았다. 승인된 범위에서 키를 설정하지 않았다.
- 당시 workerd test benchmark의 Argon2id wall time은 약 92ms였으나 이후 production GraphQL CPU P99는 약 1.46s였고, 해당 test benchmark는 운영 비용을 과소평가했다. 당시 테스트에서 보인 `2025-09-02` compatibility-date fallback은 Vitest plugin upgrade 후 해소됐다.

### Notes

- API 원본은 `/private/var/folders/dc/jl2vnvjx7wg294hnm6lfxj7c0000gn/T/opencode/prism-api-python-backup.tgz`에 백업했다.
- D1 `prism-api` (`151a6c19-76ee-4203-bf0c-7ca23c2eb26d`)와 Worker 버전 `ee160ed7-8b6c-46f9-8245-65be8a12a893`를 사용자 지정 도메인 `prism.bdev.io`, cron `0 * * * *`로 배포했다. Smoke test: health 200 + 보안 헤더, 비인증 저장 목록 401, 허용 preflight 204, 거부 preflight 403, categories 200.
- 검증 당시: `npm ci`, `npx tsc --noEmit`, `npx vitest run`(10개), 앱 `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(17개), `trunk build`, 앱 Python 테스트(8개)가 통과했다. Argon2id의 92ms workerd 결과는 이후 production 측정으로 대체되었다.

### Next

- 제공자 키는 별도 사용자 승인을 받은 뒤 Worker secret으로 설정하고 실제 데스크톱/iOS 사용자 흐름을 별도로 확인한다.

## 2026-10-26 — 앱·API 경계 점검 및 로그아웃 연결

### Completed

- 앱·API를 함께 점검하고 서버에 이미 있던 세션 폐기 경로를 앱의 로그아웃 화면에 연결했다. 서버 확인 후에만 계정 토큰·검색 기록·선택 기사·필터를 지우며, 실패 시 서버 세션이 남을 수 있음을 밝히는 기기 전용 종료를 제공한다.
- 요청 세대와 토큰을 함께 확인하여 로그아웃 응답이 교체된 계정에 적용되지 않도록 하고, API 통합 검사에 미인증·중복 로그아웃 실패를 추가했다.
- wasm 검사·Clippy·Trunk 빌드와 Rust 테스트 17개, 앱 Python 테스트 7개, 백엔드 테스트 5개 및 Compose 설정 검사를 통과했다.
- 별도 임시 Docker 컨테이너에서 `/health` 200 및 미인증 저장 목록 401을 확인하고 컨테이너를 정리했다.

### Blockers

- 실제 브라우저/iOS 사용자 여정, Compose 기본 호스트 포트 구동·공급자 데이터, 운영 HTTPS API 주소는 아직 검증하지 못했다. 기본 `127.0.0.1:8000`은 기존 `pll-svc-graph` 컨테이너와 충돌하므로 해당 서비스는 건드리지 않았다. 인증 시도 제한은 현재 서버 프로세스 내 IP별 카운터라 다중 IP·재시작에 취약하다.

### Notes

- `cargo audit`의 `glib`·`tokio` unsoundness 경고 및 비유지보수 의존성은 별도 영향 분석이 필요하다. 계정 자동 복원 정책은 미정이므로 메모리 토큰만 유지한다.
- 실패한 Compose 기동이 빈 `prism-api_prism-data` 이름 붙은 볼륨을 생성했다. 사용자 승인 없이 삭제하지 않았다.

### Next

- 브라우저 및 iOS에서 로그인→로그아웃 성공·네트워크 실패·기기 전용 종료를 확인하고, 운영 API origin과 인증 시도 제한 정책을 확정한다.

## 2026-10-26 — Figma 진입 경로와 최근 검색어 재확인

### Completed

- Figma의 01 스플래시 인계와 03 최근 검색어 상태를 다시 확인하고, 완료 표시가 정확히 `yes`일 때만 재방문으로 판정하도록 수정했다. 첫 실행은 온보딩, 로그인하지 않은 재방문은 시작/로그인, 활성 세션은 홈으로 가도록 순수 전이와 테스트를 추가했다.
- 최근 검색어를 앱 실행 동안 공유하여 탐색 화면을 나갔다 돌아와도 유지하고, 기기 저장소에는 기록하지 않도록 했다. wasm 검사·Clippy·Trunk 빌드, Rust 테스트 15개, 앱 Python 테스트 7개, 백엔드 테스트 5개, Compose 설정 검사를 통과했다.

### Blockers

- 인증 토큰이 메모리에만 있으므로 앱을 재시작한 뒤 인증 세션 복원은 제공하지 않는다. Docker 실행·공급자 실데이터·iOS 실화면은 이번 검증에 포함되지 않았다.

### Notes

- 확인한 공개 Figma 파일의 최종 수정 시각은 2026-10-19로, 이후 새 디자인 개정이 확인된 것은 아니다. 기존 인계와 구현 사이의 차이를 바로잡았다.

### Next

- 세션 복원 여부를 제품·보안 계약으로 결정하고, 남은 화면별 Figma 상태 및 실제 iOS 동작을 검증한다.

## 2026-10-19 — 01~07 화면별 서브에이전트 구현·통합

### Completed

- 7개 Figma 섹션을 개별 `src/screens/{onboarding,home,explore,briefing,account,saved,states}.rs`로 구현하고 `app.rs`의 화면 전환·공통 상태·CSS에 연결했다. 기존 기록 화면은 `src/records.rs`에서 확장했다.
- 리뷰에서 확인한 분야만 선택했을 때의 조회 누락, API보다 긴 검색어 허용, 관심 분야 응답 경합을 수정했다. Rust 테스트 14개, 앱 자산 검사 4개, 백엔드 테스트 5개와 Clippy·Trunk 빌드를 통과했다.

### Blockers

- Docker 데몬·실제 네이버/카카오 API 자격증명·iOS 기기 검증 환경을 확보하지 못했다. 전체 Figma 상태와 사용자 여정의 실기기 수용 검증은 남았다.

### Notes

- 기사 제목·언론사·링크만 표시하며 약관·알림·보상은 MockUp이다. 출처 링크만으로 검증된 논점·기사 요약을 만들지 않는다.
- 전체 기사에 걸친 내 댓글, 생각 기록 수정·삭제, 답글·좋아요는 백엔드 계약이 없어 미구현이다. Figma 관심 분야 8개와 서버 5개도 아직 다르다.
- 온보딩 원문 중 지원하지 않는 요약·입장 주장 문구와 장식용 선택 표시를 제거했다. 기존 미커밋 자산은 보존했다.

### Next

- API 미지원 활동 기능의 계약을 확정하고 화면별 통합/기기 테스트를 수행한다. 운영 HTTPS API origin이 정해지면 CSP/CORS를 검증한다.

## 2026-10-19 — 01~07 연구용 기본 흐름

### Completed

- 사용자 결정에 따라 01~07 기초 탐색, 이메일 가입·로그인, 저장·댓글·생각 기록, 오류·빈 상태와 연구용 MockUp을 연결하고 `../prism-api`에 Docker·SQLite·제공자별 메타데이터 수집을 추가했다(DEC-002).
- 백엔드 HTTP 통합 테스트 5개, Rust 정적 분석·테스트 3개, Trunk 번들, 자산 검사 4개를 통과했다. 실제 공급자 API 키는 제공되지 않았다.

### Blockers

- Docker 데몬 소켓이 없어 컨테이너 실행을 검증하지 못했다. iOS 시뮬레이터/실기기 탐색, 실제 제공자 키로 기사 적재 및 전체 디자인 상태 수용 테스트는 미완료다.
- 실기기/운영 HTTPS API 주소와 CSP/CORS 연동은 환경 정보를 받은 뒤 검증해야 한다.

### Notes

- 기존 브랜드·번들 아이콘의 미커밋 변경을 유지했다. 새 형제 디렉터리는 기존 앱 Git 저장소에 포함되지 않는다.
- 기사 요약/본문·자동 주장 분류는 제공하지 않는다. 이메일 소유 확인·복구도 사용자 결정상 제공하지 않는다.
- 화면 간 검색 요청 세대 검증으로 오래된 응답의 상태 덮어쓰기를 방지했고, 로그인 후 관심사 조회 실패를 명시적으로 표시한다.

### Next

- Docker 엔진과 제공자 키를 준비해 실제 기사 유입과 네트워크 실패를 검증하고 iOS 기기에서 01~07의 개별 화면·디자인·성공/실패를 확인한다.

## 2026-10-19

### Completed

- 최종 Figma 파일의 `Handoff`, `component`, `Prism UI` 세 페이지와 7개 UI 섹션을 확인했다.
- `Logo/*`, 11종 `Character/*`, 68종 outline + 6종 filled `Icon/*` 자산을 전달용 Figma에서 확보하고 기존 삼각형 로고를 대체했다.
- 환영 화면에 새 브랜드 블루와 원본 이미지를 적용하고, 데스크톱/iOS 번들 아이콘 슬롯을 새 심볼로 재생성했다.
- README 및 6개 프로젝트 문서에 최신 범위·방향·미정 항목을 반영했다.
- `cargo check --target wasm32-unknown-unknown`, `cargo clippy --all-targets --target wasm32-unknown-unknown -- -D warnings`, `cargo test`(Rust 테스트 0개), `trunk build` 및 자산 검증용 Python 단위 테스트 4개가 통과했다. 비루트 Cargo 패키지의 profile 무시 경고는 유지된다.

### Blockers

- iOS 시뮬레이터/실기기 시각 검증과 최종 제품 화면 구현은 아직 완료되지 않았다.
- Figma에서 제공된 심볼은 흰 배경의 래스터 이미지다. 배경 없는 벡터 원본은 확보되지 않았다.
- 알림·보상/로그인·약관/데이터 출처 등 일부 서비스 계약과 외부 이미지 사용 권리는 미확정이다.

### Notes

- 예전 brand-kit의 A/B/C 세 색 로고는 새 전달용 Figma의 방사형 블루 심볼과 다르다(DEC-001).
- Figma Handoff는 화면 샘플 데이터를 가상으로 명시하고 로고·아이콘 SVG/PNG 선행 내보내기를 완료하지 않은 상태였다. 이번 자산은 해당 컴포넌트에서 직접 추출했다.
- 기존 환영 화면의 버튼 문구를 실제 인사말 동작에 맞춰 변경했다. 기존 `greet` 명령의 실패 처리와 Tauri의 비활성 CSP는 별도 후속 보안 점검이 필요하다.
- 빌드/테스트 결과는 이번 작업 종료 보고에 따르며, 기기 검증으로 대체할 수 없다.

### Next

- 개발자 핸드오프의 미정 내용을 제품 담당자와 확정하고 전체 화면 구현을 계획한다.
- iOS 시뮬레이터/기기 화면에서 실제 앱 아이콘, 색상, 서체, 로고를 확인한다.

## 2026-10-08

### Completed

- 최초 브랜드 키트의 Pretendard와 구형 삼각형 로고를 환영 화면에 연결하고 6개 프로젝트 문서를 생성했다. 2026-10-19 최종 전달용 디자인으로 대체했다.

### Blockers

- 최초 작업 당시 iOS 실화면은 검증하지 않았다.

## 2026-10-27 — Phase 3 Search clippy warning cleanup

### 완료

- `cargo clippy` 경고 3종 제거: `SORTS` 상수, `sort_label` 함수 및 테스트 단언 삭제; `Explore`에서 미사용 `pagination` 파라미터 제거(app.rs 호출부 동시 갱신).
- `README.md`에 Phase 3 Search 디버그 fixture 5종 표 추가; 상단 요약에 Phase 3 반영.
- `.agents/TODO.md`에 Phase 3 Search 완료 항목 추가.
- app 5개 checks 통과, `cargo clippy` 경고 0.

### 다음

- Redesign Phase 4 Briefing (`4091:13930`).

## 2026-10-27 — Phase 4 Figma Briefing 구현

### 완료

- Figma section `4091:13928` 프레임 6종(collapsed/expanded/loading/related-error/unavailable/sources-sheet) 구현.
- 브리핑 탭 헤더(브리핑/댓글/의견 지도), 출처·업데이트 버튼, 히어로 사진, 핵심 요약, 뉴스 본문, 미확인 내용, IA09 관점 비교(collapsed/expanded), IA10 관련 기사·영상, 하단 CTA, 출처·업데이트 바텀시트 구현.
- debug-only fixtures 6종 추가; release wasm 미포함 검증.
- API 변경 없음 (기존 /v1/articles/:id/perspectives 재사용). 중립 본문/미확인 내용/구조화된 관점은 API 미지원 → summary 기반 fallback + TODO.
- app 5개 checks 통과, clippy 경고 0.

### 다음

- Redesign Phase 5 Comments.

## 2026-10-27 — Phase 5 Figma Comments 구현

### 완료

- Figma section `4091:13932` 38개 debug fixture 구현 및 파싱 테스트.
- issue-level 댓글 API (threads/reactions/sort/filter/report/block/profile/AI tone-check fallback) 백엔드 완료.
- Comments 화면 Briefing 탭에 연결.

### 다음

- Redesign Phase 6 Opinion Map.
