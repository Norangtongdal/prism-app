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

  test("C-12 출처가 있는 집단만 표시하고 선택한 집단의 보도 제목을 인용", async ({ page }) => {
    await signUp(page);
    await page.route(`**/v1/issues/${FIXTURE.photoIssue.id}`, async route => {
      const response = await route.fetch(), issue = await response.json();
      const source = issue.articles[0];
      const groups = ["출퇴근 직장인", "대중교통 이용자"].map((situation,i) => ({
        situation, explanation:`${situation}${i === 0 ? "은" : "는"} 운행 변경을 안내받았어요.`, source_ref:source.id+i,
      }));
      issue.articles = groups.map(g => ({...source,id:g.source_ref,title:g.explanation}));
      Object.assign(issue.briefing,{sourced_groups:groups,applies_to:groups[1].explanation,applies_to_source_ref:groups[1].source_ref});
      await route.fulfill({response,json:issue});
    });
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.getByRole("heading", { name: "누구에게 어떤 영향이 있을까요?" })).toBeVisible();
    await expect(page.locator(".briefing-impact-sub")).toHaveText("궁금한 사람을 골라 보세요.");
    await expect(page.getByText("내 정보를 선택하는 것은 아니에요.")).toBeVisible();
    await expect(page.getByRole("group", { name: "궁금한 사람" })).toBeVisible();
    const chip = (name: string) => page.getByRole("button", { name, exact: true });
    await expect(chip("출퇴근 직장인")).toHaveAttribute("aria-pressed", "true");
    await expect(chip("대중교통 이용자")).toHaveAttribute("aria-pressed", "false");
    await expect(page.locator(".impact-change")).toContainText("출퇴근 직장인은 운행 변경을 안내받았어요.");
    await chip("대중교통 이용자").click();
    await expect(chip("대중교통 이용자")).toHaveAttribute("aria-pressed", "true");
    await expect(chip("출퇴근 직장인")).toHaveAttribute("aria-pressed", "false");
    await expect(page.locator(".impact-change")).toContainText("대중교통 이용자는 운행 변경을 안내받았어요.");
    await expect(page.locator(".attributed-impact")).toContainText("보도 제목: 대중교통 이용자는");
    await expect(page.locator(".impact-applies")).toContainText("아직 확인되지 않았어요");
  });

  test("C-13 개인 정보가 없는 독자에게 특정 나이·거주지를 가정하지 않음", async ({ page }) => {
    await signUp(page);
    await page.route(`**/v1/issues/${FIXTURE.photoIssue.id}`, async route => {
      const response = await route.fetch(), issue = await response.json();
      Object.assign(issue.briefing,{sourced_groups:[],applies_to_source_ref:null,applies_to:"한국 20대인 당신은 대상이에요.",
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
    const situation = "도심 대중교통으로 장거리 통근하는 직장인";
    issue.articles[0].title = `${situation}, 출근 노선 변경 예고`;
    issue.briefing.sourced_groups = [{situation, explanation:issue.articles[0].title, source_ref:issue.articles[0].id}];
    issue.articles[0].published_at = "";
    await route.fulfill({response, json:issue});
  });
  await page.goto("/?issue=8314");
  const longChip = page.getByRole("button", {name:"도심 대중교통으로 장거리 통근하는 직장인"});
  await expect(longChip).toBeVisible();
  expect(await longChip.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true);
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
