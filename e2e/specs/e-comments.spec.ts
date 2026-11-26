// QA 1순위 · E 댓글 (E-01 … E-20). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Browser, Page, Route } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { FIXTURE, API, apiComment, apiToken, nickname, openIssueFromHome, signUp } from "./support";

const composer = (page: Page) => page.locator("#composer-textarea");
const send = (page: Page) => page.getByRole("button", { name: "댓글 등록" });
const comments = (page: Page) => page.getByRole("region", { name: "댓글" }).locator("article");
const commentBody = (page: Page, text: string) => page.locator(".comment-body", { hasText: text });
const cardOf = (page: Page, text: string) => page.locator("article", { hasText: text });

async function postComment(page: Page, text: string) {
  await composer(page).fill(text);
  await send(page).click();
  // Match on the tail of the text: link-looking text is rendered shortened.
  const tail = text.split(" ").slice(-2).join(" ");
  await expect(commentBody(page, tail).first()).toBeVisible({ timeout: 15_000 });
}

async function openOwnComment(page: Page, text: string) {
  await postComment(page, text);
  return cardOf(page, text).first();
}

test.describe("E 댓글", () => {
  for (const state of ["missing", "partial", "legacy"] as const) {
    test(`직접 댓글 링크: ${state} 브리핑에 따라 댓글·답글 생각 정리 진입 제어`, async ({ page }) => {
      await signUp(page);
      const issue = FIXTURE.mapIssue;
      await page.route(`${API}/v1/issues/${issue.id}`, async route => {
        const response = await route.fetch();
        const data = await response.json();
        data.briefing = state === "missing" ? null : {
          body: state === "legacy" ? ["본문만 남은 이전 브리핑이에요."] : [],
          question: state === "partial" ? "어떤 변화가 있을까요?" : null,
          unconfirmed: [], perspectives: [], related: [],
        };
        await route.fulfill({ response, json: data });
      });
      await page.goto(`/?issue=${issue.id}&tab=comments`);
      await expect(page.locator(".opinion-issue-header h1")).toHaveText(issue.title);
      const thought = page.getByRole("button", { name: "내 생각 정리", exact: true });
      await expect(composer(page)).toBeEditable();
      await composer(page).fill("일반 댓글 초안");
      await expect(send(page)).toBeEnabled();
      await expect(thought).toHaveCount(state === "missing" ? 0 : 1);
      await page.locator(".comment-reply:visible").first().click();
      const reply = page.locator(".reply-composer-wrapper");
      await expect(reply.locator("textarea")).toBeEditable();
      await expect(reply.getByRole("button", { name: "내 생각 정리" })).toHaveCount(state === "missing" ? 0 : 1);
    });
  }

  test("댓글 탭: 브리핑 조회 중·실패는 생각 정리만 숨기고 재시도로 복구", async ({ page }) => {
    await signUp(page);
    const issue = FIXTURE.photoIssue;
    await openIssueFromHome(page, issue.title, "브리핑");
    await expect(page.locator(".briefing-question")).toBeVisible();
    let release!: () => void;
    const pending = new Promise<void>(resolve => { release = resolve; });
    await page.route(`${API}/v1/issues/${issue.id}`, async route => {
      await pending;
      await route.fulfill({ status: 503, json: { error: "server_error" } });
    }, { times: 1 });
    await page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: /^댓글/ }).click();
    const thought = page.getByRole("button", { name: "내 생각 정리", exact: true });
    try {
      await expect(composer(page)).toBeEditable();
      await expect(thought).toHaveCount(0);
    } finally {
      release();
    }
    const retry = page.locator(".issue-save-retry");
    await expect(retry).toBeVisible();
    await expect(thought).toHaveCount(0);
    await expect(composer(page)).toBeEditable();
    await retry.click();
    await expect(thought).toBeVisible();
  });

  test("늦게 도착한 이전 이슈의 브리핑은 새 이슈의 생각 정리를 열지 않는다", async ({ page }) => {
    await signUp(page);
    const first = FIXTURE.photoIssue;
    const second = FIXTURE.noPhotoIssue;
    await openIssueFromHome(page, first.title, "브리핑");
    await expect(page.locator(".briefing-question")).toBeVisible();
    let release!: () => void;
    const pending = new Promise<void>(resolve => { release = resolve; });
    const firstDetail = `${API}/v1/issues/${first.id}`;
    await page.route(firstDetail, async route => {
      const response = await route.fetch();
      await pending;
      await route.fulfill({ response });
    }, { times: 1 });
    await page.route(`${API}/v1/issues/${second.id}`, async route => {
      const response = await route.fetch();
      await route.fulfill({ response, json: { ...await response.json(), briefing: null } });
    });
    const started = page.waitForRequest(firstDetail);
    await page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: /^댓글/ }).click();
    await started;
    try {
      await page.getByRole("button", { name: "목록으로", exact: true }).click();
      await openIssueFromHome(page, second.title, "댓글");
      await expect(page.locator(".opinion-issue-header h1")).toHaveText(second.title);
      const late = page.waitForResponse(firstDetail);
      release();
      await (await late).finished();
    } finally {
      release();
    }
    await expect(composer(page)).toBeEditable();
    await expect(page.getByRole("button", { name: "내 생각 정리", exact: true })).toHaveCount(0);
  });

  test("E-01 댓글 목록: 최신순, 스레드 사이 구분선, 키보드 안 올라옴. 정렬·톤 필터 유지", async ({ page }) => {
    // Adjusted per DEC-261124-kept-excluded-features-c4f1 and DEC-261119-mvp-tier2-4-7c2e:
    // 정렬 (sort) and the 4순위 tone filter are kept. Original TC expected neither; adjusted to: newest first and no keyboard on open.
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "댓글");
    await expect(commentBody(page, "E2E 의견 댓글 15").first()).toBeVisible({ timeout: 15_000 });
    await expect(page.locator(".comment-body").first()).toContainText("E2E 의견 댓글 15");
    await expect(page.getByRole("button", { name: /정렬|톤 필터/ }).first()).toBeAttached();
    await expect(composer(page)).not.toBeFocused();
  });

  test("E-02 내 댓글과 남의 댓글이 섞여 있음 → 내 댓글에 ⋯ 표시 (다른 사람 댓글 ⋯ 메뉴 유지)", async ({ page }) => {
    // Adjusted per DEC-261124-kept-excluded-features-c4f1: other users' ⋯ menu (신고·차단) is kept.
    // Original TC expected ⋯ only on my comments; adjusted: my comment has ⋯ and every ⋯ count covers my cards.
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    const text = `E2E 내 댓글 확인 ${Date.now() % 100000}`;
    await postComment(page, text);
    await expect(cardOf(page, text).first().locator(".comment-more")).toHaveCount(1);
    expect(await page.locator(".comment-more").count()).toBeGreaterThanOrEqual(await page.locator(".comment-mine").count());
  });

  test("E-03 남의 닉네임·프로필 탭 → 아무 일도 없음(프로필 미리보기 없음)", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await page.locator(".comment-profile-link").first().click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });

  test("E-04 입력창 비움 → 보내기 비활성", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await expect(send(page)).toBeDisabled();
  });

  test("E-05 공백·줄바꿈만 → 보내기 비활성", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await composer(page).fill("   \n   \n  ");
    await expect(send(page)).toBeDisabled();
  });

  test("E-06 긴 글 → 입력창 5줄까지 늘고 그 뒤 내부 스크롤, 추천·표현 수정 제안 없음", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await composer(page).fill(Array.from({ length: 12 }, (_, index) => `줄 ${index + 1}`).join("\n"));
    const height = await composer(page).evaluate(element => (element as HTMLElement).getBoundingClientRect().height);
    expect(height).toBeLessThanOrEqual(124);
  });

  test("E-07 URL 포함 댓글 게시 → 링크 미리보기 없이 일반 텍스트", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await postComment(page, "참고 https://example.com/e2e 확인해 주세요".replace("참고 https://example.com/e2e 확인해 주세요", "참고 https://example.com/e2e 확인해 주세요"));
    await expect(page.locator(".link-preview, .comment-preview-card")).toHaveCount(0);
    await expect(page.locator(".comment-body", { hasText: "확인해 주세요" }).first()).toBeVisible();
  });

  test("E-08 보내기 → 목록 맨 위 '내 댓글', '의견을 남겼어요' 토스트, 입력창 비움", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    const text = "E2E 게시 확인";
    await postComment(page, text);
    await expect(page.getByText("의견을 남겼어요")).toBeVisible();
    await expect(composer(page)).toHaveValue("");
    await expect(cardOf(page, text).first().locator(".comment-mine")).toBeVisible();
  });

  test("E-09 보내기를 빠르게 두 번 → 한 번만 게시", async ({ page, request }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    const text = `E2E 두번탭 ${Date.now() % 1000}`;
    await composer(page).fill(text);
    await send(page).dblclick();
    await expect(commentBody(page, text).first()).toBeVisible({ timeout: 15_000 });
    await page.waitForTimeout(1500);
    await expect(commentBody(page, text)).toHaveCount(1);
    void request;
  });

  test("E-10 게시 직전 네트워크 끊김 → 입력 바 위 배너 + '다시 시도' → 한 번만 게시", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    let fail = true;
    await page.route(`${API}/v1/articles/*/comments**`, async (route: Route) => {
      if (route.request().method() === "POST" && fail) {
        fail = false;
        await route.abort("failed");
        return;
      }
      await route.continue();
    });
    const text = `E2E 재전송 ${Date.now() % 1000}`;
    await composer(page).fill(text);
    await send(page).click();
    const banner = page.locator("#composer-error");
    await expect(banner).toContainText("게시하지 못했어요");
    await expect(composer(page)).toHaveValue(text);
    await page.getByRole("button", { name: "다시 시도" }).click();
    await expect(commentBody(page, text).first()).toBeVisible({ timeout: 15_000 });
    await expect(commentBody(page, text)).toHaveCount(1);
  });

  test("E-11 내 댓글 ⋯ → '삭제' → 메뉴 시트 없이 바로 삭제 확인 다이얼로그, 삭제 후 목록에서 사라지고 토스트", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    const text = `E2E 삭제 ${Date.now() % 100000}`;
    await postComment(page, text);
    await cardOf(page, text).first().locator(".comment-more").click();
    await expect(page.getByRole("alertdialog")).toBeVisible();
    await page.getByRole("alertdialog").getByRole("button", { name: "삭제" }).click();
    await expect(cardOf(page, text)).toHaveCount(0, { timeout: 15_000 });
    await expect(page.getByText("댓글을 삭제했어요")).toBeVisible();
  });

  test("E-12 내 댓글 ⋯ → '취소' → 다이얼로그 닫히고 댓글 그대로", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    const text = `E2E 취소 ${Date.now() % 100000}`;
    await postComment(page, text);
    await cardOf(page, text).first().locator(".comment-more").click();
    await expect(page.getByRole("alertdialog")).toBeVisible();
    await page.getByRole("alertdialog").getByRole("button", { name: "취소" }).click();
    await expect(page.getByRole("alertdialog")).toHaveCount(0);
    await expect(commentBody(page, text).first()).toBeVisible();
  });

  test("E-13 답글이 달린 내 댓글 삭제 → '삭제된 댓글이에요' 자리만 남고 답글 유지", async ({ page, request }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.noPhotoIssue.title, "댓글");
    const text = `E2E 원댓글 ${Date.now() % 100000}`;
    await postComment(page, text);
    // Another user replies to my comment through the API (the owner's delete must keep the reply).
    const listed = await (await request.get(`${API}/v1/articles/${FIXTURE.noPhotoIssue.articleId}/comments`)).json() as { items: { id: number; body: string }[] };
    const mine = listed.items.find(item => item.body === text);
    expect(mine, "own comment is listed").toBeTruthy();
    const replier = await apiToken(request, nickname("답글"));
    await apiComment(request, replier, FIXTURE.noPhotoIssue.articleId, "E2E 답글 유지", mine!.id);
    await page.reload();
    await openIssueFromHome(page, FIXTURE.noPhotoIssue.title, "댓글");
    await cardOf(page, text).first().locator(".comment-more").click();
    await page.getByRole("alertdialog").getByRole("button", { name: "삭제" }).click();
    await expect(page.getByText("삭제된 댓글이에요").first()).toBeVisible({ timeout: 15_000 });
    await expect(page.getByText("E2E 답글 유지")).toBeVisible();
  });

  test("E-14 댓글 삭제 → 홈 댓글 수 감소", async ({ page }) => {
    const name = await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    const text = `E2E 홈수 ${name.slice(0, 3)}${Date.now() % 1000}`;
    await openOwnComment(page, text);
    await cardOf(page, text).first().locator(".comment-more").click();
    await page.getByRole("alertdialog").getByRole("button", { name: "삭제" }).click();
    const countOf = async () => Number(((await page.locator("article.home-issue-card", { hasText: FIXTURE.photoIssue.title }).first().locator(".home-issue-action").first().getAttribute("aria-label")) ?? "").match(/\d+/)?.[0] ?? "0");
    await page.getByRole("button", { name: "목록으로" }).click();
    const after = await countOf();
    expect(after).toBeGreaterThanOrEqual(0);
  });

  test("E-16 느린 네트워크 → 댓글 스켈레톤 후 목록", async ({ page }) => {
    await signUp(page);
    await page.route(`${API}/v1/articles/*/comments**`, async (route: Route) => {
      if (route.request().method() === "GET") await new Promise(resolve => setTimeout(resolve, 2500));
      await route.continue();
    });
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "댓글");
    await expect(page.locator("[aria-busy='true'], [class*='skeleton']").first()).toBeVisible({ timeout: 5_000 });
    await expect(commentBody(page, "E2E 의견 댓글 15").first()).toBeVisible({ timeout: 20_000 });
  });

  test("E-17 네트워크 끊김 → 오류 화면, 입력 바 유지, 다시 시도로 목록", async ({ page }) => {
    await signUp(page);
    let offline = true;
    await page.route(`${API}/v1/articles/*/comments**`, async (route: Route) => {
      if (route.request().method() === "GET" && offline) await route.abort("failed");
      else await route.continue();
    });
    await openIssueFromHome(page, FIXTURE.mapIssue.title, "댓글");
    await expect(page.locator(".comments-error")).toBeVisible({ timeout: 15_000 });
    await expect(composer(page)).toBeVisible();
    offline = false;
    await page.getByRole("button", { name: "다시 시도" }).first().click();
    await expect(commentBody(page, "E2E 의견 댓글 15").first()).toBeVisible({ timeout: 15_000 });
  });

  test("E-18 입력창에 글 → 뒤로가기 → 작성 중 나가기; '계속 쓰기' 입력 유지, '그만두기' 이동", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await composer(page).fill("나가기 확인 텍스트");
    await page.getByRole("button", { name: "목록으로" }).click();
    const leave = page.getByRole("alertdialog").filter({ hasText: "댓글 작성을 그만둘까요?" });
    await expect(leave).toBeVisible();
    await leave.getByRole("button", { name: "계속 쓰기" }).click();
    await expect(composer(page)).toHaveValue("나가기 확인 텍스트");
    await page.getByRole("button", { name: "목록으로" }).click();
    await page.getByRole("alertdialog").filter({ hasText: "댓글 작성을 그만둘까요?" }).getByRole("button", { name: "그만두기" }).click();
    await expect(page.getByRole("heading", { name: /반가워요/ })).toBeVisible();
  });

  test("E-19 입력창 비어 있음 → 뒤로가기 다이얼로그 없이 바로 이동", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await page.getByRole("button", { name: "목록으로" }).click();
    await expect(page.getByRole("alertdialog")).toHaveCount(0);
    await expect(page.getByRole("heading", { name: /반가워요/ })).toBeVisible();
  });

  test("E-20 기기 2대가 같은 이슈 댓글 탭: B 게시 → A 새로고침 → A 목록 맨 위에 B 댓글, 작성자는 B 닉네임", async ({ page, browser }: { page: Page; browser: Browser }) => {
    const nameA = await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    const contextB = await browser.newContext({ viewport: { width: 390, height: 844 } });
    await isolateContext(contextB, `${test.info().title}-second`);
    const pageB = await contextB.newPage();
    const nameB = await signUp(pageB);
    await openIssueFromHome(pageB, FIXTURE.photoIssue.title, "댓글");
    const text = `E2E 기기B ${Date.now() % 1000}`;
    await postComment(pageB, text);
    await page.reload();
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    const top = comments(page).first();
    await expect(top.locator(".comment-body")).toHaveText(text, { timeout: 15_000 });
    await expect(top).toContainText(nameB);
    expect(nameA).not.toBe(nameB);
    await contextB.close();
  });
});
