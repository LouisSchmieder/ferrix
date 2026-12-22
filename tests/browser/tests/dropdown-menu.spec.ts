// The dropdown menu with the keyboard alone, at its example in the design book. The popover of the
// browser does the work, so these tests guard the markup that makes it do so.

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { MODES, storeAppearance, THEMES, waitForIslands } from "../support.ts";

// The rules of WCAG 2.2 up to level AA, as in `accessibility.spec.ts`.
const WCAG_22_AA = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

/**
 * Whether screen readers hear the button as expanded. The browser derives it from the popover, without
 * an attribute in the page, so it is read from its accessibility tree. Only Chromium lets Playwright
 * read that tree, so the other browsers do not check it.
 */
async function expanded(page: Page, name: string): Promise<unknown> {
  const session = await page.context().newCDPSession(page);
  const { root } = await session.send("DOM.getDocument");
  const { nodes } = await session.send("Accessibility.queryAXTree", {
    nodeId: root.nodeId,
    accessibleName: name,
    role: "button",
  });
  await session.detach();
  expect(nodes, `buttons named ${name}`).toHaveLength(1);
  return nodes[0]?.properties?.find((property) => property.name === "expanded")?.value.value;
}

/** Opens the example; `accessibility.spec.ts` checks it closed. */
async function openExample(page: Page): Promise<void> {
  await page.goto(`${DESIGN_BOOK}dropdown-menu/links/`);
  await waitForIslands(page);
}

test("the menu opens, moves, and closes with Escape back to its button", async ({ page, browserName }) => {
  await openExample(page);
  const button = page.getByRole("button", { name: "Project", exact: true });
  const menu = page.getByRole("list").filter({ has: page.getByRole("link", { name: "Settings" }) });
  const chromium = browserName === "chromium";
  await button.focus();
  if (chromium) expect(await expanded(page, "Project")).toBe(false);
  await expect(menu).toBeHidden();

  await page.keyboard.press("Enter");
  await expect(menu).toBeVisible();
  if (chromium) expect(await expanded(page, "Project")).toBe(true);

  // The entries follow the button, in their order.
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Settings" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Members" })).toBeFocused();

  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(button).toBeFocused();
});

test("an entry is chosen with Enter", async ({ page }) => {
  await openExample(page);
  await page.getByRole("button", { name: "Project", exact: true }).focus();
  await page.keyboard.press("Space");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Webhooks" })).toBeFocused();

  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#webhooks$/);
});

test("the menu opens below its button, aligned with it", async ({ page }) => {
  await openExample(page);
  const button = page.getByRole("button", { name: "Project", exact: true });
  await button.click();
  const list = page.getByRole("list").filter({ has: page.getByRole("link", { name: "Settings" }) });
  await expect(list).toBeVisible();

  const buttonBox = await button.boundingBox();
  const listBox = await list.boundingBox();
  expect(buttonBox).not.toBeNull();
  expect(listBox).not.toBeNull();
  if (buttonBox === null || listBox === null) return;
  expect(listBox.y).toBeGreaterThanOrEqual(buttonBox.y + buttonBox.height);
  expect(listBox.y).toBeLessThan(buttonBox.y + buttonBox.height + 16);
  expect(Math.abs(listBox.x - buttonBox.x)).toBeLessThan(16);
});

// Its contents are hidden while it is closed, so `accessibility.spec.ts` cannot check them.
for (const theme of THEMES) {
  for (const mode of MODES) {
    test(`the open menu passes axe in the theme ${theme}, ${mode}`, async ({ page }) => {
      await storeAppearance(page, theme, mode);
      await openExample(page);
      await page.getByRole("button", { name: "Project", exact: true }).click();
      await expect(page.getByRole("link", { name: "Settings" })).toBeVisible();

      const results = await new AxeBuilder({ page }).withTags(WCAG_22_AA).analyze();
      expect(results.violations.map((violation) => violation.id), "axe violations").toEqual([]);
    });
  }
}
