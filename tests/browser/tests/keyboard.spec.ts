// What axe cannot find: whether the page can be used with the keyboard alone.

import { expect, test } from "@playwright/test";

import { SERVER } from "../addresses.ts";
import { waitForIslands } from "../support.ts";

test("the first Tab shows the link to skip to the content", async ({ page }) => {
  await page.goto(SERVER);
  await waitForIslands(page);

  await page.keyboard.press("Tab");
  const skip = page.locator(":focus");
  await expect(skip).toHaveAttribute("href", "#main");
  // Hidden for the eye until focused, by clipping it to nothing; then the whole text shows.
  const shown = await skip.evaluate(
    (element) =>
      getComputedStyle(element).clipPath === "none" &&
      element.scrollWidth <= element.clientWidth &&
      element.scrollHeight <= element.clientHeight,
  );
  expect(shown, "the whole link is shown").toBe(true);

  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#main$/);
});

test("theme and mode can be switched with the keyboard", async ({ page }) => {
  await page.goto(SERVER);
  await waitForIslands(page);
  const root = page.locator("html");

  // The skip link, the name of the product, then the switcher.
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await expect(page.locator(":focus")).toHaveAccessibleName(/^Theme/);
  await page.keyboard.press("ArrowDown");
  await expect(root).toHaveAttribute("data-theme", "high-contrast");

  await page.keyboard.press("Tab");
  await expect(page.locator(":focus")).toHaveAccessibleName(/^Mode/);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(root).toHaveAttribute("data-mode", "dark");

  // The choice is kept for the next page.
  await page.reload();
  await expect(root).toHaveAttribute("data-theme", "high-contrast");
  await expect(root).toHaveAttribute("data-mode", "dark");
});
