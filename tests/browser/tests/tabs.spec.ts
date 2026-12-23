// The tabs with the keyboard alone, at their example in the design book. Tabs are links to pages
// of their own, so Tab moves between them and Enter follows one.

import { expect, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { waitForIslands } from "../support.ts";

// Firefox computes the edges of boxes that end at the same place with rounding errors of a few
// hundred-thousandths of a pixel, so edges are compared with this tolerance.
const ROUNDING = 0.01;

test("Tab moves between the tabs and Enter opens one", async ({ page }) => {
  await page.goto(`${DESIGN_BOOK}tabs/pages/`);
  await waitForIslands(page);
  const tabs = page.getByRole("navigation", { name: "Merge request" });
  await expect(tabs.getByRole("link", { name: "Overview" })).toHaveAttribute("aria-current", "page");

  await tabs.getByRole("link", { name: "Overview" }).focus();
  await page.keyboard.press("Tab");
  const commits = tabs.getByRole("link", { name: "Commits 12" });
  await expect(commits).toBeFocused();
  await expect(commits).not.toHaveAttribute("aria-current");

  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#commits$/);
});

test("the focus ring of every tab is shown whole", async ({ page }) => {
  await page.goto(`${DESIGN_BOOK}tabs/pages/`);
  await waitForIslands(page);
  const tabs = page.getByRole("navigation", { name: "Merge request" });

  for (const link of await tabs.getByRole("link").all()) {
    await link.focus();
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Tab");
    await expect(link).toBeFocused();
    // The box of the focus ring, which the navigation must not clip; it scrolls sideways.
    const clipped = await link.evaluate((element, rounding) => {
      const style = getComputedStyle(element);
      if (style.outlineStyle === "none" || parseFloat(style.outlineWidth) <= 0) {
        return "no focus ring";
      }
      const outside = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset) - rounding;
      const ring = element.getBoundingClientRect();
      const frame = element.closest("nav")?.getBoundingClientRect();
      if (frame === undefined) {
        return "no navigation";
      }
      return ring.top - outside < frame.top || ring.bottom + outside > frame.bottom
        ? "top or bottom"
        : ring.left - outside < frame.left || ring.right + outside > frame.right
          ? "left or right"
          : null;
    }, ROUNDING);
    expect(clipped, `the focus ring of ${await link.textContent()} is cut off`).toBeNull();
  }
});

test.describe("on a phone", () => {
  test.use({ viewport: { width: 360, height: 740 } });

  test("the line under the tabs runs under all of them", async ({ page }) => {
    await page.goto(`${DESIGN_BOOK}tabs/pages/`);
    const tabs = page.getByRole("navigation", { name: "Merge request" });

    const [scrolls, line, lastTab] = await tabs.evaluate((element) => [
      element.scrollWidth > element.clientWidth,
      element.querySelector("ul")?.getBoundingClientRect().right ?? 0,
      element.querySelector("li:last-child")?.getBoundingClientRect().right ?? Infinity,
    ]);
    expect(scrolls, "the tabs are wider than the screen").toBe(true);
    expect(line, "the right end of the line").toBeGreaterThanOrEqual(lastTab - ROUNDING);
  });
});
