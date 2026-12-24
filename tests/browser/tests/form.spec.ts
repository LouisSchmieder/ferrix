// What axe cannot find about the form fields: that screen readers announce their help and error
// texts, and that a form of them can be filled in and sent with the keyboard alone, without
// JavaScript.

import { expect, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";

/** The example of each field with an error, and its label and texts in the design book. */
const WITH_ERRORS = [
  {
    address: "text-field/error/",
    label: "Email",
    description: "We send the invitation to this address. Enter an email address such as ada@example.com.",
  },
  {
    address: "text-area/error/",
    label: "Description",
    description: "Shown on the page of the project. Shorten the description to 20 characters.",
  },
  {
    address: "select/error/",
    label: "Role",
    description: "Decides what the member may do. Choose a role for the new member.",
  },
  {
    address: "checkbox/error/",
    label: "I accept the terms of use",
    description: "Accept the terms of use to continue.",
  },
];

for (const { address, label, description } of WITH_ERRORS) {
  test(`${address} announces the help and error texts with the field`, async ({ page }) => {
    await page.goto(DESIGN_BOOK + address);

    const field = page.locator(".book-canvas").getByLabel(label);
    await expect(field).toHaveAccessibleDescription(description);
    await expect(field).toHaveAttribute("aria-invalid", "true");
  });
}

test("a text area shows its value as the server sent it, escaped and without a newline more", async ({ page }) => {
  await page.goto(DESIGN_BOOK + "text-area/filled/");

  const field = page.locator(".book-canvas").getByLabel("Description");
  await expect(field).toHaveValue("Shows </textarea> in comments as text.\nDeployed on every merge.");
  await expect(page.locator(".book-canvas script")).toHaveCount(0);
});

test.describe("without JavaScript", () => {
  test.use({ javaScriptEnabled: false });

  test("a form of every kind of field can be filled in and sent with the keyboard", async ({ page, browserName }) => {
    await page.goto(DESIGN_BOOK + "text-field/in-form/");
    const focused = page.locator(":focus");

    // The links of the page come first.
    const focusedId = () => page.evaluate(() => document.activeElement?.id);
    for (let tab = 0; tab < 10 && (await focusedId()) !== "form-name"; tab++) {
      await page.keyboard.press("Tab");
    }
    await expect(focused).toHaveAccessibleName("Name");
    await page.keyboard.type("Ada Lovelace");

    await page.keyboard.press("Tab");
    await expect(focused).toHaveAccessibleName("Message");
    await page.keyboard.type("Hello");
    await page.keyboard.press("Enter");
    await page.keyboard.type("there");

    await page.keyboard.press("Tab");
    await expect(focused).toHaveAccessibleName("Role");
    // The arrows choose at once in Firefox, whose own list Playwright cannot reach. The other two
    // open our list, in which Enter chooses.
    const inOurList = browserName !== "firefox";
    if (inOurList) {
      await page.keyboard.press("Space");
    }
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    if (inOurList) {
      await page.keyboard.press("Enter");
    }

    await page.keyboard.press("Tab");
    await expect(focused).toHaveAccessibleName("Notify me");
    await page.keyboard.press("Space");

    await page.keyboard.press("Tab");
    await expect(focused).toHaveAccessibleName("Squash commits");
    await page.keyboard.press("Space");

    await page.keyboard.press("Tab");
    await expect(focused).toHaveAccessibleName("Send");
    await page.keyboard.press("Enter");

    await page.waitForURL(/\?/);
    const sent = new URL(page.url()).searchParams;
    expect([...sent]).toEqual([
      ["name", "Ada Lovelace"],
      ["message", "Hello\r\nthere"],
      ["role", "developer"],
      ["notify", "on"],
      ["squash", "on"],
    ]);
  });
});
