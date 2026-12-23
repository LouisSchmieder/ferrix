// The tabs at their examples in the design book: with the keyboard alone, and on a phone, where the
// bar scrolls sideways. Tabs are links to pages of their own, so Tab moves between them and Enter
// follows one.

import { expect, type Locator, type Page, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { waitForIslands } from "../support.ts";

// Firefox computes the edges of boxes that end at the same place with rounding errors of a few
// hundred-thousandths of a pixel, so edges are compared with this tolerance.
const ROUNDING = 0.01;

// Chromium scrolls by whole pixels, so the end of a scrolled bar can miss the end of its tabs by
// less than one.
const SCROLL_ROUNDING = 1;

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

/** How far the tabs fade out at the start and the end of the bar, in pixels. */
function fades(bar: Locator): Promise<{ start: number; end: number }> {
  // The faded widths are the custom properties that the mask of the bar is made of, as in
  // `crates/ferrix-web/style/main.css`. A scroll timeline sets them, so they follow a scroll only in
  // the next frame: the tests poll.
  return bar.evaluate((element) => {
    const style = getComputedStyle(element);
    return {
      start: parseFloat(style.getPropertyValue("--scroll-fade-start")),
      end: parseFloat(style.getPropertyValue("--scroll-fade-end")),
    };
  });
}

/** The bar of the tabs on an example page. */
function tabBar(page: Page): Locator {
  return page.getByRole("navigation", { name: "Merge request" });
}

/** Where the current tab lies in its bar, and whether the bar is scrolled to its start or end. */
function position(bar: Locator) {
  return bar.evaluate((element, rounding) => {
    const frame = element.getBoundingClientRect();
    const tab = element.querySelector('[aria-current="page"]')?.getBoundingClientRect();
    return {
      inside:
        tab !== undefined && tab.left >= frame.left - rounding && tab.right <= frame.right + rounding,
      atStart: element.scrollLeft < rounding,
      atEnd: element.scrollLeft > element.scrollWidth - element.clientWidth - rounding,
    };
  }, SCROLL_ROUNDING);
}

test("a bar that does not scroll does not fade", async ({ page }) => {
  await page.goto(`${DESIGN_BOOK}tabs/pages/`);
  await expect.poll(() => fades(tabBar(page))).toEqual({ start: 0, end: 0 });
});

test.describe("on a phone", () => {
  test.use({ viewport: { width: 360, height: 740 } });

  test("the first tab, if current, stays at the start, and only the end fades", async ({ page }) => {
    await page.goto(`${DESIGN_BOOK}tabs/pages/`);
    const bar = tabBar(page);

    expect(await position(bar)).toEqual({ inside: true, atStart: true, atEnd: false });
    await expect.poll(() => fades(bar)).toEqual({ start: 0, end: 24 });
  });

  test("the last tab, if current, is scrolled into view, and only the start fades", async ({ page }) => {
    await page.goto(`${DESIGN_BOOK}tabs/last-current/`);
    const bar = tabBar(page);

    expect(await position(bar)).toEqual({ inside: true, atStart: false, atEnd: true });
    await expect.poll(() => fades(bar)).toEqual({ start: 24, end: 0 });
  });

  test("both ends fade while tabs are hidden beyond both", async ({ page }) => {
    await page.goto(`${DESIGN_BOOK}tabs/pages/`);
    const bar = tabBar(page);

    await bar.evaluate((element) => {
      element.scrollLeft = (element.scrollWidth - element.clientWidth) / 2;
    });
    await expect.poll(() => fades(bar)).toEqual({ start: 24, end: 24 });
  });

  test.describe("without JavaScript", () => {
    test.use({ javaScriptEnabled: false });

    test("the end fades beyond which tabs are hidden", async ({ page }) => {
      await page.goto(`${DESIGN_BOOK}tabs/pages/`);
      await expect.poll(() => fades(tabBar(page))).toEqual({ start: 0, end: 24 });
    });
  });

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

test.describe("on a phone with the tabs below the window", () => {
  // So low that the page scrolls down to the tabs; scrolling the tab into view must not do that.
  test.use({ viewport: { width: 360, height: 120 } });

  test("scrolling the current tab into view moves neither the page nor anything else", async ({ page }) => {
    await page.goto(`${DESIGN_BOOK}tabs/last-current/`);
    const bar = tabBar(page);

    expect((await position(bar)).atEnd, "the bar is scrolled to the current tab").toBe(true);
    expect(await page.evaluate(() => [window.scrollX, window.scrollY])).toEqual([0, 0]);
  });
});
