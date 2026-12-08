// QA 1순위 · D 생각 버퍼 (D-01 … D-17). Source: Prism MVP QA 테스트 케이스 (Nov 10).
// The sheet is the v2 adaptive flow (Figma M01 v2) whose completion step is an AI draft, with the
// skeleton + "왜냐하면" form only as the failure path (DEC-261124-thought-v2-3f8a, DEC-261208-ai-draft-refine).
// The hand-off opens the comment composer with one of five random sentence frames in front of the draft
// (DEC-261208-comment-frame), so the assertions check structure and content, not one fixed opening.
import type { Page, Route } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { FIXTURE, API, openIssueFromHome, signUp, thoughtToComplete, aiDraftReady } from "./support";

const buffer = (page: Page) => page.getByRole("dialog", { name: "내 생각 정리" });
const composer = (page: Page) => page.locator("#composer-textarea");
const button = (page: Page, name: string) => buffer(page).getByRole("button", { name, exact: true });

async function openBufferFromBriefing(page: Page) {
  await openIssueFromHome(page, FIXTURE.photoIssue.title, "브리핑");
  await page.getByRole("button", { name: "내 생각 정리하기" }).click();
  await expect(buffer(page)).toBeVisible();
}

// Step 1: the "아직 잘 모르겠어요" choice is always available and sends no issue-specific text.
async function pickUnsureStep1AndNext(page: Page) {
  await button(page, "아직 잘 모르겠어요").click();
  await button(page, "다음").click();
  await expect(button(page, "아직 모르겠어요")).toBeVisible({ timeout: 15_000 });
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

  test("D-03 1단계 선택 없이 → '다음' 비활성, '답변은 나만 볼 수 있어요' 표시", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await expect(button(page, "다음")).toBeDisabled();
    await expect(buffer(page).getByText("답변은 나만 볼 수 있어요")).toBeVisible();
  });

  test("D-04 칩 선택 / '직접 입력' 입력 / '아직 잘 모르겠어요' 선택 → 모두 '다음' 활성", async ({ page }) => {
    // Adjusted per DEC-261124-thought-v2-3f8a: the step-1 unsure choice is "아직 잘 모르겠어요" (was "아직 모르겠어요").
    await signUp(page);
    await openBufferFromBriefing(page);
    await button(page, "직접 입력").click();
    await buffer(page).getByPlaceholder("중요하게 보는 점을 적어 주세요").fill("주차 공간");
    await expect(button(page, "다음")).toBeEnabled();
    await button(page, "아직 잘 모르겠어요").click();
    await expect(button(page, "다음")).toBeEnabled();
  });

  test("D-05 '건너뛰기' → 시트 닫히고 댓글 입력으로, 생각 기록 저장 안 됨", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await button(page, "건너뛰기").click();
    await expect(buffer(page)).toHaveCount(0);
    await expect(composer(page)).toBeVisible();
  });

  test("D-06 2단계 질문이 1단계 답 뒤에 뜸 → '이전' → '다음' 하면 키워드·글 그대로", async ({ page }) => {
    // Adjusted per DEC-261124-thought-v2-3f8a: step 2 asks the question live and keeps keywords and text.
    await signUp(page);
    await openBufferFromBriefing(page);
    await button(page, "생활 방식 변화").click();
    await button(page, "다음").click();
    await expect(buffer(page).getByRole("heading", { name: "선택한 쟁점에서 무엇을 더 살펴보고 싶나요?" })).toBeVisible({ timeout: 15_000 });
    await button(page, "영향받는 사람").click();
    await buffer(page).locator("textarea").fill("메모 유지 확인");
    await button(page, "이전").click();
    await button(page, "다음").click();
    await expect(button(page, "영향받는 사람")).toHaveAttribute("aria-pressed", "true");
    await expect(buffer(page).locator("textarea")).toHaveValue("메모 유지 확인");
  });

  test("D-07 3단계: 키워드·글이 모두 비면 '정리 보기' 비활성, 키워드 선택 후 활성", async ({ page }) => {
    // Adjusted per DEC-261124-thought-v2-3f8a: the completion step is reached through '정리 보기'.
    await signUp(page);
    await openBufferFromBriefing(page);
    await button(page, "생활 방식 변화").click();
    await button(page, "다음").click();
    await button(page, "영향받는 사람").click();
    await button(page, "다음").click();
    await expect(button(page, "필요한 기준")).toBeVisible({ timeout: 15_000 });
    await expect(button(page, "정리 보기")).toBeDisabled();
    await button(page, "필요한 기준").click();
    await expect(button(page, "정리 보기")).toBeEnabled();
  });

  test("D-08 답변한 상태에서 X 또는 딤 탭 → 작성 중 나가기 확인, '계속 쓰기'면 유지", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await pickUnsureStep1AndNext(page);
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

  test("D-10 완료 '이 정리로 댓글 초안 쓰기' → 댓글 탭, 입력창에 초안, 아직 게시 안 됨", async ({ page }) => {
    // DEC-261208-ai-draft-refine: the draft is the AI text. DEC-261208-comment-frame: the hand-off puts
    // one of five random frames in front of it, so the composer ends with the draft and starts with a frame.
    await signUp(page);
    await openBufferFromBriefing(page);
    await thoughtToComplete(page);
    const draft = await aiDraftReady(page);
    const draftText = await draft.inputValue();
    await button(page, "이 정리로 댓글 초안 쓰기").click();
    await expect(page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: "댓글" })).toHaveAttribute("aria-current", "page");
    await expect(composer(page)).not.toHaveValue("");
    const applied = await composer(page).inputValue();
    expect(applied.endsWith(draftText), "the frame is prepended to the draft, not trimmed").toBe(true);
    expect(applied.length, "a sentence frame opens the draft").toBeGreaterThan(draftText.length);
    await expect(page.getByText("생각 정리로 초안을 만들었어요", { exact: false })).toBeVisible();
    await expect(page.getByText("의견을 남겼어요")).toHaveCount(0);
  });

  test("D-11 초안 수정 후 보내기 → 수정한 내용으로 게시", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await thoughtToComplete(page);
    await button(page, "이 정리로 댓글 초안 쓰기").click();
    const edited = `D11 수정 게시 ${Date.now() % 1000}`;
    await composer(page).fill(edited);
    await page.getByRole("button", { name: "댓글 등록" }).click();
    await expect(page.getByText(edited)).toBeVisible({ timeout: 15_000 });
  });

  test("D-12 초안 생성 실패 → 뼈대 양식·왜냐하면 한 줄 유지, 내가 쓴 글 그대로, 오류 없이 계속", async ({ page }) => {
    // DEC-261208-ai-draft-refine: a failed `thought-draft` keeps the skeleton tree and the user's own
    // "왜냐하면" line (the DEC-261202-own-words-draft form), and the hand-off still carries that draft.
    await signUp(page);
    await page.route("**/v1/ai/thought-draft", (route: Route) => route.fulfill({ status: 500, json: { error: "provider" } }));
    await openBufferFromBriefing(page);
    await thoughtToComplete(page, "D12 폴백 이유");
    await expect(buffer(page).getByText("지금은 AI가 초안을 쓰지 못했어요", { exact: false })).toBeVisible({ timeout: 15_000 });
    await expect(buffer(page).locator(".thought-own-preview")).toContainText("「생활 방식 변화」");
    await expect(buffer(page).locator(".thought-own-field textarea")).toHaveValue("D12 폴백 이유");
    await expect(buffer(page).locator(".thought-own-prefix")).toHaveText("왜냐하면");
    await expect(buffer(page).getByRole("alert")).toHaveCount(0);
    await button(page, "이 정리로 댓글 초안 쓰기").click();
    expect(await composer(page).inputValue()).toContain("「생활 방식 변화」");
  });

  test("D-13 답변 완료 후 다른 기기 같은 이슈 → 내 답변이 어디에도 노출되지 않음", async ({ page, browser }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    const secret = `비공개-${Date.now() % 100000}`;
    await thoughtToComplete(page, secret);
    await button(page, "비공개로 기록하기").click();
    const context = await browser.newContext({ viewport: { width: 390, height: 844 } });
    await isolateContext(context, `${test.info().title}-second`);
    const other = await context.newPage();
    await signUp(other);
    await openIssueFromHome(other, FIXTURE.photoIssue.title, "댓글");
    await expect(other.getByText(secret)).toHaveCount(0);
    await context.close();
  });

  test("D-14 (DEC-261124-thought-v2-3f8a) 2단계 '아직 모르겠어요' → 생각할 단서 칩, 하나 고르면 다음 활성", async ({ page }) => {
    await signUp(page);
    await openBufferFromBriefing(page);
    await button(page, "생활 방식 변화").click();
    await button(page, "다음").click();
    await expect(button(page, "아직 모르겠어요")).toBeVisible({ timeout: 15_000 });
    await button(page, "아직 모르겠어요").click();
    await expect(buffer(page).getByRole("heading", { name: "생각할 단서를 골라 볼까요?" })).toBeVisible();
    await button(page, "관련 기술 살펴보기").click();
    await expect(button(page, "관련 기술 살펴보기")).toHaveAttribute("aria-pressed", "true");
    await expect(button(page, "다음")).toBeEnabled();
  });

  test("D-15 (DEC-261124-thought-v2-3f8a) 2단계 질문 생성 중 → '다음 질문 준비 중…', 다음 비활성", async ({ page }) => {
    await signUp(page);
    await page.route("**/v1/ai/thought-next", async (route: Route) => {
      await new Promise(resolve => setTimeout(resolve, 2_500));
      await route.continue();
    });
    await openBufferFromBriefing(page);
    await button(page, "생활 방식 변화").click();
    await button(page, "다음").click();
    await expect(buffer(page).getByRole("status").filter({ hasText: "다음 질문 준비 중" })).toBeVisible({ timeout: 5_000 });
    await expect(buffer(page).getByRole("button", { name: "다음 질문 준비 중…", exact: true })).toBeDisabled();
    await expect(button(page, "영향받는 사람")).toBeVisible({ timeout: 15_000 });
  });

  test("D-16 (DEC-261124-thought-v2-3f8a) 2단계 질문 요청 실패 → 기본 질문으로 이어감", async ({ page }) => {
    await signUp(page);
    await page.route("**/v1/ai/thought-next", (route: Route) => route.fulfill({ status: 500, json: { error: "provider" } }));
    await openBufferFromBriefing(page);
    await button(page, "생활 방식 변화").click();
    await button(page, "다음").click();
    await expect(buffer(page).getByRole("heading", { name: "선택한 쟁점에서 무엇을 더 생각해 보고 싶나요?" })).toBeVisible({ timeout: 15_000 });
    await expect(button(page, "중요한 영향")).toBeVisible();
  });

  test("D-17 (DEC-261124-thought-v2-3f8a) 예전 캐시 브리핑(thought_start 없음) → 1단계 기본 질문, 직접 입력으로 진행", async ({ page }) => {
    await signUp(page);
    // Remove thought_start from both the list payload and the issue the sheet loads
    // (`GET /v1/issues/{id}`), as an older cached briefing would.
    await page.route("**/v1/issues**", async (route: Route) => {
      const response = await route.fetch();
      const body = await response.json();
      const strip = (issue: { briefing?: { thought_start?: unknown } } | undefined) => {
        if (issue?.briefing) delete issue.briefing.thought_start;
      };
      for (const item of body.items ?? []) strip(item);
      strip(body);
      await route.fulfill({ response, json: body });
    });
    await openBufferFromBriefing(page);
    await expect(buffer(page).getByRole("heading", { name: "이 이슈에서 가장 중요하게 보는 점은 무엇인가요?" })).toBeVisible();
    await expect(button(page, "생활 방식 변화")).toHaveCount(0);
    await button(page, "직접 입력").click();
    await buffer(page).getByPlaceholder("중요하게 보는 점을 적어 주세요").fill("예전 캐시 입력");
    await button(page, "다음").click();
    await expect(button(page, "영향받는 사람")).toBeVisible({ timeout: 15_000 });
  });
});

void API;
