// What several tests need: the example pages, the stored theme and mode, and waiting for the islands.

import { existsSync, readdirSync } from "node:fs";

import { expect, type Page } from "@playwright/test";

import { DESIGN_BOOK_DIRECTORY } from "./addresses.ts";

export const THEMES = ["standard", "high-contrast"] as const;
export const MODES = ["light", "dark"] as const;

// The rules of WCAG 2.2 up to level AA; axe files each rule under the version that added it.
export const WCAG_22_AA = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

export type Theme = (typeof THEMES)[number];
export type Mode = (typeof MODES)[number];

// The keys in `localStorage`, as in `crates/ferrix-web/src/appearance.rs`.
const THEME_KEY = "ferrix-theme";
const MODE_KEY = "ferrix-mode";

/** Stores theme and mode before every page of `page` loads, as a previous visit would have. */
export async function storeAppearance(page: Page, theme: Theme, mode: Mode): Promise<void> {
  await page.addInitScript(
    (stored) => {
      for (const [key, value] of stored) {
        localStorage.setItem(key, value);
      }
    },
    Object.entries({ [THEME_KEY]: theme, [MODE_KEY]: mode }),
  );
}

/**
 * Waits until the islands run: the theme and mode switcher in the header is hidden until then.
 * Only the header of the page: examples and pages can contain controls and headers of their own.
 */
export async function waitForIslands(page: Page): Promise<void> {
  await expect(page.locator("body > header").getByRole("combobox").first()).toBeVisible();
}

/**
 * The address of every example page, relative to the root, such as `button/primary/`. Read when
 * the tests are collected, so that each example is a test of its own.
 */
export function examplePages(): string[] {
  if (!existsSync(DESIGN_BOOK_DIRECTORY)) {
    return [];
  }
  return readdirSync(DESIGN_BOOK_DIRECTORY, { recursive: true, encoding: "utf8" })
    .map((path) => path.split("\\").join("/"))
    .filter((path) => /^[^/]+\/[^/]+\/index\.html$/.test(path))
    .map((path) => path.slice(0, -"index.html".length))
    .sort();
}
