import { expect, test } from "./fixtures";
import { FIXTURE, openIssueFromHome, signUp } from "./support";

test("visual asset spot check", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByLabel("온보딩 1/3")).toBeVisible({ timeout: 20_000 });
  await page.screenshot({ path: "test-results/assets-onboarding.png", fullPage: false });
  await page.getByRole("button", { name: "다음" }).click();
  await page.waitForTimeout(700);
  await page.screenshot({ path: "test-results/assets-onboarding-2.png", fullPage: false });
  await page.getByRole("button", { name: "다음" }).click();
  await page.waitForTimeout(700);
  await page.screenshot({ path: "test-results/assets-onboarding-3.png", fullPage: false });
  await signUp(page);
  await expect(page.locator('img[src="public/brand/demo/logo-symbol.png"]').first()).toBeVisible();
  await expect(page.locator('img[src*="nav/home-on.svg"]').first()).toBeVisible();
  await page.screenshot({ path: "test-results/assets-home.png", fullPage: false });
  await page.getByRole("navigation", { name: "주요 메뉴" }).getByRole("button", { name: "설정", exact: true }).click();
  await expect(page.getByRole("heading", { name: "설정" })).toBeVisible();
  await page.screenshot({ path: "test-results/assets-settings.png", fullPage: false });
  await page.getByRole("navigation", { name: "주요 메뉴" }).getByRole("button", { name: "홈", exact: true }).click();
  await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
  await expect(page.getByText("오늘의 질문")).toBeVisible({ timeout: 20_000 });
  await page.screenshot({ path: "test-results/assets-briefing.png", fullPage: false });
});
