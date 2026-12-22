// axe checks every example of the design book against WCAG 2.2 AA, in each theme, in light and dark.
// The examples are the pages at `<component>/<example>/` of the exported design book, so new ones
// are included without changing this test. axe finds only part of all barriers; the keyboard tests
// complement it.

import { existsSync, readdirSync } from "node:fs";

import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { DESIGN_BOOK, DESIGN_BOOK_DIRECTORY } from "../addresses.ts";
import { MODES, storeAppearance, THEMES, waitForIslands } from "../support.ts";

// The rules of WCAG 2.2 up to level AA; axe files each rule under the version that added it.
const WCAG_22_AA = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

/**
 * The address of every example page, relative to the root, such as `button/primary/`. Read when
 * the tests are collected, so that each example is a test of its own.
 */
function examplePages(): string[] {
  if (!existsSync(DESIGN_BOOK_DIRECTORY)) {
    return [];
  }
  return readdirSync(DESIGN_BOOK_DIRECTORY, { recursive: true, encoding: "utf8" })
    .map((path) => path.split("\\").join("/"))
    .filter((path) => /^[^/]+\/[^/]+\/index\.html$/.test(path))
    .map((path) => path.slice(0, -"index.html".length))
    .sort();
}

const pages = examplePages();

test("the design book has examples", () => {
  expect(pages, `example pages in ${DESIGN_BOOK_DIRECTORY}; build it with scripts/build-design-book`).not.toEqual([]);
});

for (const address of pages) {
  for (const theme of THEMES) {
    for (const mode of MODES) {
      test(`${address} passes axe in the theme ${theme}, ${mode}`, async ({ page }) => {
        await storeAppearance(page, theme, mode);
        await page.goto(DESIGN_BOOK + address);
        await waitForIslands(page);
        const root = page.locator("html");
        await expect(root).toHaveAttribute("data-mode", mode);
        if (theme === "standard") {
          await expect(root).not.toHaveAttribute("data-theme");
        } else {
          await expect(root).toHaveAttribute("data-theme", theme);
        }

        const results = await new AxeBuilder({ page }).withTags(WCAG_22_AA).analyze();
        const violations = results.violations.map((violation) => {
          const targets = violation.nodes.map((node) => node.target.join(" ")).join(", ");
          return `${violation.id} (${violation.help}) at ${targets}`;
        });
        expect(violations, "axe violations").toEqual([]);
      });
    }
  }
}
