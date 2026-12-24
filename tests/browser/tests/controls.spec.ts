// What only a browser shows about buttons and form fields: sizes, the text area that grows, the list
// of a select, the state of a switch, and motion.

import { expect, type Locator, type Page, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { storeAppearance } from "../support.ts";

const canvas = (page: Page) => page.locator(".book-canvas");
// Not by its role: the field contains a copy of the selected choice, in WebKit with every option.
const choice = (page: Page, label: string) => canvas(page).locator("select > option", { hasText: label });
const height = async (element: Locator) => (await element.boundingBox())?.height;

const CONTROLS = ["button[type=submit]", "input:not([type=checkbox])", "select"];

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

    test(`a choice in the list of a select is at least ${touch ? 40 : 32}px high`, async ({ page, browserName }) => {
      test.skip(browserName === "firefox", "Firefox does not style the list");
      await page.goto(`${DESIGN_BOOK}select/filled/`);
      await canvas(page).getByLabel("Role").click();
      const option = choice(page, "Reader");
      await expect(option).toBeVisible();
      expect(await height(option)).toBe(touch ? 40 : 32);
    });

    for (const address of ["checkbox/empty/", "switch/off/"]) {
      test(`a tap beside the control of ${address} ${touch ? "changes" : "does not change"} it`, async ({ page }) => {
        await page.goto(DESIGN_BOOK + address);
        const control = canvas(page).locator("input");
        const box = await control.boundingBox();
        // 9px above the control, which is outside its label, too.
        await page.mouse.click((box?.x ?? 0) + (box?.width ?? 0) / 2, (box?.y ?? 0) - 9);
        await expect(control).toBeChecked({ checked: touch });
      });
    }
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
  const option = choice(page, "Maintainer");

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

/** The value of a CSS property of an element, or of its `::before`. */
const style = (element: Locator, property: string, pseudo?: string) =>
  element.evaluate(
    (element, [property, pseudo]) => getComputedStyle(element, pseudo).getPropertyValue(property ?? ""),
    [property, pseudo] as const,
  );

test("a link in running text is underlined, a quiet one only under the pointer", async ({ page }) => {
  await page.goto(`${DESIGN_BOOK}link/standard/`);
  expect(await style(canvas(page).getByRole("link"), "text-decoration-line")).toBe("underline");

  await page.goto(`${DESIGN_BOOK}link/quiet/`);
  const quiet = canvas(page).getByRole("link");
  expect(await style(quiet, "text-decoration-line")).toBe("none");
  await quiet.hover();
  expect(await style(quiet, "text-decoration-line")).toBe("underline");
});

test("the mark of a checkbox and the thumb of a switch follow the state", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto(`${DESIGN_BOOK}text-field/in-form/`);

  const checkbox = canvas(page).getByRole("checkbox");
  expect(await style(checkbox, "scale", "::before")).toMatch(/^0\b/);
  await checkbox.check();
  expect(await style(checkbox, "scale", "::before")).toMatch(/^1\b/);

  const control = canvas(page).getByRole("switch");
  const offset = async () => Number.parseFloat(await style(control, "translate", "::before")) || 0;
  expect(await offset()).toBe(0);
  await control.check();
  expect(await offset()).toBe(16);
});

test("a checked box with an error keeps the edge of an error", async ({ page }) => {
  await page.goto(`${DESIGN_BOOK}checkbox/error/`);
  const expected = await style(canvas(page).getByRole("checkbox"), "border-top-color");
  await page.goto(`${DESIGN_BOOK}checkbox/error-checked/`);
  const checkbox = canvas(page).getByRole("checkbox");
  expect(await style(checkbox, "border-top-color")).toBe(expected);
  expect(await style(checkbox, "border-top-color")).not.toBe(await style(checkbox, "background-color"));
});

test("a control that is on keeps its edge under the pointer", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto(`${DESIGN_BOOK}switch/on/`);
  const control = canvas(page).getByRole("switch");
  await control.hover();
  expect(await style(control, "border-top-color")).toBe(await style(control, "background-color"));
});

test("a long choice of a select ends in an ellipsis before the icon", async ({ page, browserName }) => {
  await page.goto(`${DESIGN_BOOK}select/long/`);
  const field = canvas(page).getByLabel("Project");
  // Firefox shows the text in the field itself, the others in a button inside.
  const text = browserName === "firefox" ? field : field.locator("button");
  expect(await style(text, "text-overflow")).toBe("ellipsis");
  expect(await style(text, "overflow-x")).not.toBe("visible");
  if (browserName !== "firefox") {
    // WebKit puts a copy of the option into the button, which cuts the text off instead.
    const cutOff = await text.evaluate((element) =>
      [element, ...element.querySelectorAll("*")].some(
        (part) => part.scrollWidth > part.clientWidth && getComputedStyle(part).textOverflow === "ellipsis",
      ),
    );
    expect(cutOff, "the text is cut off with an ellipsis").toBe(true);
    const [shown, icon] = [await text.boundingBox(), await canvas(page).locator("svg").boundingBox()];
    expect((shown?.x ?? 0) + (shown?.width ?? 0)).toBeLessThanOrEqual(icon?.x ?? 0);
  }
});

test("a click on the icon of a select reaches the field", async ({ page }) => {
  await page.goto(`${DESIGN_BOOK}select/filled/`);
  const icon = await canvas(page).locator("svg").boundingBox();
  const reached = await page.evaluate(
    ([x, y]) => document.elementFromPoint(x ?? 0, y ?? 0)?.closest("select")?.id,
    [(icon?.x ?? 0) + 8, (icon?.y ?? 0) + 8],
  );
  expect(reached).toBe("select-filled");
});

test("pressing is faster than a change of colour, and a switch slower", async ({ page, browserName }) => {
  await page.goto(`${DESIGN_BOOK}button/primary/`);
  const button = canvas(page).getByRole("button");
  expect(await style(button, "transition-property")).toMatch(/^translate, color/);
  expect(await style(button, "transition-duration")).toMatch(/^0\.1s, 0\.15s/);

  // Firefox does not style the list of a select.
  if (browserName !== "firefox") {
    await page.goto(`${DESIGN_BOOK}select/filled/`);
    const durations = await style(canvas(page).getByLabel("Role"), "transition-duration", "::picker(select)");
    expect(new Set(durations.split(", "))).toEqual(new Set(["0.2s"]));
  }

  await page.goto(`${DESIGN_BOOK}switch/off/`);
  const control = canvas(page).getByRole("switch");
  expect(await style(control, "transition-duration")).toBe("0.2s");
  expect(await style(control, "transition-duration", "::before")).toBe("0.2s");
});

for (const address of ["button/primary/", "button/secondary/", "button/danger/", "button/ghost/"]) {
  test(`${address} changes its surface under the pointer`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto(DESIGN_BOOK + address);
    const button = canvas(page).getByRole("button");
    const before = await style(button, "background-color");
    await button.hover();
    expect(await style(button, "background-color")).not.toBe(before);
  });
}

for (const { theme, edge } of [
  { theme: "standard", edge: false },
  { theme: "high-contrast", edge: true },
] as const) {
  test(`the danger button has ${edge ? "an" : "no"} edge in the theme ${theme}`, async ({ page }) => {
    await storeAppearance(page, theme, "light");
    await page.goto(`${DESIGN_BOOK}button/danger/`);
    const button = canvas(page).getByRole("button");
    const [border, text] = [await style(button, "border-top-color"), await style(button, "color")];
    expect(border === text).toBe(edge);
  });
}
