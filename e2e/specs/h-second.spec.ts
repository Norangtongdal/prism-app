// QA 2순위 (H-01 … H-09). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Page, Route } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { API, FIXTURE, apiComment, apiToken, nickname, openIssueFromHome, signUp } from "./support";

const card = (page: Page, title: string) => page.locator("article.home-issue-card", { hasText: title });
const sourceSheet = (page: Page) => page.locator(".briefing-sheet").filter({ hasText: "출처 · 업데이트" });

test.describe("H 2순위", () => {
  test("H-01 출처 시트: 홈 출처 수 탭과 브리핑 출처 줄 탭이 같은 시트(매체·제목·시간, 업데이트 이력)", async ({ page }) => {
    await signUp(page);
    await card(page, FIXTURE.noSummaryIssue.title).locator(".home-source-count").click();
    await expect(sourceSheet(page)).toBeVisible();
    // The home 출처 tap lands on the briefing with the same sheet open; close it, then reopen from the briefing trigger.
    await sourceSheet(page).getByRole("button", { name: /닫기/ }).first().click();
    await expect(sourceSheet(page)).toHaveCount(0);
    // Adjusted per DEC-261124-briefing-redesign-4a1c: the briefing 출처 N trigger is the header link.
    await page.locator(".briefing-sources-link").first().click();
    await expect(sourceSheet(page)).toBeVisible();
  });

  test("H-02 출처 항목 탭 → 원문이 외부 브라우저(새 탭)로 열림", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noSummaryIssue.title, "브리핑");
    // Adjusted per DEC-261124-briefing-redesign-4a1c: the briefing 출처 N trigger is the header link.
    await page.locator(".briefing-sources-link").first().click();
    await expect(sourceSheet(page)).toBeVisible({ timeout: 10_000 });
    const link = sourceSheet(page).locator("a[target='_blank'][rel*='noopener']").first();
    await expect(link).toBeVisible();
    await expect(link).toHaveAttribute("href", /^https?:\/\//);
  });

  test("H-03 답글 1개 / 2개 / 3개 이상 → 오래된 순 2개까지 표시, 3개 이상이면 '답글 N개 더 보기'", async ({ page, request }) => {
    const parents = [1, 2, 3].map(count => ({ count, text: `H03 원댓글 ${count}-${Date.now() % 1000}` }));
    for (const parent of parents) {
      const author = await apiToken(request, nickname("원작"));
      const created = await apiComment(request, author, FIXTURE.noSummaryIssue.articleId, parent.text);
      const replyAuthor = await apiToken(request, nickname("답글"));
      for (let index = 0; index < parent.count; index += 1) {
        await apiComment(request, replyAuthor, FIXTURE.noSummaryIssue.articleId, `H03 답글 ${parent.count}-${index}`, (created as { id: number }).id);
      }
    }
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noSummaryIssue.title, "댓글");
    const three = page.locator("article", { hasText: parents[2].text });
    await expect(three).toBeVisible({ timeout: 15_000 });
    await expect(page.locator(".more-replies", { hasText: "답글 1개 더 보기" }).first()).toBeVisible({ timeout: 15_000 });
    await expect(page.locator("article", { hasText: parents[0].text }).getByText(/더 보기/)).toHaveCount(0);
  });

  test("H-04 '답글 N개 더 보기' → 답글 전체 오래된 순", async ({ page, request }) => {
    const author = await apiToken(request, nickname("원작"));
    const text = `H04 원댓글 ${Date.now() % 1000}`;
    const created = await apiComment(request, author, FIXTURE.noSummaryIssue.articleId, text);
    const replier = await apiToken(request, nickname("답글"));
    for (let index = 1; index <= 3; index += 1) {
      await apiComment(request, replier, FIXTURE.noSummaryIssue.articleId, `H04 답글 ${index}`, (created as { id: number }).id);
    }
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noSummaryIssue.title, "댓글");
    // Scope to this test's own parent: other parents on the same fixture carry the same control.
    await page.locator(".comment-thread", { hasText: text }).locator(".more-replies").first().click();
    // The full thread lists the root and every reply; compare the reply order on the page.
    await expect(page.getByText("H04 답글 3").first()).toBeVisible({ timeout: 15_000 });
    // Reply order on the page: each reply's first position must follow the oldest-first order.
    const pageText = await page.locator("body").innerText();
    const positions = ["H04 답글 1", "H04 답글 2", "H04 답글 3"].map(label => pageText.indexOf(label));
    expect(positions.every(position => position >= 0)).toBe(true);
    expect([...positions].sort((a, b) => a - b)).toEqual(positions);
  });

  test("H-05 원댓글 삭제됨 → '삭제된 댓글이에요' 자리 + 답글 유지 (공유 링크 경로는 앱에 없음)", async ({ page, request }) => {
    const author = await apiToken(request, nickname("원작"));
    const text = `H05 원댓글 ${Date.now() % 1000}`;
    const created = await apiComment(request, author, FIXTURE.noSummaryIssue.articleId, text);
    const replier = await apiToken(request, nickname("답글"));
    // Unique per run: earlier runs on the same API leave replies with the same text (strict-mode ambiguity).
    const reply = `H05 살아있는 답글 ${Date.now() % 1000}`;
    await apiComment(request, replier, FIXTURE.noSummaryIssue.articleId, reply, (created as { id: number }).id);
    await request.delete(`${API}/v1/comments/${(created as { id: number }).id}`, { headers: { Authorization: `Bearer ${author}` } });
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noSummaryIssue.title, "댓글");
    await expect(page.getByText("삭제된 댓글이에요").first()).toBeVisible({ timeout: 15_000 });
    await expect(page.getByText(reply, { exact: true })).toBeVisible();
  });

  test("H-06 '답글' 탭 → 입력 바 답글 모드, @닉네임 자동 입력", async ({ page, request }) => {
    const author = await apiToken(request, nickname("원작"));
    const text = `H06 원댓글 ${Date.now() % 1000}`;
    await apiComment(request, author, FIXTURE.noSummaryIssue.articleId, text);
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noSummaryIssue.title, "댓글");
    await page.locator("article", { hasText: text }).getByRole("button", { name: "답글" }).click();
    await expect(page.locator("#reply-composer-textarea")).toHaveValue(/^@/);
    await expect(page.locator(".composer-reply-target")).toBeVisible();
  });

  test("H-07 답글 게시 → 원댓글 아래 표시, 답글에 다시 답글 → 원댓글 아래(깊이 1단계)", async ({ page, request }) => {
    const author = await apiToken(request, nickname("원작"));
    const text = `H07 원댓글 ${Date.now() % 1000}`;
    await apiComment(request, author, FIXTURE.noSummaryIssue.articleId, text);
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noSummaryIssue.title, "댓글");
    await page.locator("article", { hasText: text }).getByRole("button", { name: "답글" }).click();
    // Append to the prefilled "@nickname " mention: replacing it would leave reply mode.
    const area = page.locator("#reply-composer-textarea");
    await area.click();
    await area.press("End");
    const reply = `H07 답글 ${Date.now() % 1000}`;
    await area.pressSequentially(reply);
    await page.getByRole("button", { name: "답글 등록" }).click();
    await expect(page.locator(".comment-thread", { hasText: text }).getByText(reply)).toBeVisible({ timeout: 15_000 });

    // Replying to that reply resolves to the same root parent; the single reply
    // composer must remain reachable and its submit action must still work.
    const replyCard = page.locator(".comment-thread", { hasText: text }).locator(".reply-card", { hasText: reply });
    await replyCard.getByRole("button", { name: "답글", exact: true }).click();
    const nested = `H07 중첩 답글 ${Date.now() % 1000}`;
    await area.press("End");
    await area.pressSequentially(nested);
    await expect(page.getByRole("button", { name: "답글 등록" })).toBeVisible();
    await page.getByRole("button", { name: "답글 등록" }).click();
    await expect(page.locator(".comment-thread", { hasText: text }).getByText(nested)).toBeVisible({ timeout: 15_000 });

    // Opening the same root target again while reply mode is already active must
    // not create a duplicate or hide the existing composer.
    await page.locator(".comment-thread", { hasText: text }).locator(".comment-reply").first().click();
    await expect(page.locator("#reply-composer-textarea")).toBeVisible();
    await expect(page.getByRole("button", { name: "답글 등록" })).toBeVisible();
  });

  test("H-08 교차점 토글 → 버블 2개 선택 → '함께 중요하게 보는 점' / '의견이 갈리는 지점'", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "의견 지도");
    // The toggle row appears once a bubble is selected (Figma 8010:977), then 6-4 compares two bubbles.
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(0).click();
    await page.getByRole("switch").click();
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(0).click();
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(1).click();
    await expect(page.getByRole("dialog", { name: "공통 교차점" })).toBeVisible({ timeout: 10_000 });
    await expect(page.getByText("함께 중요하게 보는 점")).toBeVisible();
    await expect(page.getByText("의견이 갈리는 지점")).toBeVisible();
    // Turning comparison on closes the group detail sheet, so nothing covers the result sheet:
    // a non-forced click on its ✕ must reach it (toBeVisible alone does not detect occlusion).
    await page.getByRole("dialog", { name: "공통 교차점" }).getByRole("button", { name: "공통 교차점 닫기" }).click({ timeout: 5_000 });
    await expect(page.getByRole("dialog", { name: "공통 교차점" })).toHaveCount(0);
    await expect(page.locator("section.map-detail-sheet")).toHaveCount(0);
  });

  test("H-08 교차점 공통점이 여러 쪽 → '›'로 다음 쪽, 페이지 버튼에 코드 글자 없음", async ({ page }) => {
    await signUp(page);
    // Same mock style as H-09: five common points, two per page, so the pair has three pages.
    const requested: number[] = [];
    await page.route(`${API}/v1/articles/*/opinion-map/intersection**`, (route: Route) => {
      const url = new URL(route.request().url());
      const current = Number(url.searchParams.get("page") ?? "1");
      requested.push(current);
      const points = ["공통 1", "공통 2", "공통 3", "공통 4", "공통 5"];
      return route.fulfill({ json: { group_a: url.searchParams.get("group_a"), group_b: url.searchParams.get("group_b"),
        common_points: points.slice((current - 1) * 2, current * 2), divergence: "갈리는 점", page: current, pages: 3, none: false } });
    });
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "의견 지도");
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(0).click();
    await page.getByRole("switch").click();
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(0).click();
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(1).click();
    const sheet = page.getByRole("dialog", { name: "공통 교차점" });
    const pager = sheet.locator(".map-pager");
    await expect(sheet.getByText("공통 1", { exact: true })).toBeVisible({ timeout: 10_000 });
    await expect(pager.locator("span")).toHaveText("1/3");
    await expect(pager).not.toContainText("click");
    await expect(pager.getByRole("button", { name: "‹" })).toBeDisabled();
    await pager.getByRole("button", { name: "›" }).click({ timeout: 5_000 });
    await expect(pager.locator("span")).toHaveText("2/3");
    await expect(sheet.getByText("공통 3", { exact: true })).toBeVisible();
    await expect(pager.getByRole("button", { name: "‹" })).toBeEnabled();
    expect(requested).toEqual([1, 2]);
  });

  test("H-09 공통점 없는 두 묶음 → '공통점을 아직 찾지 못했어요'", async ({ page }) => {
    await signUp(page);
    // Spec 6-4 empty result: the pair has no common point (intersection endpoint answers none: true).
    await page.route(`${API}/v1/articles/*/opinion-map/intersection**`, (route: Route) =>
      route.fulfill({ json: { group_a: "공공성", group_b: "실행성", common_points: [], divergence: "", page: 1, pages: 1, none: true } }),
    );
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "의견 지도");
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(0).click();
    await page.getByRole("switch").click();
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(0).click();
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(1).click();
    await expect(page.getByText("공통점을 아직 찾지 못했어요")).toBeVisible({ timeout: 10_000 });
  });

  test("H-08 짧은 화면의 6-4 결과 시트는 '공통 교차점 보기' 행을 덮는다", async ({ page }) => {
    // The dim lift is scoped to the group-sheet state, so 6-4 mode keeps the develop layering:
    // the fixed result sheet (z-index 30) paints over the static toggle row.
    await page.setViewportSize({ width: 375, height: 667 });
    // A tall result (like the three-page pair at :150) so the sheet reaches its 48dvh cap
    // instead of measuring the header-only placeholder.
    await page.route(`${API}/v1/articles/*/opinion-map/intersection**`, (route: Route) =>
      route.fulfill({ json: {
        group_a: "공공성", group_b: "실행성",
        common_points: ["주민의 건강과 이동을 함께 고려해야 해요.", "시행 전 충분한 근거가 필요해요.",
          "대안과 시행 시기를 함께 검토해야 해요.", "예산과 일정을 함께 공개해야 해요."],
        divergence: "대기질 개선을 먼저 볼지, 교통 흐름을 먼저 볼지 의견이 달라요. 두 기준의 우선순위를 두고도 시민이 다르게 판단하고 있어요.",
        page: 1, pages: 1, none: false } }),
    );
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "의견 지도");
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(0).click();
    await page.getByRole("switch").click();
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(0).click();
    await page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button").nth(1).click();
    const sheet = page.getByRole("dialog", { name: "공통 교차점" });
    await expect(sheet).toBeVisible({ timeout: 10_000 });
    // Wait for the mocked body, not just the header shell, before measuring.
    await expect(sheet.getByText("함께 중요하게 보는 점")).toBeVisible({ timeout: 10_000 });
    await page.evaluate(() => window.scrollTo(0, 0));
    const row = await page.locator(".map-common-toggle-row").boundingBox();
    const box = await sheet.boundingBox();
    expect(row).not.toBeNull();
    expect(box).not.toBeNull();
    const top = Math.max(box!.y, row!.y);
    const bottom = Math.min(box!.y + box!.height, row!.y + row!.height);
    expect(bottom - top, "375x667 must place the result sheet over the toggle row").toBeGreaterThan(0);
    // What the user hits inside the overlap is the result sheet, not the toggle row.
    const hit = await page.evaluate(({ x, y }) => document.elementFromPoint(x, y)?.closest(".map-intersection-sheet") !== null,
      { x: row!.x + row!.width / 2, y: (top + bottom) / 2 });
    expect(hit).toBe(true);
  });

});
