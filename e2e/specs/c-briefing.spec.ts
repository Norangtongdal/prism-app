// QA 1순위 · C 브리핑 (C-01 … C-09). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Route } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { FIXTURE, API, openIssueFromHome, signUp } from "./support";

// A 1x1 transparent PNG used when the photo request is allowed through.
const PNG_1X1 = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=", "base64");

const tabs = (page: import("@playwright/test").Page) => page.getByRole("navigation", { name: "이슈 메뉴" });

test.describe("C 브리핑", () => {
  test("C-01 공통 틀: 뒤로가기와 저장, 탭 3개(브리핑·댓글·의견 지도), 분야·제목·출처 줄", async ({ page }) => {
    // Adjusted per DEC-261124-kept-excluded-features-c4f1: the issue save toggle is kept.
    // Original TC expected "뒤로가기만, 저장 아이콘 없음"; the adjusted expectation is the save toggle present.
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.getByRole("button", { name: "목록으로" })).toBeVisible();
    await expect(tabs(page).getByRole("button")).toHaveCount(3);
    await expect(page.locator(".save-toggle")).toHaveCount(1);
  });

  test("C-02 탭 3개를 오가도 같은 이슈 유지, 이슈 목록 재로딩 없음", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    // Warm up: visit every tab once so the shared issue feed is loaded, then count only the revisits.
    await tabs(page).getByRole("button", { name: "댓글" }).click();
    await tabs(page).getByRole("button", { name: "의견 지도" }).click();
    await tabs(page).getByRole("button", { name: "브리핑" }).click();
    let issueListRequests = 0;
    page.on("request", request => {
      if (new URL(request.url()).pathname === "/v1/issues") issueListRequests += 1;
    });
    await tabs(page).getByRole("button", { name: "댓글" }).click();
    await tabs(page).getByRole("button", { name: "의견 지도" }).click();
    await tabs(page).getByRole("button", { name: "브리핑" }).click();
    await expect(page.locator("body")).toContainText(FIXTURE.photoIssue.title.slice(0, 4));
    expect(issueListRequests).toBe(0);
  });

  test("C-03 질문 → 30초 상황 정리 → 영향 카드 순서, 관점 비교 없음", async ({ page }) => {
    // Adjusted per DEC-261124-briefing-redesign-4a1c: the briefing follows the redesign mockup.
    // Original TC expected 핵심 요약 before the body; the summary box is removed and 30초 상황 정리 replaces it.
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.getByText("30초 상황 정리")).toBeVisible();
    await expect(page.getByText("관점 비교")).toHaveCount(0);
    await expect(page.getByText("관련 기사")).toHaveCount(0);
    const question = await page.locator(".briefing-question").boundingBox();
    const situation = await page.locator(".briefing-situation").boundingBox();
    const impact = await page.locator(".impact-applies").boundingBox();
    expect(question && situation && impact && question.y < situation.y && situation.y < impact.y).toBeTruthy();
  });

  test("C-04 사진 없는 이슈: 사진 자리 없이 핵심 요약부터", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noPhotoIssue.title, "브리핑");
    // Adjusted per DEC-261124-briefing-redesign-4a1c: the photo is not shown on the briefing tab.
    await expect(page.locator(".briefing-photo, .detail-photo, img.briefing-hero, .briefing-hero")).toHaveCount(0);
  });

  test("C-05 '내 생각 정리하기' 하단 고정, 본문 마지막 문단을 가리지 않음", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    const cta = page.getByRole("button", { name: "내 생각 정리하기" });
    await expect(cta).toBeVisible();
    const box = await cta.boundingBox();
    expect(box && box.y + box.height).toBeLessThanOrEqual(844 + 1);
  });

  test("C-06 '내 생각 정리하기' 탭 → 생각 버퍼 1/3 열림", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await page.getByRole("button", { name: "내 생각 정리하기" }).click();
    await expect(page.getByRole("dialog", { name: "내 생각 정리" })).toBeVisible();
    await expect(page.getByText("1/3").first()).toBeVisible();
  });

  test("C-07 느린 네트워크: 스켈레톤 표시 후 브리핑으로 전환", async ({ page }) => {
    await signUp(page);
    let release!: () => void;
    const delayed = new Promise<void>(resolve => { release = resolve; });
    await page.route(`**/v1/issues/${FIXTURE.photoIssue.id}`, async (route: Route) => {
      await delayed;
      await route.continue();
    });
    await page.locator("article.home-issue-card", { hasText: FIXTURE.photoIssue.title }).first().locator(".home-issue-open").click();
    try {
      await expect(page.getByText("브리핑을 불러오는 중이에요.")).toBeVisible();
      await expect(page.locator(".briefing-cta-bar")).toHaveCount(0);
    } finally { release(); }
    await expect(page.locator(".briefing-question")).toBeVisible();
  });

  test("C-08 대표 사진은 브리핑에서 뺀다: 사진 요청이 실패해도 사진 자리·오류 문구 없음", async ({ page }) => {
    // Adjusted per DEC-261124-briefing-redesign-4a1c: the representative photo is removed from the briefing screen
    // (mockup 시안 그대로). Original TC expected a photo error with a retry; no photo area is rendered now.
    await signUp(page);
    await page.route("https://img1.daumcdn.net/**", async (route: Route) => route.abort("failed"));
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.getByText("30초 상황 정리")).toBeVisible();
    await expect(page.getByText("대표 사진을 불러오지 못했어요")).toHaveCount(0);
    await expect(page.locator(".briefing-hero, img[src*='img1.daumcdn.net']")).toHaveCount(0);
  });

  test("C-09 삭제·비공개된 이슈 링크 → '이 이슈를 볼 수 없어요' → 목록으로 돌아가기 → 홈", async ({ page }) => {
    await signUp(page);
    await page.route("**/v1/issues/*", async (route: Route) => {
      await route.fulfill({ status: 404, json: { error: "not_found" } });
    });
    await page.locator("article.home-issue-card", { hasText: FIXTURE.photoIssue.title }).first().locator(".home-issue-open").click();
    await expect(page.getByText("이 이슈를 볼 수 없어요")).toBeVisible({ timeout: 15_000 });
    await page.getByRole("button", { name: "목록으로 돌아가기" }).click();
    await expect(page.getByRole("heading", { name: /반가워요/ })).toBeVisible();
    void API;
  });
  test("브리핑 미생성은 안내하고 CTA는 숨기되 댓글 탭은 유지", async ({ page }) => {
    await signUp(page);
    await page.route("**/v1/issues/*", async (route: Route) => {
      const response = await route.fetch();
      const issue = await response.json();
      issue.briefing = null;
      await route.fulfill({ response, json: issue });
    });
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.getByText("아직 브리핑을 준비하고 있어요")).toBeVisible();
    await expect(page.getByRole("button", { name: "내 생각 정리하기" })).toHaveCount(0);
    await tabs(page).getByRole("button", { name: "댓글" }).click();
    await expect(page.locator("#composer-textarea")).toBeVisible();
  });
  test("이슈 브리핑 통신 실패는 결과 없음과 구분하고 재시도", async ({ page }) => {
    await signUp(page);
    let attempts = 0;
    await page.route("**/v1/issues/*", async (route: Route) => {
      attempts += 1;
      if (attempts === 1) {
        await route.fulfill({ status: 503, json: { error: "server_error" } });
      } else {
        await route.continue();
      }
    });
    await page.locator("article.home-issue-card", { hasText: FIXTURE.photoIssue.title }).first().locator(".home-issue-open").click();
    await expect(page.getByText("브리핑을 불러오지 못했어요")).toBeVisible();
    await page.getByRole("button", { name: "다시 시도" }).click();
    await expect(page.locator(".briefing-question")).toBeVisible();
  });
  test("C-10 (DEC-261124-briefing-redesign-4a1c) 오늘의 질문 카드: 라벨 + 질문 문장", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.getByText("오늘의 질문", { exact: true })).toBeVisible();
    await expect(page.locator(".briefing-question-text")).toHaveText("이 이슈에서 무엇을 먼저 살펴볼까요?");
  });

  test("C-11 (DEC-261124-briefing-redesign-4a1c) 30초 상황 정리: 두 문단(무슨 일이 있었고 어디까지 번졌나 → 지금 어떤 대응 중인가)", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    const section = page.locator(".briefing-situation");
    await expect(section.getByRole("heading", { name: "30초 상황 정리" })).toBeVisible();
    await expect(section.locator("p")).toHaveText([
      "지자체가 주말 도심 차량 통행 제한을 검토한다고 밝혔고, 인근 지자체로도 논의가 번지고 있어요.",
      "지자체는 적용 구간과 예외 차량을 다시 확인하고, 주민 의견을 받은 뒤 결정하기로 했어요.",
    ]);
  });

  test("C-12 #8187 편집 검토 자료와 이해관계자 네 명의 세 가지 메모", async ({ page }) => {
    // Public #8187 snapshot and 2026-11-26 manifest. These IDs belong to the
    // review set, not to individual notes or a reader profile.
    const reviewed = [
      ["수험생", "부정행위가 드러나면서 수험생들은 허탈감과 공정성 의문을 드러냈어요.", "감독이 강화되면 전자기기 제출과 검사 절차가 늘어날 수 있어요.", "적발되지 않은 부정행위가 더 있는지는 확인되지 않았어요."],
      ["대학생", "7월 리트에서 시험 중 AI 스마트 안경으로 바꿔 쓴 사례가 적발됐어요.", "안경 검사가 강화되면 시험 당일 준비가 더 까다로워질 수 있어요.", "리트 감독 방식이 어떻게 바뀔지는 확인되지 않았어요."],
      ["이미 합격한 사람", "최근 3~5년간 세무사 시험 최종합격자 성적이 재점검 대상에 올랐어요.", "재점검에서 부정행위가 확인되면 합격 효력이 문제 될 수 있어요.", "재점검 결과와 처분 기준은 확인되지 않았어요."],
      ["시험을 앞둔 학생", "재발 방지책으로 신종 기기 확인, 감독 교육, CCTV 확대와 전파탐지기 도입이 제시됐어요.", "새 절차가 도입되면 시험장 입장과 기기 보관이 더 번거로워질 수 있어요.", "제시된 대책의 시행 여부와 일정은 확정되지 않았어요."],
    ];
    const refs = [8219, 8220, 8221, 8222, 8223, 8224, 8225, 8226];
    const providers = ["연합뉴스", "YTN", "YTN", "비즈워치", "머니투데이방송(MTN)", "더팩트", "YTN", "뉴스1(파이낸셜뉴스 게재)"];
    const titles = [
      '금융당국 주관 공인회계사 시험에도 AI 부정행위…"대응책 마련"',
      '시험 부정행위에 분노..."허탈함 커...대책도 필요"',
      '"믿을 시험이 없다"...\'AI 부정\'에 공정성 의심 확산',
      "AI에 뚫린 시험…규모 최대 공인중개사 때도 '눈 가리고 아웅'",
      '정부 "3~5년치 세무사 시험 재점검"…AI 부정행위 부랴부랴 뒷수습(종합)',
      "AI 부정행위 대책 내놨지만···시험장 보안 여전히 '제자리'",
      "리트(LEET) 도중 'AI 안경 바꿔치기'...'정부 대책' 우회로?",
      "[AI 커닝쇼크]② AI가 정답 찾는 시대…서·논술형 평가 전환론 부상",
    ];
    await signUp(page);
    await page.route("**/v1/issues/8187", async route => {
      const response = await route.fetch({url:`${API}/v1/issues/${FIXTURE.photoIssue.id}`});
      const issue = await response.json();
      issue.id = 8187;
      issue.title = "세무사 시험부터 리트까지…AI 부정행위에 흔들리는 시험의 신뢰";
      issue.articles = refs.map((id, i) => ({...issue.articles[0], id, provider:providers[i],title:titles[i]}));
      issue.briefing.impacts = reviewed.map(([situation,change,worry,unknown]) => ({situation,change,worry,unknown}));
      issue.briefing.impact_evidence = reviewed.map(([situation]) => ({
        situation,kind:"editorial",source_refs:refs,change_refs:[],worry_refs:[],unknown_refs:[],
      }));
      await route.fulfill({response,json:issue});
    });
    await page.goto("/?issue=8187");
    await expect(page.getByRole("heading", { name: "누구에게 어떤 영향이 있을까요?" })).toBeVisible();
    await expect(page.locator(".briefing-impact-sub")).toHaveText("궁금한 사람을 골라 보세요.");
    await expect(page.getByText("내 정보를 선택하는 것은 아니에요.")).toBeVisible();
    await expect(page.getByRole("group", { name: "궁금한 사람" })).toBeVisible();
    const chips = page.getByRole("group", { name: "궁금한 사람" }).getByRole("button");
    await expect(chips).toHaveText(reviewed.map(([person]) => person));
    await expect(chips.first()).toHaveAttribute("aria-pressed", "true");
    for (const [i, [, ...notes]] of reviewed.entries()) {
      await chips.nth(i).click();
      await expect(chips.nth(i)).toHaveAttribute("aria-pressed", "true");
      await expect(page.locator(".impact-chip[aria-pressed=true]")).toHaveCount(1);
      await expect(page.locator(".impact-box h3")).toHaveText(["달라질 수 있는 점","걱정될 수 있는 점","아직 모르는 점"]);
      await expect(page.locator(".impact-box p")).toHaveText(notes);
    }
    await expect(page.locator(".impact-attribution")).toContainText("편집 검토에 사용한 자료: 연합뉴스 #8219");
    await expect(page.locator(".impact-box small")).toHaveCount(0);
    await expect(page.locator(".impact-applies")).toContainText("아직 확인되지 않았어요");
  });

  test("C-13 개인 정보가 없는 독자에게 특정 나이·거주지를 가정하지 않음", async ({ page }) => {
    await signUp(page);
    await page.route(`**/v1/issues/${FIXTURE.photoIssue.id}`, async route => {
      const response = await route.fetch(), issue = await response.json();
      delete issue.briefing.impact_evidence;
      Object.assign(issue.briefing,{applies_to_source_ref:null,applies_to:"한국 20대인 당신은 대상이에요.",
        impacts:[{situation:"제안 관세율",change:"25% 인상 가능성",worry:"우려",unknown:"미정"}]});
      await route.fulfill({response,json:issue});
    });
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.getByRole("heading", { name: "나도 해당될까?" })).toBeVisible();
    await expect(page.locator(".impact-applies p")).toHaveText("개인에게 미칠 구체적인 영향은 아직 확인되지 않았어요.");
    await expect(page.getByText(/한국 20대인 당신|제안 관세율|25% 인상 가능성/)).toHaveCount(0);
    await expect(page.locator(".briefing-impact")).toHaveCount(0);
    await expect(page.locator(".briefing-situation")).toBeVisible();
  });

  test("C-13b 잘못된 근거 유형·출처·불완전한 응답은 본문을 가리지 않음", async ({page}) => {
    await signUp(page);
    let malformed = false;
    await page.route(`**/v1/issues/${FIXTURE.photoIssue.id}`, async route => {
      const response = await route.fetch(), issue = await response.json();
      const good = issue.articles[0].id;
      const bad = -1;
      const markers = [
        {kind:"editorial",source_refs:[bad],change_refs:[]},
        {kind:"future_kind",source_refs:[good],change_refs:[]},
        {kind:"source_attributed",source_refs:[good],change_refs:[bad]},
      ].map((m,i) => ({...m,situation:`확인되지 않은 대상 ${i}`,worry_refs:[],unknown_refs:[]}));
      issue.briefing.impact_evidence = malformed ? [{situation:"확인되지 않은 대상 0",kind:"editorial"}] : markers;
      issue.briefing.impacts = markers.map(({situation}) => ({situation,change:"c",worry:"w",unknown:"u"}));
      await route.fulfill({response,json:issue});
    });
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.locator(".briefing-situation")).toBeVisible();
    await expect(page.locator(".briefing-impact")).toHaveCount(0);
    malformed = true;
    await page.reload();
    await expect(page.locator(".briefing-situation")).toBeVisible();
    await expect(page.locator(".briefing-impact")).toHaveCount(0);
  });

  test("C-14 (DEC-261124-briefing-redesign-4a1c) 예전 캐시 브리핑: 새 필드 null → 질문·영향·나도 해당될까 숨김, 30초는 본문 앞 두 문단, 관련 기사 유지", async ({ page }) => {
    await signUp(page);
    await page.route("**/v1/issues/91201", async (route: Route) => {
      const response = await route.fetch();
      const body = await response.json();
      if (body.briefing) {
        for (const key of ["question", "facts", "impacts", "applies_to"]) body.briefing[key] = null;
        body.briefing.related = [{
          id: 77001, url: "https://news.example.com/related-sample", title: "관련 기사 샘플", provider: "샘플 매체",
          category: "사회", published_at: "2026-11-20T00:00:00Z", summary: null, ai_generated: false, summary_model: null,
        }];
      }
      await route.fulfill({ response, json: body });
    });
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.getByText("오늘의 질문", { exact: true })).toHaveCount(0);
    await expect(page.getByRole("heading", { name: "누구에게 어떤 영향이 있을까요?" })).toHaveCount(0);
    await expect(page.getByRole("heading", { name: "나도 해당될까?" })).toHaveCount(0);
    await expect(page.locator(".briefing-situation p")).toHaveText(["확인된 자료를 바탕으로 이슈를 정리했어요."]);
    await expect(page.getByText("관련 기사 샘플")).toBeVisible();
  });

  test("C-15 출처 N 버튼: 출처·업데이트 시트 열림", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await page.locator(".briefing-sources-link").click();
    await expect(page.locator(".briefing-sheet")).toBeVisible();
    await expect(page.locator(".briefing-sheet").getByText("이슈 목록 갱신", { exact: false })).toBeVisible();
  });
  test("C-16 (DEC-261124-briefing-redesign-4a1c) 상단 '이슈 브리핑' 가운데 정렬, 헤더는 한 줄(분야·제목·출처)이고 본문과 같은 왼쪽 선", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    const back = await page.getByRole("button", { name: "목록으로" }).boundingBox();
    const bar = await page.locator(".briefing-bar-title").boundingBox();
    const viewport = page.viewportSize();
    expect(back && bar && viewport).toBeTruthy();
    const center = bar!.x + bar!.width / 2;
    const expected = (back!.x + back!.width + viewport!.width) / 2;
    expect(Math.abs(center - expected)).toBeLessThanOrEqual(6);
    const category = await page.locator(".briefing-category").boundingBox();
    const title = await page.locator(".briefing-title").boundingBox();
    const sources = await page.locator(".briefing-sources-link").boundingBox();
    const question = await page.locator(".briefing-question").boundingBox();
    const midY = (box: { y: number; height: number }) => box.y + box.height / 2;
    expect(category && title && sources && question).toBeTruthy();
    expect(Math.abs(midY(category!) - midY(title!))).toBeLessThanOrEqual(4);
    expect(Math.abs(midY(title!) - midY(sources!))).toBeLessThanOrEqual(4);
    expect(Math.abs(category!.x - question!.x)).toBeLessThanOrEqual(1);
    expect(Math.abs(sources!.x + sources!.width - (question!.x + question!.width))).toBeLessThanOrEqual(1);
  });

  test("C-17 (DEC-261124-briefing-redesign-4a1c) 탭의 댓글 칸에 이슈 댓글 수 표시", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(tabs(page).getByRole("button", { name: /^댓글 \d+$/ })).toBeVisible();
  });

  test("C-18 (DEC-261124-briefing-redesign-4a1c) 로딩 중에도 탭이 보이고 스켈레톤이 뜬다", async ({ page }) => {
    await signUp(page);
    await page.route("**/v1/issues/91201", async (route: Route) => {
      await new Promise(resolve => setTimeout(resolve, 2500));
      await route.continue();
    });
    await page.locator("article.home-issue-card", { hasText: FIXTURE.photoIssue.title }).first().locator(".home-issue-open").click();
    await expect(page.locator(".briefing-skeleton")).toBeVisible({ timeout: 5_000 });
    await expect(tabs(page).getByRole("button", { name: "브리핑" })).toBeVisible();
    await expect(page.locator(".briefing-question")).toBeVisible({ timeout: 20_000 });
  });
});

