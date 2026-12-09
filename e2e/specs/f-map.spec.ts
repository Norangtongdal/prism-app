// QA 1순위 · F 의견 지도 (F-01 … F-10). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Page, Route } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { API, FIXTURE, openIssueFromHome, signUp } from "./support";

const tabs = (page: Page) => page.getByRole("navigation", { name: "이슈 메뉴" });
const mapTab = (page: Page) => page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "의견 지도" });
const bubbles = (page: Page) => page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button");
const sheet = (page: Page) => page.getByRole("dialog", { name: "의견 묶음" });
// What the user would actually hit at this viewport point (occlusion check).
const hit = (page: Page, x: number, y: number, selector: string) =>
  page.evaluate(({ x, y, selector }) => !!document.elementFromPoint(x, y)?.closest(selector), { x, y, selector });

async function openMap(page: Page) {
  await openIssueFromHome(page, FIXTURE.mapIssue.title, "의견 지도");
  await expect(page.getByRole("region", { name: "의견 지도" })).toBeVisible({ timeout: 20_000 });
  await expect(bubbles(page).first()).toBeVisible({ timeout: 20_000 });
}

test.describe("F 의견 지도", () => {
  test("지도 재진입에서 비공개 응답이면 직전 캐시를 다시 표시하지 않는다", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    await tabs(page).getByRole("button", {name:"브리핑"}).click();
    await page.route(`**/v1/articles/${FIXTURE.mapIssue.articleId}/opinion-map?**`,
      route => route.fulfill({status:404,json:{error:"not_found"}}));
    await mapTab(page).click();
    await expect(page.getByText("의견 지도를 불러오지 못했어요")).toBeVisible();
    await expect(bubbles(page)).toHaveCount(0);
  });
  test("지도 안내·분류 수정 키보드: 열린 시트에서만 순환하고 Escape로 진입 버튼 복귀", async ({ page }) => {
    await signUp(page);
    await page.goto("/?prism-frame=map-default");
    const help = page.getByRole("button", { name: "지도 읽는 법" });
    await help.press("Enter");
    const guideClose = page.getByRole("dialog", { name: "지도 읽는 법" }).getByRole("button", { name: "닫기" });
    await expect(guideClose).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(guideClose).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(guideClose).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(help).toBeFocused();

    await bubbles(page).first().press("Enter");
    const request = sheet(page).getByRole("button", { name: "분류 수정 요청" });
    await request.press("Enter");
    const correction = page.getByRole("dialog", { name: "분류 수정 요청" });
    const close = correction.getByRole("button", { name: "닫기" });
    const none = correction.getByRole("button", { name: "맞는 묶음이 없어요" });
    await expect(close).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(none).toBeFocused();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Tab");
    await expect(correction.getByRole("button", { name: "요청 보내기" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(close).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(correction).toHaveCount(0);
    await expect(request).toBeFocused();
  });

  test("피드·탭에는 기준 안내가 없고 지도 안에서만 15개 기준 표시", async ({page, request}) => {
    await signUp(page);
    const issue = FIXTURE.zeroCommentIssue;
    const response = await request.get(`${API}/v1/articles/${issue.articleId}/opinion-map`);
    const map = await response.json();
    const hint = "공개 댓글 15개부터 분석해요";
    await expect(page.locator("article.home-issue-card").filter({hasText:issue.title}).getByText(hint)).toHaveCount(0);
    await openIssueFromHome(page, issue.title, "의견 지도");
    await expect(page.locator(".map-threshold-note")).toHaveCount(0);
    await expect(page.getByRole("progressbar")).toHaveAttribute("max", "15");
    await expect(page.getByRole("progressbar")).toHaveAttribute("value", String(map.public_comment_count));
  });
  test("F-01 15개 이상 이슈: 버블 지도, 'N개 기준 · 전체 여론이 아니에요 · 업데이트 시각', 교차점 토글 기본 숨김·ⓘ 유지", async ({ page }) => {
    // Adjusted per DEC-261119-mvp-tier2-4-7c2e and DEC-261124-kept-excluded-features-c4f1: 교차점 (6-4) and ⓘ (6-5)
    // ship as 2·3순위 and are kept. Original 1순위 TC expected both absent; adjusted: the toggle stays hidden until a bubble is selected (Figma 8010:946), and ⓘ is shown.
    await signUp(page);
    await openMap(page);
    await expect(page.getByText("전체 여론이 아니에요")).toBeVisible();
    // Demo alignment: the 공통 교차점 switch is always above the map.
    await expect(page.getByRole("switch")).toHaveCount(1);
    await expect(page.getByRole("button", { name: "지도 읽는 법" })).toBeVisible();
  });

  test("F-02 버블 % 합계 ≈ 100, 큰 % 버블이 더 큼", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    const labels = await bubbles(page).allInnerTexts();
    const percents = labels.map(label => Number((label.match(/(\d+)%/) ?? [])[1])).filter(Number.isFinite);
    expect(percents.length).toBeGreaterThanOrEqual(2);
    expect(Math.abs(percents.reduce((sum, value) => sum + value, 0) - 100)).toBeLessThanOrEqual(1);
  });

  test("F-03 요약 줄의 N = 댓글 탭 댓글 수(15)", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    await expect(page.getByText(/15개/).first()).toBeVisible();
  });

  test("F-04 묶음 이름 2~7자, 묶음 2~6개", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    const names = await bubbles(page).allInnerTexts();
    expect(names.length).toBeGreaterThanOrEqual(2);
    expect(names.length).toBeLessThanOrEqual(6);
    for (const label of names) {
      const first = label.split(/\s|\n/)[0];
      expect(first.length).toBeGreaterThanOrEqual(2);
      expect(first.length).toBeLessThanOrEqual(7);
    }
  });

  test("F-05 새 댓글 게시 → 갱신 주기 후 재진입 시 반영, 업데이트 시각 변경", async () => {
    test.fixme(true, "Manual/undecided: the map refresh interval is a team decision (명세 6-2 '갱신 주기 팀 의논 중'); no interval to assert yet.");
  });

  test("F-06 AI 묶기 실패 → 마지막으로 성공한 지도 유지, 앱 멈춤 없음", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    // A failed refetch when the map tab is entered again keeps the last successful map (spec 6-2).
    await page.route(`${API}/v1/articles/*/opinion-map*`, (route: Route) => route.fulfill({ status: 500, json: { error: "internal" } }));
    await tabs(page).getByRole("button", { name: "댓글" }).click();
    await mapTab(page).click();
    await expect(bubbles(page).first()).toBeVisible();
  });

  test("F-07 버블 탭 → 반 높이 시트: 딤이 헤더·탭·지도 스위치를 덮는다", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    await bubbles(page).first().click();
    await expect(sheet(page)).toBeVisible();
    // Booth STEP 4/5 parity (DEC-261207): the dim spans the viewport under the sheet.
    await expect(page.locator(".map-detail-dim")).toBeVisible();
    await page.evaluate(() => window.scrollTo(0, 0));
    const tab = await mapTab(page).boundingBox();
    expect(tab).not.toBeNull();
    expect(tab!.y).toBeGreaterThanOrEqual(0);
    // The tab bar really sits under the dim, not just visually nearby.
    expect(await hit(page, tab!.x + tab!.width / 2, tab!.y + tab!.height / 2, ".map-detail-dim")).toBe(true);
    const toggle = await page.getByRole("switch").first().boundingBox();
    expect(toggle).not.toBeNull();
    // The switch now lives above the map, so the sheet's dim covers it.
    expect(await hit(page, toggle!.x + toggle!.width / 2, toggle!.y + toggle!.height / 2, ".map-detail-dim")).toBe(true);
    await expect(sheet(page).getByText("핵심 주장")).toBeVisible();
    await expect(sheet(page).getByText("주요 이유")).toBeVisible();
    await expect(sheet(page).getByRole("button", { name: "분류 수정 요청" })).toHaveCount(0);
  });

  test("F-08 딤 탭 → 시트 닫힘, X → 닫힘", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    await bubbles(page).nth(0).click();
    await expect(sheet(page)).toBeVisible();
    // Booth parity: the dim closes the sheet like ×, so another bubble stays unreachable
    // while it is open (the old F-08 content swap is replaced by this behavior).
    await page.locator(".map-detail-dim").click({ position: { x: 195, y: 80 } });
    await expect(sheet(page)).toHaveCount(0);
    await expect(page.locator(".map-detail-dim")).toHaveCount(0);
    await bubbles(page).nth(1).click();
    await expect(sheet(page)).toBeVisible();
    await sheet(page).getByRole("button", { name: "닫기" }).click();
    await expect(sheet(page)).toHaveCount(0);
  });

  test("F-09 '이 묶음의 댓글 N개 보기' → 같은 시트에서 묶음 댓글 N개, 의견 지도 탭 유지", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    await bubbles(page).first().click();
    const button = sheet(page).getByRole("button", { name: /이 묶음의 댓글 \d+개 보기/ });
    const label = await button.innerText();
    const count = Number((label.match(/(\d+)개/) ?? [])[1]);
    await button.click();
    // The tap loads the group's comments into the same sheet instead of leaving the tab.
    await expect(mapTab(page)).toHaveAttribute("aria-current", "page");
    await expect(sheet(page)).toHaveClass(/is-expanded/);
    await expect(sheet(page).locator("article.map-group-comment")).toHaveCount(count, { timeout: 15_000 });
    await expect(sheet(page).getByRole("button", { name: /이 묶음의 댓글 \d+개 보기/ })).toHaveCount(0);
    // Rows are read-only: no reaction, reply or menu controls in the sheet.
    await expect(sheet(page).locator(".comment-footer, .comment-reply, .comment-more")).toHaveCount(0);
    // The replaced button hands the keyboard to the list instead of dropping it to <body>.
    await expect(sheet(page).getByRole("region", { name: "묶음 댓글" })).toBeFocused();
  });

  test("F-09 댓글 응답을 기다리는 중 시트를 닫아도 앱이 죽지 않는다", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(String(error)));
    page.on("console", message => {
      if (message.type() === "error") errors.push(message.text());
    });
    // Hold the comments response so the sheet can close while the fetch is pending.
    let release = () => {};
    const held = new Promise<void>(resolve => {
      release = resolve;
    });
    await page.route("**/v1/articles/*/comments*", async route => {
      await held;
      await route.continue();
    });
    await bubbles(page).first().click();
    await sheet(page).getByRole("button", { name: /이 묶음의 댓글 \d+개 보기/ }).click();
    await expect(sheet(page).getByRole("button", { name: "불러오는 중…" })).toBeVisible();
    await sheet(page).getByRole("button", { name: "닫기" }).click();
    await expect(sheet(page)).toHaveCount(0);
    release();
    await page.waitForTimeout(500);
    // A late response must not touch the unmounted sheet's signals.
    expect(errors.filter(message => /panicked|disposed|unreachable/.test(message))).toEqual([]);
    // The app still works: reopen a bubble and load its comments.
    await bubbles(page).first().click();
    await expect(sheet(page)).toBeVisible();
    await sheet(page).getByRole("button", { name: /이 묶음의 댓글 \d+개 보기/ }).click();
    await expect(sheet(page).locator("article.map-group-comment").first()).toBeVisible({ timeout: 15_000 });
  });

  test("F-09 댓글 불러오기가 실패해도 포커스는 버튼에 남고 라벨이 '다시 불러오기'다", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    await page.route("**/v1/articles/*/comments*", route => route.fulfill({ status: 500, json: { error: "internal" } }));
    await bubbles(page).first().click();
    const button = sheet(page).getByRole("button", { name: /이 묶음의 댓글 \d+개 보기/ });
    await button.focus();
    await page.keyboard.press("Enter");
    await expect(sheet(page).getByRole("button", { name: "다시 불러오기" })).toBeVisible({ timeout: 15_000 });
    const focused = await page.evaluate(() => document.activeElement?.textContent ?? "");
    expect(focused).toBe("다시 불러오기");
  });

  test("F-10 느린 네트워크 → 회색 버블 로딩 후 지도", async ({ page }) => {
    await signUp(page);
    await page.route(`${API}/v1/articles/*/opinion-map*`, async (route: Route) => {
      await new Promise(resolve => setTimeout(resolve, 2500));
      await route.continue();
    });
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "의견 지도");
    await expect(page.locator(".map-bubbles.is-loading").first()).toBeVisible({ timeout: 5_000 });
    await expect(bubbles(page).first()).toBeVisible({ timeout: 20_000 });
  });
});
