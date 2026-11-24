// Event entry link (PR #21): `/?issue=<id>` opens that issue's briefing once, after the first-run flow.
import { expect, test } from "./fixtures";
import { FIXTURE, nickname } from "./support";

// First-run flow through the real UI: onboarding (skipped) → nickname → terms → consent.
// Home is not waited on: the entry link moves the visitor from Home straight to the briefing.
async function firstRunFrom(page: import("@playwright/test").Page, path: string) {
  await page.goto(path);
  await expect(page.getByLabel("온보딩 1/3")).toBeVisible({ timeout: 20_000 });
  await page.getByRole("button", { name: "건너뛰기" }).click();
  await page.getByPlaceholder("닉네임 입력").fill(nickname());
  await page.getByRole("button", { name: "시작하기" }).click();
  await page.getByText("약관 전체 동의").click();
  await page.getByRole("button", { name: "동의하고 시작하기" }).click();
}

test.describe("진입 링크 ?issue=", () => {
  test("?issue=<id> → 신규 방문자: 온보딩·닉네임·약관 뒤 해당 이슈의 브리핑이 열림", async ({ page }) => {
    await firstRunFrom(page, `/?issue=${FIXTURE.photoIssue.id}`);
    await expect(page.locator("h1.briefing-title")).toHaveText(FIXTURE.photoIssue.title, { timeout: 15_000 });
    await expect(page.locator(".briefing-question")).toBeVisible();
  });

  test("?issue=<잘못된 값> → 무시되고 홈이 열림", async ({ page }) => {
    await firstRunFrom(page, "/?issue=abc");
    await expect(page.getByRole("heading", { name: /님 반가워요/ })).toBeVisible({ timeout: 20_000 });
    await expect(page.locator("h1.briefing-title")).toHaveCount(0);
  });
});
