// The confirmation dialog with the keyboard alone, at its examples in the design book. The modal
// `<dialog>` of the browser does the work, so these tests guard the markup that makes it do so.

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { MODES, storeAppearance, THEMES, waitForIslands } from "../support.ts";

// The rules of WCAG 2.2 up to level AA, as in `accessibility.spec.ts`.
const WCAG_22_AA = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

/** Opens the page of an example; `accessibility.spec.ts` checks it with the dialog closed. */
async function openExample(page: Page, example = "danger"): Promise<void> {
  await page.goto(`${DESIGN_BOOK}confirm-dialog/${example}/`);
  await waitForIslands(page);
}

test("the dialog opens on cancel and closes with Escape back to its button", async ({ page }) => {
  await openExample(page);
  const trigger = page.getByRole("button", { name: "Delete project" });
  const dialog = page.getByRole("dialog", { name: "Delete acme/backend?" });
  await trigger.focus();

  await page.keyboard.press("Enter");
  await expect(dialog).toBeVisible();
  await expect(dialog).toHaveAccessibleDescription(/cannot be undone/);
  await expect(dialog.getByRole("button", { name: "Cancel" })).toBeFocused();

  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(trigger).toBeFocused();
});

// The modal dialog makes the rest of the page inert. After its last button, a browser such as Chromium
// may let Tab leave the page for its own controls, as the HTML standard allows, where the document
// shows the focus on `<body>`; the next Tab comes back to the dialog.
test("the focus stays inside the open dialog", async ({ page }) => {
  await openExample(page);
  await page.getByRole("button", { name: "Delete project" }).focus();
  await page.keyboard.press("Enter");
  const dialog = page.getByRole("dialog");
  await expect(dialog).toBeVisible();

  const focused: string[] = [];
  for (const key of ["Tab", "Tab", "Tab", "Tab", "Shift+Tab", "Shift+Tab", "Shift+Tab", "Shift+Tab"]) {
    await page.keyboard.press(key);
    focused.push(
      await dialog.evaluate((element) => {
        const active = document.activeElement;
        if (active === null || active === document.body) return "browser";
        return element.contains(active) ? (active.textContent ?? "") : `outside: ${active.outerHTML}`;
      }),
    );
  }
  // Nothing outside the dialog, and both buttons in both directions.
  expect(focused.filter((entry) => entry.startsWith("outside"))).toEqual([]);
  const buttons = ["Cancel", "Delete project"];
  expect(focused.slice(0, 4), "with Tab").toEqual(expect.arrayContaining(buttons));
  expect(focused.slice(4), "with Shift+Tab").toEqual(expect.arrayContaining(buttons));
});

test("cancel closes the dialog and returns the focus", async ({ page }) => {
  await openExample(page);
  const trigger = page.getByRole("button", { name: "Delete project" });
  await trigger.focus();
  await page.keyboard.press("Enter");

  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(trigger).toBeFocused();
});

test("confirming posts the form", async ({ page }) => {
  await openExample(page);
  await page.getByRole("button", { name: "Delete project" }).focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Tab");
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("button", { name: "Delete project" })).toBeFocused();

  const request = page.waitForRequest((request) => request.method() === "POST");
  await page.keyboard.press("Enter");
  expect(new URL((await request).url()).pathname).toBe(new URL(page.url()).pathname);
  await expect(page).toHaveURL(/#deleted$/);
});

// Its contents are hidden while it is closed, so `accessibility.spec.ts` cannot check them.
const VARIANTS = [
  { example: "danger", trigger: "Delete project" },
  { example: "standard", trigger: "Close merge request" },
];

for (const { example, trigger } of VARIANTS) {
  for (const theme of THEMES) {
    for (const mode of MODES) {
      test(`the open dialog of ${example} passes axe in the theme ${theme}, ${mode}`, async ({ page }) => {
        await storeAppearance(page, theme, mode);
        await openExample(page, example);
        await page.getByRole("button", { name: trigger }).click();
        await expect(page.getByRole("dialog")).toBeVisible();

        const results = await new AxeBuilder({ page }).withTags(WCAG_22_AA).analyze();
        expect(results.violations.map((violation) => violation.id), "axe violations").toEqual([]);
      });
    }
  }
}
