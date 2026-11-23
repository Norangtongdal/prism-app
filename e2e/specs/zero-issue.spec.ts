// Zero-comment issue (91204) cases. They share one issue whose comment count they assert,
// so they run serially in this file and no other spec posts to 91204.
import type { Page } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { FIXTURE, apiToken, nickname, openIssueFromHome, signUp, apiComment } from "./support";

test.describe.configure({ mode: "serial" });
const bubbles = (page: Page) => page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button");
test.describe("zero-comment issue (serial)", () => {
  test("E-15 댓글 0개 이슈 → 캐릭터 + 첫 댓글 유도 문구, 입력 바 표시", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.zeroCommentIssue.title, "댓글");
    await expect(page.getByText(/첫 (댓글|의견)/)).toBeVisible({ timeout: 15_000 });
    await expect(page.locator("#composer-textarea")).toBeVisible();
  });

  test("K-04 댓글 14개 이하 → '아직 의견이 모이는 중이에요' + 진행 막대 n/15 + '내 의견으로 지도 앞당기기'", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.zeroCommentIssue.title, "의견 지도");
    await expect(page.getByText("아직 의견이 모이는 중이에요")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByText("0 / 15")).toBeVisible();
    await expect(page.getByRole("button", { name: "내 의견으로 지도 앞당기기" })).toBeVisible();
  });

  test("K-06 댓글 14개 → 15번째 댓글 게시 → 의견 지도 탭 → 지도가 열림", async ({ page, request }) => {
    const author = await apiToken(request, nickname("열네명"));
    for (let index = 1; index <= 14; index += 1) {
      await apiComment(request, author, FIXTURE.zeroCommentIssue.articleId, `K06 댓글 ${index}`);
    }
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.zeroCommentIssue.title, "댓글");
    await page.locator("#composer-textarea").fill(`K06 15번째 ${Date.now() % 1000}`);
    await page.getByRole("button", { name: "댓글 등록" }).click();
    await expect(page.getByText("의견을 남겼어요")).toBeVisible({ timeout: 15_000 });
    await page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "의견 지도" }).click();
    await expect(bubbles(page).first()).toBeVisible({ timeout: 20_000 });
  });

});
