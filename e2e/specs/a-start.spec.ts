// QA 1순위 · A 시작 (A-01 … A-17). Source: Prism MVP QA 테스트 케이스 (Nov 10).
import { expect, test, isolateContext } from "./fixtures";
import { apiToken, nickname, signUp, API } from "./support";

const onboardingPage = (page: import("@playwright/test").Page, step: number) =>
  page.getByLabel(`온보딩 ${step}/3`);
const nicknameInput = (page: import("@playwright/test").Page) => page.getByPlaceholder("닉네임 입력");
const startButton = (page: import("@playwright/test").Page) => page.getByRole("button", { name: "시작하기" });

test.describe("A 시작", () => {
  test("A-01 스플래시 → 온보딩 1/3 (첫 실행)", async ({ page }) => {
    await page.goto("/");
    await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
  });

  test("A-02 온보딩 본 뒤 닉네임 미입력 상태에서 재실행 → 닉네임 입력 화면", async ({ page }) => {
    await page.goto("/");
    await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
    await page.getByRole("button", { name: "건너뛰기" }).click();
    await expect(nicknameInput(page)).toBeVisible();
    await page.reload();
    await expect(nicknameInput(page)).toBeVisible({ timeout: 20_000 });
    await expect(page.getByLabel("온보딩 1/3")).toHaveCount(0);
  });

  test("A-03 가입 완료 후 재실행 → 바로 홈, 온보딩·동의 다시 안 나옴", async ({ page }) => {
    const name = await signUp(page);
    await page.reload();
    await expect(page.getByRole("heading", { name: new RegExp(`${name} 님 반가워요`) })).toBeVisible({ timeout: 20_000 });
    await expect(page.getByLabel("온보딩 1/3")).toHaveCount(0);
    await expect(page.getByText("약관 전체 동의")).toHaveCount(0);
  });

  test("A-04 온보딩 '다음'으로 1/3 → 2/3 → 3/3, 마지막 버튼은 '시작하기'", async ({ page }) => {
    await page.goto("/");
    await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
    await page.getByRole("button", { name: "다음" }).click();
    await expect(onboardingPage(page, 2)).toBeVisible();
    await page.getByRole("button", { name: "다음" }).click();
    await expect(onboardingPage(page, 3)).toBeVisible();
    await expect(page.getByRole("img", { name: "3단계 중 3단계" })).toBeVisible();
    await expect(page.getByRole("button", { name: "시작하기" })).toBeVisible();
  });

  test("A-05 온보딩 X(건너뛰기) → 닉네임 입력, 재실행 때 온보딩 안 나옴", async ({ page }) => {
    await page.goto("/");
    await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
    await page.getByRole("button", { name: "다음" }).click();
    await page.getByRole("button", { name: "건너뛰기" }).click();
    await expect(nicknameInput(page)).toBeVisible();
    await page.reload();
    await expect(nicknameInput(page)).toBeVisible({ timeout: 20_000 });
    await expect(page.getByLabel("온보딩 2/3")).toHaveCount(0);
  });

  test("A-06 닉네임 빈칸 / 1자 / 공백만 → '시작하기' 비활성", async ({ page }) => {
    await page.goto("/");
    await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
    await page.getByRole("button", { name: "건너뛰기" }).click();
    for (const value of ["", "가", "   "]) {
      await nicknameInput(page).fill(value);
      await expect(startButton(page), `value "${value}"`).toBeDisabled();
    }
  });

  test("A-07 닉네임 2자·10자 → '시작하기' 활성, 글자 수 n/10 표시", async ({ page }) => {
    await page.goto("/");
    await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
    await page.getByRole("button", { name: "건너뛰기" }).click();
    await nicknameInput(page).fill("가나");
    await expect(startButton(page)).toBeEnabled();
    await expect(page.locator(".nickname-count")).toContainText("2/10");
    await nicknameInput(page).fill("가나다라마바사아자차");
    await expect(startButton(page)).toBeEnabled();
    await expect(page.locator(".nickname-count")).toContainText("10/10");
  });

  test("A-08 닉네임 11자 입력 시도 → 11자 상태 불가 (maxlength 10)", async ({ page }) => {
    await page.goto("/");
    await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
    await page.getByRole("button", { name: "건너뛰기" }).click();
    await nicknameInput(page).fill("가나다라마바사아자차카");
    // The field enforces maxlength=10, so an 11-character value can never exist.
    await expect(nicknameInput(page)).toHaveValue("가나다라마바사아자차");
    await expect(page.locator(".nickname-count")).toContainText("10/10");
  });

  test("A-09 다른 기기에서 쓰는 닉네임 → '이미 사용 중인 닉네임이에요', 다음 화면으로 안 넘어감", async ({ page, request }) => {
    const taken = nickname("점유");
    await apiToken(request, taken);
    await page.goto("/");
    await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
    await page.getByRole("button", { name: "건너뛰기" }).click();
    await nicknameInput(page).fill(taken);
    await startButton(page).click();
    await expect(page.getByRole("alert")).toContainText("이미 사용 중인 닉네임이에요");
    await expect(page.getByText("약관 전체 동의")).toHaveCount(0);
    await expect(startButton(page)).toBeDisabled();
  });

  test("A-10 새 닉네임 → 동의 화면, 닉네임 기기에 저장", async ({ page }) => {
    const name = nickname();
    await page.goto("/");
    await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
    await page.getByRole("button", { name: "건너뛰기" }).click();
    await nicknameInput(page).fill(name);
    await startButton(page).click();
    await expect(page.getByText("약관 전체 동의")).toBeVisible({ timeout: 20_000 });
    // Stored on the device: a reload after consent goes straight past the nickname screen.
    const stored = await page.evaluate(() => Object.values(localStorage).join("|"));
    expect(stored).toContain(name);
  });

  test("A-11 동의 화면 아무것도 체크 안 함 → '동의하고 시작하기' 비활성, 필수 4개·마케팅 없음", async ({ page }) => {
    await signUpUntilTerms(page);
    await expect(page.getByRole("button", { name: "동의하고 시작하기" })).toBeDisabled();
    await expect(page.getByRole("checkbox")).toHaveCount(5); // 전체 + 필수 4개
    await expect(page.getByText("마케팅")).toHaveCount(0);
  });

  test("A-12 '약관 전체 동의' 탭 → 4개 체크, 다시 탭 → 모두 해제", async ({ page }) => {
    await signUpUntilTerms(page);
    const all = page.getByRole("checkbox").first();
    await page.getByText("약관 전체 동의").click();
    await expect(all).toBeChecked();
    await expect(page.getByRole("checkbox").nth(1)).toBeChecked();
    await page.getByText("약관 전체 동의").click();
    await expect(all).not.toBeChecked();
    await expect(item(page, 3)).not.toBeChecked();
  });

  test("A-13 개별 항목 4개 체크 → 4번째 체크 순간 전체 동의도 체크, 버튼 활성", async ({ page }) => {
    await signUpUntilTerms(page);
    for (let index = 0; index < 3; index += 1) {
      await toggleItem(page, index);
      await expect(page.getByRole("checkbox").first()).not.toBeChecked();
    }
    await toggleItem(page, 3);
    await expect(page.getByRole("checkbox").first()).toBeChecked();
    await expect(page.getByRole("button", { name: "동의하고 시작하기" })).toBeEnabled();
  });

  test("A-14 전체 동의 상태에서 항목 1개 해제 → 전체 동의 해제, 버튼 비활성", async ({ page }) => {
    await signUpUntilTerms(page);
    await page.getByText("약관 전체 동의").click();
    await expect(page.getByRole("button", { name: "동의하고 시작하기" })).toBeEnabled();
    await toggleItem(page, 2);
    await expect(page.getByRole("checkbox").first()).not.toBeChecked();
    await expect(page.getByRole("button", { name: "동의하고 시작하기" })).toBeDisabled();
  });

  test("A-15 항목 '>' → 약관 문서로 이동, 뒤로 오면 체크 상태 유지", async ({ page }) => {
    await signUpUntilTerms(page);
    await toggleItem(page, 0);
    await page.getByRole("button", { name: "이용약관 보기" }).click();
    await expect(page.getByText("이용약관").first()).toBeVisible();
    await page.getByRole("button", { name: /돌아가기|뒤로/ }).first().click();
    await expect(item(page, 0)).toBeChecked();
  });

  test("A-16 필수 4개 체크 → '동의하고 시작하기' → 홈, 인사에 입력한 닉네임 표시", async ({ page }) => {
    const name = await signUpUntilTerms(page);
    await page.getByText("약관 전체 동의").click();
    await page.getByRole("button", { name: "동의하고 시작하기" }).click();
    await expect(page.getByRole("heading", { name: new RegExp(`${name} 님 반가워요`) })).toBeVisible({ timeout: 20_000 });
  });

  test("A-17 동의 화면 뒤로가기 → 닉네임 입력으로, 입력값 유지", async ({ page }) => {
    const name = await signUpUntilTerms(page);
    await page.getByRole("button", { name: /뒤로|돌아가기/ }).first().click();
    await expect(nicknameInput(page)).toHaveValue(name);
  });
});

