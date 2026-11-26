// QA 3·4순위 (K-01 … K-09, N-01). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Page } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { FIXTURE, apiComment, apiToken, nickname, openIssueFromHome, signUp, thoughtToComplete } from "./support";

const buffer = (page: Page) => page.getByRole("dialog", { name: "내 생각 정리" });
const composer = (page: Page) => page.locator("#composer-textarea");
const bubbles = (page: Page) => page.locator(".map-bubbles[aria-label='댓글 의견 묶음'] button");

test.describe("K 3·4순위", () => {
  test("K-01 비공개로 기록하기 → 시트 닫히고 브리핑에 머무름 + 토스트, 댓글은 게시 안 됨", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
    await page.getByRole("button", { name: "내 생각 정리하기" }).click();
    // Adjusted per DEC-261124-thought-v2-3f8a: the private save lives on the completion step (after 정리 보기).
    await thoughtToComplete(page, "K01 비공개 기록");
    await buffer(page).getByRole("button", { name: "비공개로 기록하기", exact: true }).click();
    await expect(buffer(page)).toHaveCount(0);
    await expect(page.getByText("생각 기록에 저장했어요")).toBeVisible();
    await expect(page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "브리핑" })).toHaveAttribute("aria-current", "page");
  });

  test("K-02 댓글 입력 전 '생각해 볼 질문' 추천 바, ↻ → 다른 질문, 입력을 시작하면 사라짐", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "댓글");
    const bar = page.getByRole("group", { name: "생각해 볼 질문" });
    await expect(bar).toBeVisible({ timeout: 15_000 });
    const previousQuestion = await bar.locator("span").innerText();
    await bar.getByRole("button", { name: "다른 질문" }).click();
    await expect(bar.locator("span")).not.toHaveText(previousQuestion);
    await composer(page).fill("입력 시작");
    await expect(bar).toHaveCount(0);
  });

  test("K-03 의견 지도 ⓘ → 버블·크기·교차점 의미, 공개 댓글만, 분류가 틀릴 수 있다는 안내", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "의견 지도");
    await page.getByRole("button", { name: "지도 읽는 법" }).click();
    await expect(page.getByText(/틀릴 수도/)).toBeVisible();
    await expect(page.getByText(/공개 댓글/)).toBeVisible();
  });

  test("K-05 '내 의견으로 지도 앞당기기' → 댓글 탭, 입력창에 바로 포커스", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.zeroCommentIssue.title, "의견 지도");
    await page.getByRole("button", { name: "내 의견으로 지도 앞당기기" }).click();
    await expect(page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "댓글" })).toHaveAttribute("aria-current", "page");
    await expect(composer(page)).toBeFocused();
  });

  test("K-07 설정 → 프로필 줄 → 새 닉네임(2~10자) → 저장 → 토스트, 프로필 줄 갱신", async ({ page }) => {
    await signUp(page);
    await page.locator(".home-nav-item", { hasText: "설정" }).click();
    await page.locator(".settings-profile").click();
    const next = nickname("새이름");
    await page.getByRole("textbox", { name: "공개 닉네임" }).fill(next);
    await page.getByRole("button", { name: "저장" }).click();
    await expect(page.getByText("닉네임을 저장했어요")).toBeVisible();
    await expect(page.locator(".settings-profile")).toContainText(next);
    await page.locator('.home-nav-item[aria-label="피드"]').click();
    await expect(page.locator(".home-greeting")).toContainText(`${next} 님 반가워요!`);
  });

  test("K-08 다른 사용자가 쓰는 닉네임으로 저장 → '이미 사용 중인 닉네임이에요', 저장 안 됨", async ({ page, request }) => {
    const taken = nickname("점유");
    await apiToken(request, taken);
    await signUp(page);
    await page.locator(".home-nav-item", { hasText: "설정" }).click();
    await page.locator(".settings-profile").click();
    await page.getByRole("textbox", { name: "공개 닉네임" }).fill(taken);
    await page.getByRole("button", { name: "저장" }).click();
    await expect(page.getByText("이미 사용 중인 닉네임이에요")).toBeVisible({ timeout: 10_000 });
    await expect(page.getByRole("textbox", { name: "공개 닉네임" })).toBeVisible();
  });

  test("K-09 수정 전 댓글 → 닉네임 변경 → 새 댓글: 이전 댓글은 이전 닉네임, 새 댓글은 새 닉네임", async ({ page }) => {
    const before = await signUp(page);
    await openIssueFromHome(page, FIXTURE.noPhotoIssue.title, "댓글");
    await page.locator("#composer-textarea").fill(`K09 이전 ${Date.now() % 1000}`);
    await page.getByRole("button", { name: "댓글 등록" }).click();
    await expect(page.getByText("의견을 남겼어요")).toBeVisible();
    await page.getByRole("button", { name: "목록으로" }).click();
    await page.locator(".home-nav-item", { hasText: "설정" }).click();
    await page.locator(".settings-profile").click();
    const after = nickname("바뀐이");
    await page.getByRole("textbox", { name: "공개 닉네임" }).fill(after);
    await page.getByRole("button", { name: "저장" }).click();
    await expect(page.getByText("닉네임을 저장했어요")).toBeVisible();
    await page.locator(".home-bottom-nav").getByRole("button").first().click();
    await openIssueFromHome(page, FIXTURE.noPhotoIssue.title, "댓글");
    await page.locator("#composer-textarea").fill(`K09 이후 ${Date.now() % 1000}`);
    await page.getByRole("button", { name: "댓글 등록" }).click();
    await expect(page.locator("article", { hasText: "K09 이후" })).toContainText(after, { timeout: 15_000 });
    await expect(page.locator("article", { hasText: "K09 이전" })).toContainText(before);
  });

  test("N-01 AI 톤 필터: 켜기 → '허용 범위 내 보기' → 순화 → '다시 숨기기'", async ({ page, request }) => {
    // The E2E mock flags comments containing the marker E2E_TONE_FLAG (scripts/mock-openrouter.mjs:39).
    const author = await apiToken(request, nickname("공격"));
    const text = `N01 E2E_TONE_FLAG ${Date.now() % 1000}`;
    await apiComment(request, author, FIXTURE.noSummaryIssue.articleId, text);
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noSummaryIssue.title, "댓글");
    // Turn the AI tone filter on in the 댓글 필터 sheet, then close the sheet from its overlay.
    await page.getByRole("button", { name: /톤 필터/ }).click();
    const toggle = page.locator(".tone-filter-toggle");
    await expect(toggle).toBeVisible();
    // The chip label states the filter; toggle only when it reads 꺼짐.
    if ((await page.getByText("AI 톤 필터 꺼짐").count()) > 0) await toggle.click();
    await expect(page.getByText("AI 톤 필터 켜짐").first()).toBeAttached();
    await page.locator(".comments-sheet-overlay").click({ position: { x: 4, y: 4 } });
    // Flagged comment folds: the masked copy shows and the marked text is gone.
    await expect(page.getByText("공격적인 표현이 포함되어 숨겨졌어요.").first()).toBeVisible({ timeout: 10_000 });
    await expect(page.locator("article", { hasText: text })).toHaveCount(0);
    await page.getByRole("button", { name: "허용 범위 내 보기" }).first().click();
    await expect(page.getByRole("button", { name: "다시 숨기기" }).first()).toBeVisible();
    await page.getByRole("button", { name: "다시 숨기기" }).first().click();
    await expect(page.getByRole("button", { name: "허용 범위 내 보기" }).first()).toBeVisible();
  });

});
