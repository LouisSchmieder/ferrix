// What only a browser shows about the design tokens: transitions stop for whoever asks for reduced
// motion, and the shadows of components follow the theme.

import { expect, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { storeAppearance } from "../support.ts";

const DURATIONS = [
  { motion: "no-preference", expected: ["0.1s", "0.15s", "0.2s"] },
  { motion: "reduce", expected: ["0s", "0s", "0s"] },
] as const;

for (const { motion, expected } of DURATIONS) {
  test(`the durations of transitions with the preference ${motion}`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: motion });
    await page.goto(`${DESIGN_BOOK}foundations/motion/`);

    const durations = await page
      .locator(".book-dot")
      .evaluateAll((dots) => dots.map((dot) => getComputedStyle(dot).transitionDuration));
    expect(durations).toEqual(expected);
  });
}

const SHADOWS = [
  { theme: "standard", visible: true },
  { theme: "high-contrast", visible: false },
] as const;

for (const { theme, visible } of SHADOWS) {
  test(`the theme ${theme} ${visible ? "has" : "has no"} shadows`, async ({ page }) => {
    await storeAppearance(page, theme, "light");
    await page.goto(`${DESIGN_BOOK}dropdown-menu/links/`);

    const shadow = await page
      .locator("[popover]")
      .first()
      .evaluate((menu) => getComputedStyle(menu).boxShadow);
    // Every colour of an invisible shadow is transparent, and engines may write that differently.
    const colours = shadow.match(/rgba?\([^)]*\)|transparent/g) ?? [];
    const opaque = colours.filter((colour) => !/^(transparent|rgba\(.*, 0\))$/.test(colour));
    expect(opaque.length > 0, shadow).toBe(visible);
  });
}
