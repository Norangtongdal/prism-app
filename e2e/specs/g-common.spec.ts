// QA 1순위 · G 설정·공통 (G-01 … G-09). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import type { Page } from "@playwright/test";
import { expect, test, isolateContext } from "./fixtures";
import { FIXTURE, openIssueFromHome, signUp } from "./support";

const settingsNav = (page: Page) => page.locator(".home-nav-item", { hasText: "설정" });

async function openSettings(page: Page) {
  await settingsNav(page).click();
  await expect(page.getByRole("heading", { name: "설정" })).toBeVisible();
}

test.describe("G 설정·공통", () => {
  test("G-01 설정: 프로필·약관·문의하기·버전 정보 행, 공지사항 행 추가", async ({ page }) => {
    // Adjusted per DEC-261124-settings-notices-row-b3e9 (공지사항 is the decided fifth row) and
    // DEC-261124-kept-excluded-features-c4f1 (관심 분야·추천 설정·차단 목록 kept). Original TC expected four rows only.
    await signUp(page);
    await openSettings(page);
    await expect(page.locator(".settings-profile")).toBeVisible();
    await expect(page.locator(".settings-list")).toContainText("약관·정책");
    await expect(page.locator(".settings-list")).toContainText("문의하기 (카카오톡 채널)");
    await expect(page.locator(".settings-list")).toContainText("버전 정보");
    await expect(page.locator(".settings-list")).toContainText("공지사항");
  });

  test("G-02 '약관·정책' → 이용약관·개인정보 처리방침·오픈소스 라이선스, 같은 틀(시행일+조항)", async ({ page }) => {
    await signUp(page);
    await openSettings(page);
    await page.getByRole("button", { name: "약관·정책" }).click();
    for (const title of ["이용약관", "개인정보 처리방침", "오픈소스 라이선스"]) {
      await expect(page.getByRole("button", { name: new RegExp(title) }).or(page.getByText(title, { exact: true })).first()).toBeVisible();
    }
    await page.getByRole("button", { name: "이용약관" }).first().click();
    await expect(page.getByText("시행").first()).toBeVisible();
  });

  test("G-03 미확정 문의·삭제 요청 수단은 비활성이고 일정도 미정", async ({ page }) => {
    await signUp(page);
    await openSettings(page);
    await expect(page.getByRole("button", { name: /문의하기/ })).toBeDisabled();
    await expect(page.getByText("준비 중이에요", {exact:true})).toBeVisible();
  });

  test("G-04 버전 정보: 현재 버전 번호 + 최신 여부 표시", async ({ page }) => {
    await signUp(page);
    await openSettings(page);
    const row = page.getByText("버전 정보").locator("xpath=ancestor::*[self::button or self::li][1]");
    await expect(row).toContainText(/\d+\.\d+\.\d+/);
    await expect(row).toContainText(/최신 버전이에요|업데이트가 있어요/);
  });

  test("G-05 설정 프로필 줄 탭 → 닉네임 수정 시트 (3순위 8-6 · K-07)", async ({ page }) => {
    // Adjusted per DEC-261119-mvp-tier2-4-7c2e: 닉네임 수정 ships as 3순위 (8-6). Original 1순위 TC expected no action on tap;
    // adjusted: the tap opens the nickname sheet.
    await signUp(page);
    await openSettings(page);
    await page.locator(".settings-profile").click();
    await expect(page.getByRole("textbox", { name: "공개 닉네임" })).toBeVisible();
  });

  test("G-06 댓글 게시·삭제 토스트: 잠깐 표시 후 사라지고 입력 바를 가리지 않음", async ({ page }) => {
    await signUp(page);
    await openIssueFromHome(page, FIXTURE.photoIssue.title, "댓글");
    await page.locator("#composer-textarea").fill(`G06 토스트 ${Date.now() % 1000}`);
    await page.getByRole("button", { name: "댓글 등록" }).click();
    const toast = page.getByText("의견을 남겼어요");
    await expect(toast).toBeVisible();
    await expect(toast).toBeHidden({ timeout: 6_000 });
    await expect(page.locator("#composer-textarea")).toBeVisible();
  });

  test("G-07 앱 백그라운드 → 복귀: 보던 화면·탭·스크롤 유지", async () => {
    test.fixme(true, "Native lifecycle (iOS background/foreground) cannot be reproduced in the browser; verify on a device.");
  });

  test("G-08 앱 완전 종료 후 재실행: 스플래시 → 홈, 닉네임 유지", async ({ page }) => {
    const name = await signUp(page);
    await page.reload();
    await expect(page.getByRole("heading", { name: new RegExp(`${name} 님 반가워요`) })).toBeVisible({ timeout: 20_000 });
  });

  test("G-09 시스템 글자 크기 최대: 글자 잘림·겹침 없이 읽힘", async () => {
    test.fixme(true, "Needs the OS Dynamic Type setting (iOS); browser zoom is not equivalent. Verify on a device.");
  });
});
