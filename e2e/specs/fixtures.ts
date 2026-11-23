import { test as base, expect, type BrowserContext } from "@playwright/test";

// The local API limits registrations per client address (15 per 15 minutes, keyed by
// CF-Connecting-IP). Every browser context gets its own address so the suite is not throttled
// by its own signups. Production behavior is untouched; this only changes the test client.
function clientAddress(seed: string): string {
  let hash = 2166136261;
  for (const char of seed) hash = Math.imul(hash ^ char.charCodeAt(0), 16777619) >>> 0;
  return `10.${(hash >>> 16) & 255}.${(hash >>> 8) & 255}.${hash & 255}`;
}

// Added at the network layer after the browser's CORS check, so the API's CORS policy is unchanged.
export async function isolateContext(context: BrowserContext, seed: string): Promise<void> {
  const address = clientAddress(seed);
  await context.route("http://127.0.0.1:8787/**", route =>
    route.continue({ headers: { ...route.request().headers(), "CF-Connecting-IP": address } }),
  );
}

export const test = base.extend({
  page: async ({ page }, use, testInfo) => {
    await isolateContext(page.context(), testInfo.title + testInfo.retry);
    await use(page);
  },
});

export { expect };