test("미생성 브리핑의 추천 요청 실패 → 재시도 → 명시적인 빈 결과", async ({page}) => {
  await signUp(page);
  await page.route(`**/v1/issues/${FIXTURE.photoIssue.id}`, async route => {
    const response = await route.fetch();
    await route.fulfill({response, json:{...(await response.json()), briefing:null}});
  });
  let attempts = 0;
  await page.route("**/perspectives", route => ++attempts === 1 ? route.abort("failed") : route.fulfill({json:{items:[]}}));
  await page.locator("article.home-issue-card", {hasText:FIXTURE.photoIssue.title}).first().locator(".home-issue-open").click();
  await expect(page.locator(".related").getByRole("button", {name:"다시 시도"})).toBeVisible();
  await page.locator(".related").getByRole("button", {name:"다시 시도"}).click();
  await expect(page.getByText("현재 보여드릴 관련 콘텐츠가 없어요.")).toBeVisible();
  await expect(page.locator(".briefing-cta-bar")).toHaveCount(0);
});

test("8314 이슈 용어와 요약 출처는 실제 입력 표시와 함께 열고 닫힌다", async ({page}) => {
  await page.setViewportSize({width:320,height:640});
  await signUp(page);
  await page.route("**/v1/issues/8314", async route => {
    const response = await route.fetch({url:`${API}/v1/issues/${FIXTURE.photoIssue.id}`});
    const issue = await response.json();
    issue.id = 8314;
    issue.briefing.input_source_ids = [issue.articles[0].id];
    const situation = "아침 첫차와 환승 버스를 이용해 도심으로 장거리 통근하는 직장인";
    issue.articles[0].title = "첫차와 환승 버스 시간 변경 예고…장거리 통근자에게 새 시간표 배포";
    const refs = [issue.articles[0].id];
    issue.briefing.impacts = [{situation,change:"첫차와 환승 버스의 새 시간표를 확인해야 해요.",worry:"당신의 월급이 줄어요.",unknown:"당신의 거주지를 확인했어요."}];
    issue.briefing.impact_evidence = [{situation,kind:"source_attributed",source_refs:refs,change_refs:refs,worry_refs:[-1],unknown_refs:[]},
      {situation:"불완전한 별도 항목",kind:"source_attributed"}];
    issue.articles[0].published_at = "";
    await route.fulfill({response, json:issue});
  });
  await page.goto("/?issue=8314");
  const longChip = page.getByRole("button", {name:"아침 첫차와 환승 버스를 이용해 도심으로 장거리 통근하는 직장인"});
  await expect(longChip).toBeVisible();
  expect(await longChip.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true);
  expect(await longChip.evaluate(el => {
    const range = document.createRange();
    range.selectNodeContents(el);
    return range.getClientRects().length > 1 && el.getBoundingClientRect().right <= window.innerWidth;
  })).toBe(true);
  await expect(page.locator(".impact-attribution")).toContainText("공개 기사 자료를 바탕으로 정리한 설명이에요.");
  await expect(page.locator(".impact-change p")).toHaveText("첫차와 환승 버스의 새 시간표를 확인해야 해요.");
  await expect(page.locator(".impact-change small")).toContainText("참고 기사:");
  await expect(page.locator(".impact-worry p")).toHaveText("구체적으로 어떤 걱정이 있는지는 아직 확인되지 않았어요.");
  await expect(page.locator(".impact-unknown p")).toHaveText("기사만으로는 더 자세한 내용을 알 수 없어요.");
  await expect(page.getByText(/당신의 월급|당신의 거주지/)).toHaveCount(0);
  const toggle = page.locator("summary").filter({hasText:"예산 용어"});
  await toggle.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByText("초과세수", {exact:true})).toBeVisible();
  await expect(page.getByText("재정건전성", {exact:true})).toBeVisible();
  await page.keyboard.press("Enter");
  await expect(page.getByText("재정건전성", {exact:true})).not.toBeVisible();
  await page.locator(".briefing-sources-link").click();
  await expect(page.getByText("요약 출처", {exact:true})).toBeVisible();
  await expect(page.getByText("발행 시각 정보 없음")).toBeVisible();
  await page.locator(".briefing-sheet").getByRole("button", {name:/닫기/}).first().click();
  await page.getByRole("button", {name:"내 생각 정리하기"}).click();
  await page.getByRole("dialog").locator("summary").tap();
  await expect(page.getByRole("dialog").getByText("일반회계", {exact:true})).toBeVisible();
});
