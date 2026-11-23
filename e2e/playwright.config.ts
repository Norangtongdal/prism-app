import { defineConfig, devices } from "@playwright/test";
import { fileURLToPath } from "node:url";

// The prism-api checkout that serves the local E2E API (branch feat/spec-nickname-e2e).
const apiDir = process.env.PRISM_API_DIR ?? fileURLToPath(new URL("../../prism-api", import.meta.url));
const appDir = fileURLToPath(new URL("..", import.meta.url));
const APP_URL = "http://localhost:1420";
const API_URL = "http://127.0.0.1:8787";

export default defineConfig({
  testDir: "./specs",
  // Each test creates its own device, nickname, and comments, so tests are independent and run in parallel.
  workers: 4,
  fullyParallel: true,
  retries: 0,
  timeout: 60_000,
  expect: { timeout: 10_000 },
  reporter: [["list"], ["json", { outputFile: "test-results/results.json" }]],
  use: {
    actionTimeout: 10_000,
    navigationTimeout: 20_000,
    baseURL: APP_URL,
    viewport: { width: 390, height: 844 },
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
  },
  projects: [{ name: "mobile-web", use: { ...devices["Desktop Chrome"], viewport: { width: 390, height: 844 }, hasTouch: true } }],
  webServer: [
    {
      // Local D1 + seed + loopback mock OpenRouter + wrangler dev on :8787.
      command: "npm run e2e:serve",
      cwd: apiDir,
      url: `${API_URL}/health`,
      reuseExistingServer: true,
      timeout: 240_000,
      stdout: "ignore",
      stderr: "pipe",
    },
    {
      // Web build. PRISM_API_URL is compile-time; production config is not changed.
      // Ignore this e2e folder (its node_modules/test-results churn would rebuild the app) and disable live reload.
      command: "trunk serve --port 1420 --address 127.0.0.1 --open false --ignore e2e --no-autoreload",
      cwd: appDir,
      env: { ...process.env, PRISM_API_URL: API_URL },
      url: APP_URL,
      reuseExistingServer: true,
      timeout: 900_000,
      stdout: "ignore",
      stderr: "pipe",
    },
  ],
});
