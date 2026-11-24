// 생각 기록 수정 (T-01 … T-05). v2 records use the v2 editor and the complete v2 PATCH payload; v1 records keep
// the legacy editor. The activity tab has no release entry point yet, so these cases open the debug frames
// (`thought-v2-read`, `thought-v2-edit`, `thought-edit`) and intercept PATCH. T-05 checks the API contract directly.
// Source: DEC-261124-thought-v2-edit-7d1b.
import type { Page, Route } from "@playwright/test";
import { expect, test } from "./fixtures";
import { API, apiToken, nickname, signUp } from "./support";

const V2_ID = 2202;
const V1_ID = 2201;

// Shape of a v2 record as the API returns it (fields the app deserializes).
function v2Record(draft: string, step1 = "생활 방식 변화", step2Text = "v2 이유 샘플") {
  return {
    id: V2_ID, issue_id: 91201, article_id: null, q1: null, q2_text: step2Text, q3: null,
    body: draft, created_at: 1_792_316_400, updated_at: 1_792_316_500, title: "사진 있는 이슈",
    q1_options: [], q3_options: [], is_private: true,
    thought_v2: {
      answers: {
        step1: { kind: "choice", value: step1 },
        step2: { keywords: ["기준"], text: step2Text, clue: null },
        step3: { keywords: ["설명"], text: "v2 근거 샘플" },
      },
      draft,
    },
  };
}

async function openFrame(page: Page, frame: string) {
  await signUp(page);
  await page.goto(`/?prism-frame=${frame}`);
}

