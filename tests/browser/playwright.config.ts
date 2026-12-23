// Starts the server and a web server for the design book, both built beforehand as described under
// "Browser tests" in `README.md`, and runs the tests in Chromium, Firefox and WebKit, the engines of the
// supported browsers (ADR-0015). `--project chromium` runs them in one browser.

import { defineConfig, devices } from "@playwright/test";

import { DESIGN_BOOK, SERVER, SERVER_BINARY, SERVER_PORT } from "./addresses.ts";

const ci = Boolean(process.env.CI);

export default defineConfig({
  testDir: "tests",
  forbidOnly: ci,
  // Fails at once instead: a test that only passes on a second try is a finding.
  retries: 0,
  reporter: ci ? [["github"], ["list"]] : "list",
  use: {
    trace: "retain-on-failure",
  },
  projects: [
    { name: "chromium", use: { ...devices["Desktop Chrome"] } },
    { name: "firefox", use: { ...devices["Desktop Firefox"] } },
    { name: "webkit", use: { ...devices["Desktop Safari"] } },
  ],
  webServer: [
    {
      command: SERVER_BINARY,
      url: `${SERVER}/-/health`,
      env: {
        FERRIX_DATABASE_URL:
          process.env.FERRIX_DATABASE_URL ?? "postgres://ferrix:ferrix@127.0.0.1:5432/ferrix",
        FERRIX_LISTEN_ADDRESS: `127.0.0.1:${SERVER_PORT}`,
      },
      reuseExistingServer: !ci,
    },
    {
      command: "node serve-design-book.ts",
      url: DESIGN_BOOK,
      reuseExistingServer: !ci,
    },
  ],
});
