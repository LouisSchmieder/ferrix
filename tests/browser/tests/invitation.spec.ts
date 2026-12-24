// A person opens an invitation link and becomes a user. What the server refuses, and that the link
// works once, is tested in `crates/ferrix-server/tests/server.rs`.

import { randomUUID } from "node:crypto";

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

import { SERVER } from "../addresses.ts";
import { invitationLink, NO_INVITATIONS } from "../invitation.ts";
import { waitForIslands, WCAG_22_AA } from "../support.ts";

const PASSWORD = "correct horse battery";

test.skip(NO_INVITATIONS !== undefined, NO_INVITATIONS);

/** Fills in the form with the keyboard alone and sends it. Returns the username. */
async function join(page: Page, password: string): Promise<string> {
  // All browsers share the database of the run.
  const username = `user-${randomUUID().slice(0, 8)}`;
  await page.getByLabel("Username").focus();
  for (const value of [username, "Ada Lovelace", `${username}@example.com`, password, password]) {
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.type(value);
    await page.keyboard.press("Tab");
  }
  await expect(page.locator(":focus")).toHaveAccessibleName("Create account");
  await page.keyboard.press("Enter");
  return username;
}

async function violations(page: Page): Promise<string[]> {
  const results = await new AxeBuilder({ page }).withTags(WCAG_22_AA).analyze();
  return results.violations.map((violation) => `${violation.id}: ${violation.help}`);
}

test("the form, its errors and the result pass axe and lead to a user", async ({ page }) => {
  await page.goto(invitationLink());
  await waitForIslands(page);
  expect(await violations(page)).toEqual([]);

  await join(page, "too short");
  await expect(page.getByText("Your account was not created")).toBeVisible();
  await expect(page.getByLabel("Password", { exact: true })).toHaveAccessibleDescription(/Use at least 15 characters\.$/);
  await expect(page.getByLabel("Password", { exact: true })).toHaveValue("");
  expect(await violations(page)).toEqual([]);

  const username = await join(page, PASSWORD);
  await expect(page.getByRole("heading", { name: "Your account is ready" })).toBeVisible();
  await expect(page.getByText(`Your username is ${username}.`)).toBeVisible();
  expect(await violations(page)).toEqual([]);
});

test("neither other pages nor the files of the page get the link as referrer", async ({ page }) => {
  const link = invitationLink();
  const referrers: (string | undefined)[] = [];
  page.on("request", (request) => referrers.push(request.headers().referer));
  await page.goto(link);
  await waitForIslands(page);
  await page.getByRole("link", { name: "Ferrix" }).click();
  await page.waitForURL(`${SERVER}/`);

  expect(await page.evaluate(() => document.referrer)).toBe("");
  // The files of the start page may name the start page itself.
  expect(referrers.filter((referrer) => referrer?.includes("invitation"))).toEqual([]);
});

test.describe("without JavaScript", () => {
  test.use({ javaScriptEnabled: false });

  test("an invited person becomes a user", async ({ page }) => {
    await page.goto(invitationLink());

    await join(page, PASSWORD);

    await expect(page.getByRole("heading", { name: "Your account is ready" })).toBeVisible();
  });
});
