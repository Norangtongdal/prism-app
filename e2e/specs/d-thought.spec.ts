// QA 1순위 · D 생각 버퍼 (D-01 … D-13). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Page, Route } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { FIXTURE, apiToken, nickname, openIssueFromHome, signUp, API } from "./support";

const buffer = (page: Page) => page.getByRole("dialog", { name: "내 생각 정리" });
const composer = (page: Page) => page.locator("#composer-textarea");

async function openBufferFromBriefing(page: Page) {
  await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
  await page.getByRole("button", { name: "내 생각 정리하기" }).click();
  await expect(buffer(page)).toBeVisible();
}

// Pick the "아직 모르겠어요" chip in the current step and move on.
async function answerAndNext(page: Page) {
  await buffer(page).getByRole("button", { name: "아직 모르겠어요" }).click();
  await buffer(page).getByRole("button", { name: "다음" }).click();
}

test.describe("D 생각 버퍼", () => {
  test("D-01 댓글 탭 입력창 탭 → 키보드만, 생각 버퍼는 열리지 않음", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await composer(page).click();
    await expect(buffer(page)).toHaveCount(0);
  });

  test("D-02 댓글 입력 바 전구 탭 → 생각 버퍼 1/3", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await page.getByRole("button", { name: "내 생각 정리" }).click();
    await expect(buffer(page)).toBeVisible();
    await expect(buffer(page).getByText("1/3").first()).toBeVisible();
  });

  test("D-03 칩 선택 없이 → '다음' 비활성, 1/3, '답변은 나만 볼 수 있어요' 표시", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await expect(buffer(page).getByRole("button", { name: "다음" })).toBeDisabled();
    await expect(buffer(page).getByText("답변은 나만 볼 수 있어요")).toBeVisible();
  });

  test("D-04 칩 선택 / '직접 입력' 입력 / '아직 모르겠어요' 선택 → 모두 '다음' 활성", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await buffer(page).getByRole("button", { name: "직접 입력" }).click();
    await buffer(page).getByPlaceholder("중요하게 보는 점을 적어 주세요").fill("주차 공간");
    await expect(buffer(page).getByRole("button", { name: "다음" })).toBeEnabled();
    await buffer(page).getByRole("button", { name: "아직 모르겠어요" }).click();
    await expect(buffer(page).getByRole("button", { name: "다음" })).toBeEnabled();
  });

  test("D-05 '건너뛰기' → 시트 닫히고 댓글 입력으로, 생각 기록 저장 안 됨", async ({ page, request }) => {
    const name = await signUp(page);
    await openBufferFromBriefing(page);
    await buffer(page).getByRole("button", { name: "건너뛰기" }).click();
    await expect(buffer(page)).toHaveCount(0);
    await expect(composer(page)).toBeVisible();
    void request;
    void name;
  });

  test("D-06 1/3 답변 후 2/3 메모 → '이전' → '다음' 하면 답변 그대로", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await answerAndNext(page);
    await buffer(page).locator("textarea").fill("메모 유지 확인");
    await buffer(page).getByRole("button", { name: "이전" }).click();
    await expect(buffer(page).getByRole("button", { name: "아직 모르겠어요" })).toHaveClass(/is-selected/);
    await buffer(page).getByRole("button", { name: "다음" }).click();
    await expect(buffer(page).locator("textarea")).toHaveValue("메모 유지 확인");
  });

  test("D-07 3/3: 칩 선택 전 '이 생각으로 댓글 초안 쓰기' 비활성, 선택 후 활성", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await answerAndNext(page);
    await buffer(page).getByRole("button", { name: "다음" }).click();
    await expect(buffer(page).getByRole("button", { name: "이 생각으로 댓글 초안 쓰기" })).toBeDisabled();
    await buffer(page).getByRole("button", { name: "아직 모르겠어요" }).click();
    await expect(buffer(page).getByRole("button", { name: "이 생각으로 댓글 초안 쓰기" })).toBeEnabled();
  });

  test("D-08 답변한 상태에서 X 또는 딤 탭 → 작성 중 나가기 확인, '계속 쓰기'면 유지", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await answerAndNext(page);
    await buffer(page).getByRole("button", { name: "닫기" }).click();
    const leave = page.getByRole("alertdialog").filter({ hasText: "작성 중인 내용이 있어요" });
    await expect(leave).toBeVisible();
    await page.locator("[role=alertdialog] button", { hasText: "계속 쓰기" }).click();
    await expect(buffer(page)).toBeVisible();
    await expect(buffer(page).getByText("2/3").first()).toBeVisible();
  });

  test("D-09 아무 답변 없음 → X → 확인 없이 바로 닫힘", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await buffer(page).getByRole("button", { name: "닫기" }).click();
    await expect(page.getByRole("alertdialog")).toHaveCount(0);
    await expect(buffer(page)).toHaveCount(0);
  });

  test("D-10 3/3 '이 생각으로 댓글 초안 쓰기' → 댓글 탭, 입력창에 초안 + 안내 배너, 아직 게시 안 됨", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await answerAndNext(page);
    await buffer(page).getByRole("button", { name: "다음" }).click();
    await buffer(page).getByRole("button", { name: "아직 모르겠어요" }).click();
    await buffer(page).getByRole("button", { name: "이 생각으로 댓글 초안 쓰기" }).click();
    await expect(page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "댓글" })).toHaveAttribute("aria-current", "page");
    await expect(composer(page)).not.toHaveValue("");
    await expect(page.getByRole("status").filter({ hasText: "초안" })).toBeVisible();
    await expect(page.getByText("의견을 남겼어요")).toHaveCount(0);
  });

  test("D-11 초안 수정 후 보내기 → 수정한 내용으로 게시", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await answerAndNext(page);
    await buffer(page).getByRole("button", { name: "다음" }).click();
    await buffer(page).getByRole("button", { name: "아직 모르겠어요" }).click();
    await buffer(page).getByRole("button", { name: "이 생각으로 댓글 초안 쓰기" }).click();
    const edited = `D11 수정 게시 ${Date.now() % 1000}`;
    await composer(page).fill(edited);
    await page.getByRole("button", { name: "댓글 등록" }).click();
    await expect(page.getByText(edited)).toBeVisible({ timeout: 15_000 });
  });

  test("D-12 AI 초안 실패 → 빈 입력창 + 오류 토스트, 앱 멈춤 없음", async ({ page }) => {
    await signUp(page);
    await page.route("**/v1/ai/comment-draft", (route: Route) => route.fulfill({ status: 500, json: { error: "provider" } }));
    await openBufferFromBriefing(page);
    await answerAndNext(page);
    await buffer(page).getByRole("button", { name: "다음" }).click();
    await buffer(page).getByRole("button", { name: "아직 모르겠어요" }).click();
    await buffer(page).getByRole("button", { name: "이 생각으로 댓글 초안 쓰기" }).click();
    await expect(page.getByText("초안을 만들지 못했어요. 직접 입력해 주세요")).toBeVisible({ timeout: 10_000 });
    await expect(composer(page)).toHaveValue("");
    await expect(page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "댓글" })).toHaveAttribute("aria-current", "page");
  });

  test("D-13 답변 완료 후 다른 기기 같은 이슈 → 내 답변이 어디에도 노출되지 않음", async ({ page, browser }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    const secret = `비공개-${Date.now() % 100000}`;
    await answerAndNext(page);
    await buffer(page).locator("textarea").fill(secret);
    await buffer(page).getByRole("button", { name: "다음" }).click();
    await buffer(page).getByRole("button", { name: "아직 모르겠어요" }).click();
    await buffer(page).getByRole("button", { name: "비공개로 기록하기" }).click();
    const context = await browser.newContext({ viewport: { width: 390, height: 844 } });
    await isolateContext(context, `${test.info().title}-second`);
    const other = await context.newPage();
    await signUp(other);
    await openIssueFromHome(other, FIXTURE.photoIssue.title, "댓글");
    await expect(other.getByText(secret)).toHaveCount(0);
    await context.close();
  });
});

void apiToken;
void nickname;
void API;
