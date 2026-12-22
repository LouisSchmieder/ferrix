// What several tests need: the stored theme and mode, and waiting for the islands.

import { expect, type Page } from "@playwright/test";

export const THEMES = ["standard", "high-contrast"] as const;
export const MODES = ["light", "dark"] as const;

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
