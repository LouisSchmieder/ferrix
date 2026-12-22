// A table wider than the screen scrolls inside its frame, with the mouse and with the keyboard,
// while the page itself does not scroll sideways.

import { expect, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { waitForIslands } from "../support.ts";

const LONG_CONTENT = `${DESIGN_BOOK}table/long-content/`;

test.describe("in a window narrower than the table", () => {
  // Wide enough for the header with the theme and mode switcher, which does not fit on a phone yet.
  test.use({ viewport: { width: 600, height: 740 } });

  test("a wide table scrolls by keyboard, and the page does not", async ({ page }) => {
    await page.goto(LONG_CONTENT);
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

  test("a long cell stays on one line", async ({ page }) => {
    await page.goto(LONG_CONTENT);
    const cell = page.getByRole("cell", { name: /^Keep the merge request open/ });

    const [height, lineHeight] = await cell.evaluate((element) => {
      const style = getComputedStyle(element);
      const padding = parseFloat(style.paddingTop) + parseFloat(style.paddingBottom);
      return [element.getBoundingClientRect().height - padding, parseFloat(style.lineHeight)];
    });
    expect(height, "the height of the text in the cell").toBeLessThan(2 * lineHeight);
  });
});

test.describe("on a phone", () => {
  test.use({ viewport: { width: 360, height: 740 } });

  // The header of the design book is wider than a phone, which is not the table's doing, so this
  // compares the frame of the table with the window instead of the whole page.
  test("the frame of a wide table fits the window", async ({ page }) => {
    await page.goto(LONG_CONTENT);
    const table = page.getByRole("region", { name: "Commits" });

    const right = await table.evaluate((element) => element.getBoundingClientRect().right);
    expect(right, "the right edge of the frame").toBeLessThanOrEqual(360);
    const tableIsWider = await table.evaluate((element) => element.scrollWidth > element.clientWidth);
    expect(tableIsWider, "the table is wider than its frame").toBe(true);
  });
});
