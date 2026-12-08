import { expect, type APIRequestContext, type Page } from "@playwright/test";

// Local E2E API (prism-api `npm run e2e:serve`). Never production.
export const API = "http://127.0.0.1:8787";

// Seeded fixtures (prism-api scripts/e2e-seed.sql). Issue ids are the app's issue ids.
export const FIXTURE = {
  photoIssue: { id: 91201, title: "사진 있는 이슈", articleId: 91101 },
  noPhotoIssue: { id: 91202, title: "사진 없는 이슈", articleId: 91102 },
  noSummaryIssue: { id: 91203, title: "관점 요약 없는 이슈", articleId: 91103 },
  zeroCommentIssue: { id: 91204, title: "댓글 0개 이슈", articleId: 91105 },
  mapIssue: { id: 91205, title: "댓글 15개 이상 의견 지도 이슈", articleId: 91104 },
} as const;

let sequence = 0;

// Nicknames are 2–10 characters and unique per run (the API enforces uniqueness).
export function nickname(prefix = "테"): string {
  // Random suffix: parallel workers can produce the same timestamp, so a counter alone is not unique.
  const random = Math.random().toString(36).slice(2, 7);
  return `${prefix}${random}`.slice(0, 10);
}

// Each test gets its own device id (a fresh browser context), so accounts never collide.
export function deviceId(): string {
  return `e2e-${Date.now().toString(36)}-${(sequence++).toString(36)}-${Math.random().toString(36).slice(2, 8)}`.padEnd(16, "0");
}

// Complete the first-run flow through the real UI: splash → onboarding (skipped) →
// nickname → terms → home. Returns the nickname used.
export async function signUp(page: Page, name = nickname()): Promise<string> {
  await page.goto("/");
  await expect(page.getByLabel("온보딩 1/3")).toBeVisible({ timeout: 20_000 });
  await page.getByRole("button", { name: "건너뛰기" }).click();
  await page.getByPlaceholder("닉네임 입력").fill(name);
  await page.getByRole("button", { name: "시작하기" }).click();
  await page.getByText("약관 전체 동의").click();
  await page.getByRole("button", { name: "동의하고 시작하기" }).click();
  await expect(page.getByRole("heading", { name: /님 반가워요/ })).toBeVisible({ timeout: 20_000 });
  return name;
}

// Open a seeded issue from the home feed; `tab` picks the detail tab.
export async function openIssueFromHome(page: Page, title: string, tab: "브리핑" | "댓글" | "의견 지도" = "브리핑") {
  await expect(page.getByRole("heading", { name: /님 반가워요/ })).toBeVisible({ timeout: 20_000 });
  // Open the card whose title matches (the card's open button carries the title text).
  await page.locator("article.home-issue-card", { hasText: title }).first().locator(".home-issue-open").click();
  await page.getByRole("navigation", { name: "이슈 메뉴" }).getByRole("button", { name: tab }).click();
}

// Server-side fixture helpers (data-only setup; the UI is still what is under test).
export async function apiToken(request: APIRequestContext, nick: string, device = deviceId()): Promise<string> {
  // Each seeding call gets its own client address: the API limits registrations per address.
  const address = `10.${Math.floor(Math.random() * 255)}.${Math.floor(Math.random() * 255)}.${Math.floor(Math.random() * 254) + 1}`;
  const response = await request.post(`${API}/v1/auth/anonymous`, {
    headers: { "CF-Connecting-IP": address },
    data: { device_id: device, nickname: nick },
  });
  expect(response.status(), `anonymous signup ${nick}`).toBe(200);
  return ((await response.json()) as { token: string }).token;
}

export async function apiComment(request: APIRequestContext, token: string, articleId: number, body: string, parentId?: number) {
  const response = await request.post(`${API}/v1/articles/${articleId}/comments`, {
    headers: { Authorization: `Bearer ${token}` },
    data: parentId ? { body, parent_id: parentId } : { body },
  });
  expect(response.status(), `seed comment: ${body}`).toBeLessThan(300);
  return response.json();
}

// 내 생각 정리 v2 (DEC-261124-thought-v2-3f8a): drive the adaptive sheet from step 1 to the completion step.
// Options come from the seeded issue 91201 `thought_start` and the E2E mock's deterministic step 2/3 output.
// The completion step renders at once and the AI draft replaces the skeleton form when `thought-draft`
// answers (DEC-261208-ai-draft-refine), so this stops at the shared `.thought-own-field` textarea.
export async function thoughtToComplete(page: Page, text = "E2E 이유 입력") {
  const sheet = page.getByRole("dialog", { name: "내 생각 정리" });
  await sheet.getByRole("button", { name: "생활 방식 변화", exact: true }).click();
  await sheet.getByRole("button", { name: "다음", exact: true }).click();
  await expect(sheet.getByRole("button", { name: "영향받는 사람", exact: true })).toBeVisible({ timeout: 15_000 });
  await sheet.getByRole("button", { name: "영향받는 사람", exact: true }).click();
  await sheet.locator("textarea").fill(text);
  await sheet.getByRole("button", { name: "다음", exact: true }).click();
  await expect(sheet.getByRole("button", { name: "필요한 기준", exact: true })).toBeVisible({ timeout: 15_000 });
  await sheet.getByRole("button", { name: "필요한 기준", exact: true }).click();
  await sheet.getByRole("button", { name: "정리 보기", exact: true }).click();
  const draft = sheet.locator(".thought-own-field textarea");
  await expect(draft).toBeVisible({ timeout: 15_000 });
  return draft;
}

// The AI draft replaced the skeleton form: the hint switches to the AI copy and the textarea holds it.
// A test that fails `thought-draft` on purpose must not call this.
export async function aiDraftReady(page: Page) {
  const sheet = page.getByRole("dialog", { name: "내 생각 정리" });
  await expect(sheet.getByText("AI가 고른 답으로 초안을 썼어요", { exact: false })).toBeVisible({ timeout: 15_000 });
  const draft = sheet.locator(".thought-own-field textarea");
  await expect(draft).not.toHaveValue("");
  return draft;
}
