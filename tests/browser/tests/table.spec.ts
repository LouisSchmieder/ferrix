// A table wider than the screen scrolls inside its frame, with the mouse and with the keyboard,
// while the page itself does not scroll sideways.

import { expect, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { waitForIslands } from "../support.ts";

// Narrower than the table, but wide enough for the header with the theme and mode switcher, which
// does not fit on a phone yet.
test.use({ viewport: { width: 600, height: 740 } });

test("a wide table scrolls by keyboard on a narrow screen, and the page does not", async ({ page }) => {
  await page.goto(`${DESIGN_BOOK}table/long-content/`);
  await waitForIslands(page);
  const table = page.getByRole("region", { name: "Commits" });

  const pageIsWider = () =>
    page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
  expect(await pageIsWider(), "the page is wider than the screen").toBe(false);
  const tableIsWider = await table.evaluate((element) => element.scrollWidth > element.clientWidth);
  expect(tableIsWider, "the table is wider than its frame").toBe(true);

  // Tab reaches the table; the frame of an example must not take more than a few steps.
  for (let step = 0; step < 20; step++) {
    await page.keyboard.press("Tab");
    if (await table.evaluate((element) => element === document.activeElement)) {
      break;
    }
  }
  await expect(table).toBeFocused();

  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await expect.poll(() => table.evaluate((element) => element.scrollLeft)).toBeGreaterThan(0);
  expect(await page.evaluate(() => window.scrollX), "the page scrolled sideways").toBe(0);
  expect(await pageIsWider(), "the page is wider than the screen").toBe(false);
});
