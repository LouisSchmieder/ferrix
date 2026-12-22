// The tabs with the keyboard alone, at their example in the design book. Tabs are links to pages
// of their own, so Tab moves between them and Enter follows one.

import { expect, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { waitForIslands } from "../support.ts";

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
