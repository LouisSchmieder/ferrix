// On a phone, no page scrolls sideways, and theme and mode can still be switched with the keyboard.
// The design book is tested on the overview and on every example page, so new ones are included
// without changing this test. A new page of the product goes into `SERVER_PAGES`.

import { expect, type Page, test } from "@playwright/test";

import { DESIGN_BOOK, SERVER } from "../addresses.ts";
import { invitationLink, NO_INVITATIONS } from "../invitation.ts";
import { examplePages, waitForIslands } from "../support.ts";

// The narrowest phones in common use.
const WIDTH = 360;

const SERVER_PAGES = [
  { name: "the start page", address: () => SERVER },
  ...(NO_INVITATIONS ? [] : [{ name: "the page of an invitation", address: invitationLink }]),
];

test.use({ viewport: { width: WIDTH, height: 740 } });

/** Whether the page is wider than the window, and so scrolls sideways. */
function pageIsWider(page: Page): Promise<boolean> {
  return page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
}

for (const { name, address } of SERVER_PAGES) {
  test(`${name} fits the window`, async ({ page }) => {
    await page.goto(address());
    await waitForIslands(page);
    expect(await pageIsWider(page), "the page is wider than the window").toBe(false);
  });

  test.describe("in the pseudo-language, whose texts are longer", () => {
    // Chromium sends it as `Accept-Language`.
    test.use({ locale: "en-XA" });

    test(`${name} fits the window`, async ({ page }) => {
      await page.goto(address());
      await waitForIslands(page);
      expect(await pageIsWider(page), "the page is wider than the window").toBe(false);
    });
  });
}

for (const address of ["", ...examplePages()]) {
  test(`the design book at /${address} fits the window`, async ({ page }) => {
    await page.goto(DESIGN_BOOK + address);
    await waitForIslands(page);
    expect(await pageIsWider(page), "the page is wider than the window").toBe(false);
  });
}

const SWITCHERS = [
  { name: "the start page", address: SERVER, before: ["the skip link", "the name of the product"] },
  { name: "the design book", address: DESIGN_BOOK, before: ["the name of the design book"] },
];

for (const { name, address, before } of SWITCHERS) {
  test(`theme and mode can be switched with the keyboard on ${name}`, async ({ page }) => {
    await page.goto(address);
    await waitForIslands(page);
    const root = page.locator("html");

    for (let step = 0; step <= before.length; step++) {
      await page.keyboard.press("Tab");
    }
    const theme = page.locator(":focus");
    await expect(theme).toHaveAccessibleName(/^Theme/);
    await expect(theme).toBeInViewport({ ratio: 1 });
    await page.keyboard.press("ArrowDown");
    await expect(root).toHaveAttribute("data-theme", "high-contrast");

    await page.keyboard.press("Tab");
    const mode = page.locator(":focus");
    await expect(mode).toHaveAccessibleName(/^Mode/);
    await expect(mode).toBeInViewport({ ratio: 1 });
    await page.keyboard.press("ArrowDown");
    await expect(root).toHaveAttribute("data-mode", "light");
  });
}
