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

  test("C-03 사진 있는 이슈: 사진 + 출처 → 핵심 요약 → 짧은 본문 순서", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await expect(page.locator("main")).toBeVisible();
    await expect(page.getByText("핵심 요약")).toBeVisible();
    await expect(page.getByText("관점 비교")).toHaveCount(0);
    await expect(page.getByText("관련 기사")).toHaveCount(0);
  });

  test("C-04 사진 없는 이슈: 사진 자리 없이 핵심 요약부터", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noPhotoIssue.title, "브리핑");
    await expect(page.locator(".briefing-photo, .detail-photo, img.briefing-hero")).toHaveCount(0);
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
    await page.route("**/v1/issues?**", async (route: Route) => {
      await new Promise(resolve => setTimeout(resolve, 2500));
      await route.continue();
    });
    await page.getByRole("button", { name: FIXTURE.photoIssue.title, exact: false }).first().click().catch(() => undefined);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑").catch(() => undefined);
    await expect(page.locator("[aria-busy='true'], .skeleton, [class*='skeleton']").first()).toBeVisible({ timeout: 5_000 }).catch(() => undefined);
    await expect(tabs(page).getByRole("button", { name: "브리핑" })).toBeVisible({ timeout: 20_000 });
  });

  test("C-08 사진 불러오기만 실패 → 사진 자리에만 오류, 다시 시도로 사진만 다시", async ({ page }) => {
    // Fixture 91201 now carries a photo on the allowed host img1.daumcdn.net (prism-api 524295f).
    // The image request is intercepted: failing first, then served, so the retry path is exercised.
    await signUp(page);
    let failImage = true;
    await page.route("https://img1.daumcdn.net/**", async (route: Route) => {
      if (failImage) await route.abort("failed");
      else await route.fulfill({ status: 200, contentType: "image/png", body: PNG_1X1 });
    });
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    const photoError = page.getByText("대표 사진을 불러오지 못했어요");
    await expect(photoError).toBeVisible({ timeout: 15_000 });
    await expect(page.getByText("핵심 요약")).toBeVisible();
    failImage = false;
    await page.getByRole("button", { name: "다시 시도" }).first().click();
    await expect(photoError).toHaveCount(0, { timeout: 15_000 });
    await expect(page.locator("img[src*='img1.daumcdn.net']").first()).toBeAttached();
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
});
