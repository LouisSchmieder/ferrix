// What only a browser shows about buttons and form fields: sizes, the text area that grows, the list
// of a select, the state of a switch, and motion.

import { expect, type Locator, type Page, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";

const canvas = (page: Page) => page.locator(".book-canvas");
const height = async (element: Locator) => (await element.boundingBox())?.height;

const CONTROLS = ["button", "input:not([type=checkbox])", "select"];

for (const { screen, touch, expected } of [
  { screen: "with a mouse", touch: false, expected: 36 },
  { screen: "on a touch screen", touch: true, expected: 40 },
]) {
  test.describe(screen, () => {
    // Playwright offers touch screens in Chromium and WebKit only.
    test.skip(({ browserName }) => touch && browserName === "firefox", "Firefox has no emulated touch screen");
    test.use(touch ? { hasTouch: true, isMobile: true } : {});

    test(`buttons and fields are ${expected}px high`, async ({ page }) => {
      await page.goto(`${DESIGN_BOOK}text-field/in-form/`);
      for (const control of CONTROLS) {
        expect(await height(canvas(page).locator(control)), control).toBe(expected);
      }
      const size = await canvas(page).locator("select").evaluate((element) => getComputedStyle(element).fontSize);
      expect(size, "the size of the text in a field").toBe(touch ? "16px" : "14px");

      await page.goto(`${DESIGN_BOOK}icon-button/ghost/`);
      const box = await canvas(page).getByRole("button", { name: "Close" }).boundingBox();
      expect([box?.width, box?.height]).toEqual([expected, expected]);
    });
  });
}

test("a text area grows with its text up to a limit", async ({ page }) => {
  await page.goto(`${DESIGN_BOOK}text-area/empty/`);
  const field = canvas(page).getByLabel("Description");
  expect(await height(field)).toBe(96);

  await field.fill("line\n".repeat(10));
  const grown = (await height(field)) ?? 0;
  expect(grown).toBeGreaterThan(96);
  expect(grown).toBeLessThan(400);

  await field.fill("line\n".repeat(100));
  expect(await height(field)).toBe(400);
});

test("a choice can be made in the list of a select with the keyboard", async ({ page, browserName }) => {
  // Its list belongs to the operating system, which Playwright cannot reach.
  test.skip(browserName === "firefox", "Firefox does not style the list");
  await page.goto(`${DESIGN_BOOK}select/filled/`);
  const field = canvas(page).getByLabel("Role");
  const option = canvas(page).getByRole("option", { name: "Maintainer" });

  await field.focus();
  await page.keyboard.press("Space");
  await expect(option).toBeVisible();
  // As wide as the field at least, and below it.
  const [list, control] = [await option.boundingBox(), await field.boundingBox()];
  expect(list?.y ?? 0).toBeGreaterThanOrEqual((control?.y ?? 0) + (control?.height ?? 0));

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(field).toHaveValue("maintainer");
  await expect(option).toBeHidden();
  await expect(field).toBeFocused();
});

test("a switch is announced as one and turned with Space", async ({ page }) => {
  await page.goto(`${DESIGN_BOOK}switch/off/`);
  const control = canvas(page).getByRole("switch", { name: "Squash commits" });
  await expect(control).toHaveAccessibleDescription("Every merge request becomes a single commit.");
  await expect(control).not.toBeChecked();

  await control.focus();
  await page.keyboard.press("Space");
  await expect(control).toBeChecked();
});

for (const { motion, turning } of [
  { motion: "no-preference", turning: true },
  { motion: "reduce", turning: false },
] as const) {
  test(`the spinner ${turning ? "turns" : "stands still"} with the preference ${motion}`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: motion });
    for (const address of ["spinner/standard/", "button/loading/"]) {
      await page.goto(DESIGN_BOOK + address);
      const animations = await canvas(page).evaluate(
        (element) => element.getAnimations({ subtree: true }).filter((animation) => animation.playState === "running").length,
      );
      expect(animations > 0, address).toBe(turning);
    }
  });
}
