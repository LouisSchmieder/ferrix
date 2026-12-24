// Starts the server and a web server for the design book, both built beforehand as described under
// "Browser tests" in `README.md`, and runs the tests in Chromium, Firefox and WebKit, the engines of the
// supported browsers (ADR-0015). `--project chromium` runs them in one browser. `addresses.ts` says
// which ports they use, and how to test a server or design book that is already running instead;
// `database.ts` says which database the server uses.

import { defineConfig, devices } from "@playwright/test";

import { DESIGN_BOOK, GIVEN_DESIGN_BOOK, GIVEN_SERVER, SERVER, SERVER_BINARY, SERVER_PORT } from "./addresses.ts";
import { DATABASE_URL } from "./database.ts";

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
  // Started for every run: a server that already listens on the port belongs to someone else, and
  // Playwright stops with an error instead of testing it. One case remains: if another program takes
  // a port between `addresses.ts` choosing it and the server binding it, which for Ferrix takes until
  // its database is migrated, the tests may run against that program. Two runs drawing the same free
  // port within that moment are very unlikely.
  webServer: [
    ...(GIVEN_SERVER || DATABASE_URL === undefined
      ? []
      : [
          {
            command: SERVER_BINARY,
            url: `${SERVER}/-/health`,
            env: {
              FERRIX_DATABASE_URL: DATABASE_URL,
              FERRIX_PUBLIC_URL: SERVER,
              FERRIX_LISTEN_ADDRESS: `127.0.0.1:${SERVER_PORT}`,
            },
            reuseExistingServer: false,
          },
        ]),
    ...(GIVEN_DESIGN_BOOK
      ? []
      : [
          {
            command: "node serve-design-book.ts",
            url: DESIGN_BOOK,
            reuseExistingServer: false,
          },
        ]),
  ],
});
