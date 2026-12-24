// What only a browser shows about the design tokens: transitions stop for whoever asks for reduced
// motion, and the shadows of components follow the theme.

import { expect, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { MODES, storeAppearance } from "../support.ts";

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

// The menu shows what the class of Tailwind does, the page of the foundations both shadows.
const SHADOWED = [
  { address: "dropdown-menu/links/", selector: "[popover]", count: 1 },
  { address: "foundations/shadows/", selector: ".book-box", count: 2 },
];

for (const { theme, visible } of SHADOWS) {
  for (const mode of MODES) {
    for (const { address, selector, count } of SHADOWED) {
      test(`${address} ${visible ? "has" : "has no"} shadows in the theme ${theme}, ${mode}`, async ({ page }) => {
        await storeAppearance(page, theme, mode);
        await page.goto(DESIGN_BOOK + address);

        const shadows = await page
          .locator(selector)
          .evaluateAll((elements) => elements.map((element) => getComputedStyle(element).boxShadow));
        expect(shadows).toHaveLength(count);
        for (const shadow of shadows) {
          // Every colour of an invisible shadow is transparent, and engines may write that differently.
          const colours = shadow.match(/rgba?\([^)]*\)|transparent/g) ?? [];
          const opaque = colours.filter((colour) => !/^(transparent|rgba\(.*, 0\))$/.test(colour));
          expect(opaque.length > 0, shadow).toBe(visible);
        }
      });
    }
  }
}