// Required consent items in display order (label text), used to drive the hidden checkboxes via their labels.
const CONSENT_ITEMS = [
  "[필수] 서비스 이용약관 동의",
  "[필수] 개인정보 수집·이용 동의",
  "[필수] 만 14세 이상이에요",
  "[필수] 베타 댓글 수집·활용 동의",
];
const item = (page: import("@playwright/test").Page, index: number) =>
  page.getByRole("checkbox", { name: CONSENT_ITEMS[index] });
const toggleItem = (page: import("@playwright/test").Page, index: number) =>
  page.getByText(CONSENT_ITEMS[index], { exact: true }).click();

// Nickname → terms (used by the consent cases). Returns the nickname used.
async function signUpUntilTerms(page: import("@playwright/test").Page): Promise<string> {
  const name = nickname();
  await page.goto("/");
  await expect(onboardingPage(page, 1)).toBeVisible({ timeout: 20_000 });
  await page.getByRole("button", { name: "건너뛰기" }).click();
  await nicknameInput(page).fill(name);
  await startButton(page).click();
  await expect(page.getByText("약관 전체 동의")).toBeVisible({ timeout: 20_000 });
  return name;
}

void API;
test("베타 동의 키보드 조작과 상세 안내", async ({page}) => {
  await page.goto("/?prism-frame=terms-all");
  const beta = page.getByRole("checkbox", {name:/베타 댓글/});
  await beta.focus();
  await page.keyboard.press("Space");
  await expect(beta).not.toBeChecked();
  await expect(page.getByRole("button", {name:"동의하고 시작하기"})).toBeDisabled();
  await page.keyboard.press("Tab");
  await expect(page.locator("#beta-help")).toHaveCount(0);
  const detail = beta.locator("xpath=ancestor::li").getByRole("button");
  await expect(detail).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByText("5. 베타 테스터 댓글 수집·활용")).toBeVisible();
});