test.describe("T 생각 기록 수정", () => {
  test("T-01 v2 기록 보기: 쟁점·생각 확장·입장 구체화·정리 초안 순서, 수정하기 버튼", async ({ page }) => {
    await openFrame(page, "thought-v2-read");
    await expect(page.getByRole("heading", { name: "1 쟁점" })).toBeVisible({ timeout: 15_000 });
    await expect(page.getByRole("heading", { name: "2 생각 확장" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "3 입장 구체화" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "정리 초안" })).toBeVisible();
    await expect(page.getByText("수정 전 정리 초안이에요.")).toBeVisible();
    await expect(page.getByRole("button", { name: "수정하기" })).toBeVisible();
  });

  test("T-02 v2 수정 저장: 완전한 v2 payload만 PATCH(legacy 키 없음), 바뀐 필드가 반영됨", async ({ page }) => {
    // Adjusted per DEC-261124-thought-v2-edit-7d1b: the v2 editor replaces the legacy editor for v2 records.
    await openFrame(page, "thought-v2-edit");
    await expect(page.getByRole("button", { name: "비용 부담", exact: true })).toBeVisible({ timeout: 15_000 });
    let patched: Record<string, unknown> | null = null;
    await page.route(`**/v1/me/thoughts/${V2_ID}`, async (route: Route) => {
      if (route.request().method() !== "PATCH") return route.continue();
      patched = route.request().postDataJSON();
      const draft = (patched as { thought_v2: { draft: string } }).thought_v2.draft;
      await route.fulfill({ status: 200, json: v2Record(draft, "비용 부담", "T02 수정 이유") });
    });
    await page.getByRole("button", { name: "비용 부담", exact: true }).click();
    await page.locator("textarea").nth(0).fill("T02 수정 이유");
    await page.getByRole("button", { name: "저장", exact: true }).click();
    await expect(page.getByText("생각 기록을 저장했어요")).toBeVisible({ timeout: 10_000 });
    expect(patched).not.toBeNull();
    const body = patched as unknown as Record<string, unknown>;
    expect(Object.keys(body).sort()).toEqual(["issue_id", "thought_v2"]);
    const v2 = body.thought_v2 as { answers: { step1: { value: string }; step2: { text: string; keywords: string[]; clue: unknown }; step3: { keywords: string[] } }; draft: string };
    expect(v2.answers.step1.value).toBe("비용 부담");
    expect(v2.answers.step2.text).toBe("T02 수정 이유");
    expect(v2.answers.step2.keywords).toEqual(["기준"]);
    expect(v2.answers.step3.keywords).toEqual(["설명"]);
    expect(v2.draft).toBe("수정 전 정리 초안이에요.");
  });

  test("T-03 v2 수정 중 초안을 비우면 저장하지 않고 안내", async ({ page }) => {
    await openFrame(page, "thought-v2-edit");
    await expect(page.getByRole("button", { name: "저장", exact: true })).toBeVisible({ timeout: 15_000 });
    let patchCount = 0;
    await page.route(`**/v1/me/thoughts/${V2_ID}`, async (route: Route) => {
      if (route.request().method() === "PATCH") patchCount += 1;
      await route.continue();
    });
    await page.locator("textarea").nth(2).fill("   ");
    await expect(page.locator("textarea").nth(2)).toHaveValue("   ");
    await page.getByRole("button", { name: "저장", exact: true }).click();
    await expect(page.getByText("정리 초안을 입력해 주세요.")).toBeVisible();
    expect(patchCount).toBe(0);
  });

  test("T-04 v1 기록 수정은 예전 편집기 그대로: legacy 키(q1·q2_text·q3)로 PATCH, thought_v2 없음", async ({ page }) => {
    // Unchanged per DEC-261124-thought-v2-edit-7d1b: legacy v1 records keep the existing editor and payload.
    await openFrame(page, "thought-edit");
    await expect(page.getByRole("button", { name: "저장", exact: true })).toBeVisible({ timeout: 15_000 });
    let patched: Record<string, unknown> | null = null;
    await page.route(`**/v1/me/thoughts/${V1_ID}`, async (route: Route) => {
      if (route.request().method() !== "PATCH") return route.continue();
      patched = route.request().postDataJSON();
      await route.fulfill({
        status: 200,
        json: { id: V1_ID, issue_id: 90, article_id: 901, q1: null, q2_text: "v1 수정", q3: null, body: "v1 수정", created_at: 1, updated_at: 2, title: "주말 도심 차량 통행 제한 검토", q1_options: [], q3_options: [], is_private: true, thought_v2: null },
      });
    });
    await page.getByRole("button", { name: "저장", exact: true }).click();
    await expect(page.getByText("생각 기록을 저장했어요")).toBeVisible({ timeout: 10_000 });
    expect(patched).not.toBeNull();
    const body = patched as unknown as Record<string, unknown>;
    expect(Object.keys(body).sort()).toEqual(["issue_id", "q1", "q2_text", "q3"]);
    expect(body).not.toHaveProperty("thought_v2");
  });

  test("T-05 API 계약: v2 PATCH → 200(thought_v2·body 갱신), 같은 기록에 legacy PATCH → 400 invalid_input", async ({ request }) => {
    const token = await apiToken(request, nickname("수정"));
    const answers = {
      step1: { kind: "choice", value: "생활 방식 변화" },
      step2: { keywords: ["기준"], text: "처음 이유", clue: null },
      step3: { keywords: ["설명"], text: "처음 근거" },
    };
    const created = await request.post(`${API}/v1/me/thoughts`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { issue_id: 91201, thought_v2: { answers, draft: "처음 초안이에요." } },
    });
    expect(created.status()).toBe(201);
    const id = ((await created.json()) as { id: number }).id;

    const edited = await request.patch(`${API}/v1/me/thoughts/${id}`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { issue_id: 91201, thought_v2: { answers: { ...answers, step1: { kind: "custom", value: "주차 공간" } }, draft: "수정한 초안이에요." } },
    });
    expect(edited.status()).toBe(200);
    const updated = (await edited.json()) as { body: string; thought_v2: { draft: string; answers: { step1: { value: string } } } };
    expect(updated.body).toBe("수정한 초안이에요.");
    expect(updated.thought_v2.draft).toBe("수정한 초안이에요.");
    expect(updated.thought_v2.answers.step1.value).toBe("주차 공간");

    const legacy = await request.patch(`${API}/v1/me/thoughts/${id}`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { issue_id: 91201, q1: { kind: "choice", value: "아직 모르겠어요" }, q2_text: "legacy", q3: { kind: "choice", value: "아직 모르겠어요" } },
    });
    expect(legacy.status()).toBe(400);
    expect(await legacy.json()).toEqual({ error: "invalid_input" });
  });
});
