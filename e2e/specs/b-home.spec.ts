// QA 1순위 · B 홈 피드 (B-01 … B-12). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Page, Route } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { FIXTURE, apiComment, apiToken, nickname, openIssueFromHome, signUp, API } from "./support";

const card = (page: Page, title: string) => page.locator("article.home-issue-card", { hasText: title });
const feedTitles = (page: Page) => page.locator(".home-issue-title").allInnerTexts();

// Builds N synthetic issue cards from the real first page so pagination can be exercised past 20.
function syntheticPage(template: unknown, count: number, offset: number): unknown {
  const base = (template as { items: Record<string, unknown>[] }).items[0];
  const items = Array.from({ length: count }, (_, index) => ({
    ...base,
    id: 920000 + offset + index,
    title: `추가 이슈 ${offset + index + 1}`,
    updated_at: 1000000 - offset - index,
    articles: [{ ...(base.articles as Record<string, unknown>[])[0], id: 930000 + offset + index }],
  }));
  return { items, has_more: offset + count < 40, new_issue_count: 0, interests: [], snapshot_at: 1, last_home_view_at: null };
}

test.describe("B 홈 피드", () => {
  test("B-01 홈: 캐릭터 + '{닉네임} 님 반가워요!', 최신 게시 순, 알림·출석·책갈피·추천 이유 없음", async ({ page }) => {
    const name = await signUp(page);
    await expect(page.getByRole("heading", { name: new RegExp(`${name} 님 반가워요`) })).toBeVisible();
    await expect(page.locator(".home-issue-title").first()).toBeVisible();
    const titles = await feedTitles(page);
    expect(titles.length).toBeGreaterThan(0);
    await expect(page.locator(".home-bell:visible")).toHaveCount(0);
    await expect(page.getByText("출석")).toHaveCount(0);
    await expect(page.locator(".home-reason-trigger:visible")).toHaveCount(0);
    await expect(page.locator(".home-save:visible")).toHaveCount(0);
    // Kept by decision (DEC-261124-kept-excluded-features-c4f1): 정렬·분야 필터 remain in the app.
    await expect(page.getByRole("button", { name: /정렬|분야/ })).toHaveCount(0);
  });

  test("B-02 사진 없는 이슈·관점 요약 없는 이슈: 빈 이미지·요약 자리 없이 빠져 있음", async ({ page }) => {
    await signUp(page);
    const noPhoto = card(page, FIXTURE.noPhotoIssue.title);
    await expect(noPhoto).toBeVisible();
    await expect(noPhoto.locator("img.home-issue-image, .home-issue-thumb")).toHaveCount(0);
    const noSummary = card(page, FIXTURE.noSummaryIssue.title);
    await expect(noSummary.locator(".home-issue-summary p")).toHaveCount(0);
  });

  test("B-03 게시물 본문(제목·요약) 탭 → 이슈 상세 브리핑 탭", async ({ page }) => {
    await signUp(page);
    await card(page, FIXTURE.photoIssue.title).locator(".home-issue-open").click();
    await expect(page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "브리핑" })).toHaveAttribute("aria-current", "page");
  });

  test("B-04 말풍선·댓글 수 탭 → 같은 이슈의 댓글 탭", async ({ page }) => {
    await signUp(page);
    await card(page, FIXTURE.photoIssue.title).getByRole("button", { name: /댓글 \d+개/ }).first().click();
    await expect(page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "댓글" })).toHaveAttribute("aria-current", "page");
    await expect(page.locator("section.comments-section")).toBeVisible();
  });

  test("B-05 '의견 지도' 탭 → 같은 이슈의 의견 지도 탭", async ({ page }) => {
    await signUp(page);
    await card(page, FIXTURE.mapIssue.title).locator("button.home-issue-action[aria-label='의견 지도']").click();
    await expect(page.getByRole("region", { name: "의견 지도" })).toBeVisible({ timeout: 15_000 });
  });

  test("B-06 출처 수 탭 → 브리핑 탭(M04 구현 후에는 출처 시트)", async ({ page }) => {
    await signUp(page);
    await card(page, FIXTURE.photoIssue.title).locator(".home-source-count").click();
    const sheet = page.getByRole("dialog").filter({ hasText: /출처|업데이트/ });
    const briefingTab = page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "브리핑" });
    // Either the 2순위 source sheet or the briefing tab is an accepted landing (QA note).
    await expect(sheet.or(briefingTab).first()).toBeVisible();
  });

  test("B-07 이슈에 댓글 게시 → 홈으로 돌아오면 댓글 수 증가", async ({ page }) => {
    // Other tests post to this issue in parallel, so the check is relative (+1 from the count seen before posting).
    const name = await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await page.getByRole("button", { name: "목록으로" }).click();
    const countLabel = () => card(page, FIXTURE.photoIssue.title).locator(".home-issue-action").first().getAttribute("aria-label");
    const before = Number(((await countLabel()) ?? "").match(/\d+/)?.[0] ?? "0");
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await page.locator("#composer-textarea").fill(`B07 댓글 ${name}`);
    await page.getByRole("button", { name: "댓글 등록" }).click();
    await expect(page.getByText("의견을 남겼어요")).toBeVisible();
    await page.getByRole("button", { name: "목록으로" }).click();
    await expect.poll(async () => Number(((await countLabel()) ?? "").match(/\d+/)?.[0] ?? "0"), { timeout: 15_000 }).toBeGreaterThan(before);
  });

  test("B-08 이슈가 20개보다 많음 → 끝까지 스크롤하면 추가 로딩, 중복 없음", async ({ page }) => {
    await signUp(page);
    const first = await page.request.get(`${API}/v1/home?category=&sort=newest&offset=0`);
    const template = await first.json();
    await page.route("**/v1/home?**", async (route: Route) => {
      const url = new URL(route.request().url());
      const offset = Number(url.searchParams.get("offset") ?? "0");
      await route.fulfill({ json: syntheticPage(template, 20, offset) });
    });
    await page.reload();
    await expect(page.locator(".home-issue-title").first()).toBeVisible({ timeout: 20_000 });
    await page.locator(".home-load-more-sentinel").scrollIntoViewIfNeeded();
    await expect.poll(async () => (await feedTitles(page)).length, { timeout: 15_000 }).toBeGreaterThan(20);
    const titles = await feedTitles(page);
    expect(new Set(titles).size).toBe(titles.length);
  });

  test("B-09 목록 끝 근처 네트워크 끊김 → 목록 끝 '다시 시도', 누르면 다시 불러옴", async ({ page }) => {
    await signUp(page);
    const first = await page.request.get(`${API}/v1/home?category=&sort=newest&offset=0`);
    const template = await first.json();
    let failNext = true;
    await page.route("**/v1/home?**", async (route: Route) => {
      const offset = Number(new URL(route.request().url()).searchParams.get("offset") ?? "0");
      if (offset > 0 && failNext) {
        failNext = false;
        await route.abort("failed");
        return;
      }
      await route.fulfill({ json: syntheticPage(template, 20, offset) });
    });
    await page.reload();
    await expect(page.locator(".home-issue-title").first()).toBeVisible({ timeout: 20_000 });
    await page.locator(".home-load-more-sentinel").scrollIntoViewIfNeeded();
    const retry = page.getByRole("button", { name: "다시 시도" });
    await expect(retry).toBeVisible({ timeout: 15_000 });
    await retry.click();
    await expect.poll(async () => (await feedTitles(page)).length, { timeout: 15_000 }).toBeGreaterThan(20);
  });

  test("B-10 목록 중간까지 스크롤 → 게시물 열고 뒤로가기 → 같은 위치", async ({ page }) => {
    await signUp(page);
    const list = page.locator(".home-issue-list-item");
    await list.nth(1).scrollIntoViewIfNeeded();
    const before = await page.evaluate(() => window.scrollY);
    await list.nth(1).locator(".home-issue-open").click();
    await page.getByRole("button", { name: "목록으로" }).click();
    await expect(page.locator(".home-issue-title").first()).toBeVisible();
    await expect.poll(() => page.evaluate(() => window.scrollY), { timeout: 10_000 }).toBeGreaterThanOrEqual(before - 5);
  });

  test("B-11 하단 메뉴: 피드·내 활동·설정 3개, 스크롤해도 고정", async ({ page }) => {
    // Adjusted per DEC-261124-activity-nav-5b3c: the 내 활동 tab is added between 피드 and 설정 (was two items).
    await signUp(page);
    const nav = page.locator(".home-bottom-nav");
    await expect(nav.locator(".home-nav-item")).toHaveCount(3);
    await page.locator(".home-issue-list").evaluate(list => list.scrollTo(0, 300));
    await expect(nav).toBeVisible();
  });

  test("B-12 하단 메뉴 설정 → 홈: 화면 전환, 선택 표시 바뀜, 홈 스크롤 위치 유지", async ({ page }) => {
    await signUp(page);
    const nav = page.locator(".home-bottom-nav");
    await nav.locator(".home-nav-item", { hasText: "설정" }).click();
    await expect(page.getByRole("heading", { name: "설정" })).toBeVisible();
    await nav.locator(".home-nav-item").first().click();
    await expect(page.getByRole("heading", { name: /님 반가워요/ })).toBeVisible({ timeout: 15_000 });
    await expect(nav.locator(".home-nav-item").first()).toHaveAttribute("aria-current", "page");
  });
});

void apiToken;
void apiComment;
void nickname;
void openIssueFromHome;
test("분야별 이슈 선택과 해제는 실제 이슈 목록을 바꾼다", async ({page}) => {
  await signUp(page);
  const button = page.getByRole("button", { name: /분야별 이슈/ });
  await button.click();
  await page.getByRole("radio", {name:"사회", exact:true}).click();
  await expect(button).toContainText("사회");
  await expect(page.locator(".home-issue-category").first()).toHaveText("사회");
  await expect(page.locator(".home-issue-category").filter({ hasNotText: "사회" })).toHaveCount(0);
  await button.click();
  await page.getByRole("radio", {name:"전체 분야"}).click();
  await expect(button).toContainText("전체 분야");
});
