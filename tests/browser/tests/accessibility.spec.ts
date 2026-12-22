// axe checks every example of the design book against WCAG 2.2 AA, in each theme, in light and dark.
// The examples come from the overview, so new ones are included without changing this test. axe
// finds only part of all barriers; the keyboard tests complement it.

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { MODES, storeAppearance, THEMES, waitForIslands } from "../support.ts";

// The rules of WCAG 2.2 up to level AA; axe files each rule under the version that added it.
const WCAG_22_AA = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

/** The address of every example page that the overview of the design book links to. */
async function examplePages(page: Page): Promise<string[]> {
  await page.goto(DESIGN_BOOK);
  const links = await page
    .locator(".book-example h3 a")
    .evaluateAll((elements) => elements.map((element) => (element as HTMLAnchorElement).href));
  return links;
}

for (const theme of THEMES) {
  for (const mode of MODES) {
    test(`every example passes axe in the theme ${theme}, ${mode}`, async ({ page }) => {
      await storeAppearance(page, theme, mode);
      const pages = await examplePages(page);
      expect(pages.length, "the overview links to examples").toBeGreaterThan(0);

      const violations: string[] = [];
      for (const address of pages) {
        await page.goto(address);
        await waitForIslands(page);
        const root = page.locator("html");
        await expect(root).toHaveAttribute("data-mode", mode);
        if (theme === "standard") {
          await expect(root).not.toHaveAttribute("data-theme");
        } else {
          await expect(root).toHaveAttribute("data-theme", theme);
        }
        const results = await new AxeBuilder({ page }).withTags(WCAG_22_AA).analyze();
        for (const violation of results.violations) {
          const targets = violation.nodes.map((node) => node.target.join(" ")).join(", ");
          violations.push(`${address}: ${violation.id} (${violation.help}) at ${targets}`);
        }
      }
      expect(violations, "axe violations").toEqual([]);
    });
  }
}
