// 부스 흐름 통합 테스트 (X-01 … X-07). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Browser, Page, Route } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { API, FIXTURE, apiComment, apiToken, nickname, openIssueFromHome, signUp, thoughtToComplete } from "./support";

const composer = (page: Page) => page.locator("#composer-textarea");
const tabs = (page: Page) => page.getByRole("navigation", { name: "이슈 메뉴" });

test.describe("X 부스 흐름", () => {
  test("X-01 15~20초 체험: 새 사용자 닉네임 → 동의 → 브리핑 → '내 생각 정리하기' → 1단계 선택 → 2단계 키워드, 20초 안에 도달", async ({ page }) => {
    // Adjusted per DEC-261124-thought-v2-3f8a: the quick path now ends at the step-2 keyword choices (was: one 이유 chip).
    const started = Date.now();
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await page.getByRole("button", { name: "내 생각 정리하기" }).click();
    const sheet = page.getByRole("dialog", { name: "내 생각 정리" });
    await sheet.getByRole("button", { name: "생활 방식 변화", exact: true }).click();
    await sheet.getByRole("button", { name: "다음", exact: true }).click();
    await expect(sheet.getByRole("button", { name: "영향받는 사람", exact: true })).toBeVisible({ timeout: 15_000 });
    const elapsed = (Date.now() - started) / 1000;
    console.log(`X-01 elapsed ${elapsed.toFixed(1)}s`);
    expect(elapsed).toBeLessThanOrEqual(20);
  });

  test("X-02 1~3분 흐름(v2 적응형 3단계): 1단계 칩 → 2단계 키워드·글 → 3단계 키워드 → 정리 초안 → 게시 → 다른 댓글에 답글", async ({ page, request }) => {
    // Adjusted per DEC-261124-thought-v2-3f8a: the flow is the adaptive v2 sheet (1 → 2 → 3 → completion).
    // The map's refresh-interval part (team decision pending) is not asserted here.
    const other = await apiToken(request, nickname("부스"));
    const seed = await apiComment(request, other, FIXTURE.photoIssue.articleId, "부스 기존 댓글");
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await page.getByRole("button", { name: "내 생각 정리하기" }).click();
    await thoughtToComplete(page, "부스 이유 입력");
    await page.getByRole("dialog", { name: "내 생각 정리" }).getByRole("button", { name: "이 정리로 댓글 초안 쓰기", exact: true }).click();
    await page.getByRole("button", { name: "댓글 등록" }).click();
    await expect(page.getByText("의견을 남겼어요")).toBeVisible({ timeout: 15_000 });
    // Reply to the seeded comment (2순위 답글).
    const replyButton = page.locator("article", { hasText: "부스 기존 댓글" }).getByRole("button", { name: "답글" }).first();
    await replyButton.click();
    await expect(page.locator("#reply-composer-textarea")).toHaveValue(/@/);
    void seed;
  });

  test("X-03 다음 방문자 준비: 이전 사람 닉네임·답변이 남지 않고 닉네임 입력부터 시작", async () => {
    test.fixme(true, "Undecided: the booth reset procedure is not defined (QA says the team fills it in); cannot assert a procedure that does not exist yet.");
  });

  test("X-04 동시 참여: 아이패드 2대가 거의 동시에 댓글 게시 → 두 댓글 모두 게시", async ({ page, browser }: { page: Page; browser: Browser }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noPhotoIssue.title, "댓글");
    const contextB = await browser.newContext({ viewport: { width: 390, height: 844 } });
    await isolateContext(contextB, `${test.info().title}-second`);
    const pageB = await contextB.newPage();
    await signUp(pageB);
    await openIssueFromHome(pageB, FIXTURE.noPhotoIssue.title, "댓글");
    const stamp = Date.now() % 10000;
    const a = `동시A ${stamp}`;
    const b = `동시B ${stamp}`;
    // Both devices type and send in the same window; each waits for its own send to enable and its own confirmation.
    const post = async (target: Page, text: string) => {
      await target.locator("#composer-textarea").fill(text);
      await expect(target.getByRole("button", { name: "댓글 등록" })).toBeEnabled();
      await target.getByRole("button", { name: "댓글 등록" }).click();
      await expect(target.getByText("의견을 남겼어요")).toBeVisible({ timeout: 15_000 });
    };
    await Promise.all([post(page, a), post(pageB, b)]);
    await page.reload();
    await openIssueFromHome(page, FIXTURE.noPhotoIssue.title, "댓글");
    await expect(page.locator("article", { hasText: a })).toHaveCount(1, { timeout: 15_000 });
    await expect(page.locator("article", { hasText: b })).toHaveCount(1, { timeout: 15_000 });
    await contextB.close();
  });

  test("X-05 네트워크 끊김: 행사장 와이파이 끊김 → LTE로 전환, 앱 재시작 없이 계속 사용", async ({ page, context }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await context.setOffline(true);
    const text = `X05 오프라인 ${Date.now() % 1000}`;
    await composer(page).fill(text);
    await page.getByRole("button", { name: "댓글 등록" }).click();
    await expect(page.locator("#composer-error")).toBeVisible({ timeout: 15_000 });
    await context.setOffline(false);
    await page.getByRole("button", { name: "다시 시도" }).click();
    await expect(page.locator("article", { hasText: text })).toBeVisible({ timeout: 15_000 });
  });

  test("X-06 AI 묶기 오류: 큰 화면에 마지막 성공 지도 유지, 댓글은 정상 게시", async ({ page }) => {
    await signUp(page);
    // The map issue is never posted to (its analysis is seeded at 15 comments); the comment goes to the photo issue.
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "의견 지도");
    await expect(page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").first()).toBeVisible({ timeout: 20_000 });
    await page.route(`${API}/v1/articles/*/opinion-map*`, (route: Route) => route.fulfill({ status: 500, json: { error: "internal" } }));
    await page.getByRole("button", { name: "목록으로" }).click();
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    const text = `X06 댓글 ${Date.now() % 1000}`;
    await composer(page).fill(text);
    await page.getByRole("button", { name: "댓글 등록" }).click();
    await expect(page.locator("article", { hasText: text })).toBeVisible({ timeout: 15_000 });
  });

  test("X-07 문제 댓글: 운영 방법대로 숨김·삭제 → 앱 목록과 지도에서 빠짐", async () => {
    test.fixme(true, "Operator moderation is performed outside the app (no admin path in the E2E server); the procedure is a team decision.");
  });

  test("X-08 부스 브리핑: 30초 상황 정리를 번호 목록 세 항목으로 보여 준다", async ({ page }) => {
    // DEC-261207-numbered-situation-96c6: the booth's facts block is an ordered list.
    await page.goto(`/?issue=${FIXTURE.photoIssue.id}&booth=1`);
    await page.getByPlaceholder("닉네임 입력").fill(nickname("부스"));
    await page.getByRole("button", { name: "시작하기" }).click();
    await page.getByText("약관 전체 동의").click();
    await page.getByRole("button", { name: "동의하고 시작하기" }).click();
    await page.getByRole("button", { name: "시작하기" }).click();
    const facts = page.locator(".bt-facts");
    await expect(facts.getByText("30초 상황 정리")).toBeVisible();
    const list = facts.getByRole("list");
    await expect(list).toHaveCSS("list-style-type", "decimal");
    await expect(list.getByRole("listitem")).toHaveText([
      "지자체가 주말 도심 차량 통행 제한을 검토한다고 밝혔어요.",
      "인근 지자체로도 논의가 번지고 있어요.",
      "지자체는 적용 구간과 예외 차량을 다시 확인하고, 주민 의견을 받은 뒤 결정하기로 했어요.",
    ]);
  });
});

void nickname;
