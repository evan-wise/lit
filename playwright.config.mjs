// Plays the built web app in a real browser, the way a child would.
//
//   (cd crates/lit-app && dx build --platform web --release --base-path lit)
//   npm install && npx playwright install chromium && npm test
//
// Set SHOTS to a folder to save screenshots of each screen, both ways round.
import { defineConfig } from "@playwright/test";
import { serve } from "./e2e/server.mjs";

// A free port, so that several checkouts can be tested at once. The workers load
// this file too, and must agree with the first to do so.
if (!process.env.LIT_E2E_PORT) {
  const probe = await serve();
  await probe.stop();
  process.env.LIT_E2E_PORT = String(probe.port);
  process.env.LIT_E2E_URL = probe.url;
}
const url = process.env.LIT_E2E_URL;

export default defineConfig({
  testDir: "e2e",
  outputDir: "target/e2e",
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  timeout: 120_000,
  reporter: "list",
  use: {
    baseURL: url,
    browserName: "chromium",
    viewport: { width: 1024, height: 768 },
    actionTimeout: 10_000,
    // Storing every clip for offline use slows each test down. offline.spec.mjs
    // turns it back on.
    serviceWorkers: "block",
    trace: "retain-on-failure",
  },
  webServer: {
    command: "node e2e/server.mjs",
    url,
    env: { PORT: process.env.LIT_E2E_PORT },
  },
});
