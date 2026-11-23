// QA 1순위 · F 의견 지도 (F-01 … F-10). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Page, Route } from "@playwright/test";
import { expect, test } from "./fixtures";
import { API, FIXTURE, openIssueFromHome, signUp } from "./support";

const mapTab = (page: Page) => page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "의견 지도" });
const bubbles = (page: Page) => page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button");
const sheet = (page: Page) => page.getByRole("dialog", { name: "의견 묶음" });

async function openMap(page: Page) {
  await openIssueFromHome(page, FIXTURE.mapIssue.title, "의견 지도");
  await expect(page.getByRole("region", { name: "의견 지도" })).toBeVisible({ timeout: 20_000 });
  await expect(bubbles(page).first()).toBeVisible({ timeout: 20_000 });
}

test.describe("F 의견 지도", () => {
  test("F-01 15개 이상 이슈: 버블 지도, 'N개 기준 · 전체 여론이 아니에요 · 업데이트 시각', 교차점 토글·ⓘ 없음", async ({ page }) => {
    test.fail(true, "Spec 1순위 hides 교차점 toggle and ⓘ, but both are implemented as 2/3순위 (6-4, 6-5) and kept by the 2/3순위 decision; the 1순위-only expectation no longer applies.");
    await signUp(page);
    await openMap(page);
    await expect(page.getByText("전체 여론이 아니에요")).toBeVisible();
    await expect(page.getByRole("switch")).toHaveCount(0);
    await expect(page.getByRole("button", { name: "지도 읽는 법" })).toHaveCount(0);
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
    test.fail(true, "Spec 6-2 'keep the last successful map' is not implemented: the map is refetched on tab entry and a failed refetch shows the unavailable state (app gap, not a regression).");
    await signUp(page);
    await openMap(page);
    await page.route(`${API}/v1/articles/*/opinion-map*`, (route: Route) => route.fulfill({ status: 500, json: { error: "internal" } }));
    await mapTab(page).click();
    await page.getByRole("button", { name: "댓글" }).first().click().catch(() => undefined);
    await mapTab(page).click();
    await expect(bubbles(page).first()).toBeVisible();
  });

  test("F-07 버블 탭 → 딤 없는 반 높이 시트: 댓글 수·%·핵심 주장·주요 이유·'댓글 N개 보기', 분류 수정 요청 없음", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    await bubbles(page).first().click();
    await expect(sheet(page)).toBeVisible();
    await expect(sheet(page).getByText("핵심 주장")).toBeVisible();
    await expect(sheet(page).getByText("주요 이유")).toBeVisible();
    await expect(sheet(page).getByRole("button", { name: "분류 수정 요청" })).toHaveCount(0);
  });

  test("F-08 다른 버블 탭 → 시트 내용이 그 묶음으로 바뀜, X → 닫힘", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    await bubbles(page).nth(0).click();
    const first = await sheet(page).innerText();
    await bubbles(page).nth(1).click();
    await expect.poll(async () => sheet(page).innerText()).not.toBe(first);
    await sheet(page).getByRole("button", { name: "닫기" }).click();
    await expect(sheet(page)).toHaveCount(0);
  });

  test("F-09 '이 묶음의 댓글 N개 보기' → 댓글 탭, 그 묶음 댓글만 N개", async ({ page }) => {
    await signUp(page);
    await openMap(page);
    await bubbles(page).first().click();
    const label = await sheet(page).getByRole("button", { name: /이 묶음의 댓글 \d+개 보기/ }).innerText();
    const count = Number((label.match(/(\d+)개/) ?? [])[1]);
    await sheet(page).getByRole("button", { name: /이 묶음의 댓글 \d+개 보기/ }).click();
    await expect(page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "댓글" })).toHaveAttribute("aria-current", "page");
    await expect(page.locator("article.comment-card, article:has(.comment-body)")).toHaveCount(count, { timeout: 15_000 });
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
