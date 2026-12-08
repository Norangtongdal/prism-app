// 하단 메뉴 '내 활동' (U-01 … U-04). The activity area (내 댓글 · 생각 기록; 저장한 이슈 is off
// since DEC-261208-saved-issues-off-9f3a) opens from the bottom nav at 내 댓글; 생각 기록 reaches
// the v2 editor for a real saved record.
import type { Page } from "@playwright/test";
import { expect, test } from "./fixtures";
import { FIXTURE, openIssueFromHome, signUp, thoughtToComplete } from "./support";

const nav = (page: Page) => page.getByRole("navigation", { name: "주요 메뉴" });
const activityTabs = (page: Page) => page.getByRole("tablist", { name: "내 활동" });
const sheet = (page: Page) => page.getByRole("dialog", { name: "내 생각 정리" });

// Saves one private v2 thought on the photo issue through the real briefing flow, then returns to Home
// (the briefing hides the bottom nav).
async function saveV2Thought(page: Page, text: string) {
  await signUp(page);
  await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
  await page.getByRole("button", { name: "내 생각 정리하기" }).click();
  await thoughtToComplete(page, text);
  await sheet(page).getByRole("button", { name: "비공개로 기록하기", exact: true }).click();
  await expect(page.getByText("생각 기록에 저장했어요")).toBeVisible({ timeout: 15_000 });
  await page.getByRole("button", { name: "목록으로" }).click();
}

// Bottom nav → 내 활동 → 생각 기록 → the saved record for the photo issue.
async function openSavedThought(page: Page) {
  await nav(page).getByRole("button", { name: "내 활동", exact: true }).click();
  await activityTabs(page).getByRole("tab", { name: "생각 기록" }).click();
  await page.locator("button.activity-thought-item").filter({ hasText: FIXTURE.photoIssue.title }).first().click();
  await expect(page.getByRole("heading", { name: "1 쟁점" })).toBeVisible({ timeout: 15_000 });
}

test.describe("U 하단 메뉴 내 활동", () => {
  test("U-01 하단 메뉴 순서: 피드 · 내 활동 · 설정", async ({ page }) => {
    await signUp(page);
    const labels = await nav(page).getByRole("button").evaluateAll(buttons => buttons.map(button => button.getAttribute("aria-label")));
    expect(labels).toEqual(["피드", "내 활동", "설정"]);
  });

  test("U-02 내 활동 탭 → 내 댓글이 열리고 내 활동 항목이 선택 표시", async ({ page }) => {
    await signUp(page);
    await nav(page).getByRole("button", { name: "내 활동", exact: true }).click();
    await expect(activityTabs(page).getByRole("tab", { name: "내 댓글" })).toHaveAttribute("aria-selected", "true");
    // 저장한 이슈 is off (DEC-261208-saved-issues-off-9f3a): no tab and no list behind the nav entry.
    await expect(activityTabs(page).getByRole("tab", { name: "저장한 이슈" })).toHaveCount(0);
    await expect(page.getByRole("heading", { name: "내 활동" })).toBeVisible();
    await expect(nav(page).getByRole("button", { name: "내 활동", exact: true })).toHaveAttribute("aria-current", "page");
    await expect(nav(page).getByRole("button", { name: "피드", exact: true })).toHaveAttribute("aria-current", "false");
  });

  test("U-03 내 활동 → 생각 기록 → v2 기록 열기 → v2 편집기에서 초안 수정 저장", async ({ page }) => {
    await saveV2Thought(page, "U03 이유");
    await openSavedThought(page);
    await page.getByRole("button", { name: "수정하기", exact: true }).click();
    const draft = page.locator(".thought-edit-v2 textarea").nth(2);
    await draft.fill("U03 수정 초안");
    await page.getByRole("button", { name: "저장", exact: true }).click();
    await expect(page.getByText("생각 기록을 저장했어요")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByText("U03 수정 초안")).toBeVisible();
  });

  test("U-04 생각 기록 수정 중 피드 탭 → 작성 중 나가기 확인, '계속 작성'이면 편집 유지", async ({ page }) => {
    await saveV2Thought(page, "U04 이유");
    await openSavedThought(page);
    await page.getByRole("button", { name: "수정하기", exact: true }).click();
    await page.locator(".thought-edit-v2 textarea").nth(2).fill("U04 바뀐 초안");
    await nav(page).getByRole("button", { name: "피드", exact: true }).click();
    const leave = page.getByRole("alertdialog").filter({ hasText: "작성 중인 내용이 있어요" });
    await expect(leave).toBeVisible();
    await leave.getByRole("button", { name: "계속 작성", exact: true }).click();
    await expect(page.getByRole("heading", { name: "생각 기록 수정" })).toBeVisible();
  });
});
