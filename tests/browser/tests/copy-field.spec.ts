// The field with a copy button: what the button does with the clipboard, what it says about it, and
// that the value stays usable without the button.

import { expect, type Page, test } from "@playwright/test";

import { DESIGN_BOOK } from "../addresses.ts";
import { waitForIslands } from "../support.ts";

const EXAMPLE = `${DESIGN_BOOK}copy-field/link/`;
const VALUE = "https://ferrix.example/-/invitation/4f1c2a90b7de4e55a3c8";

const copyButton = (page: Page) => page.locator(".book-canvas").getByRole("button", { name: "Copy" });
const field = (page: Page) => page.locator(".book-canvas").getByLabel("Invitation link");

test("the button copies the value and says so for a moment", async ({ page, context, browserName }) => {
  // Chrome lets a page copy after a click; Chromium without a window asks, and nobody answers.
  if (browserName === "chromium") {
    await context.grantPermissions(["clipboard-write"]);
  }
  await page.goto(EXAMPLE);
  await waitForIslands(page);
  const button = copyButton(page);
  await expect(button).toHaveAccessibleDescription("Invitation link");
  // As wide as every other field, although it is an island.
  const [left, right] = [await field(page).boundingBox(), await button.boundingBox()];
  expect((right?.x ?? 0) + (right?.width ?? 0) - (left?.x ?? 0)).toBe(384);
  const icon = await button.locator("svg").innerHTML();

  await button.focus();
  await page.keyboard.press("Enter");
  const status = page.locator(".book-canvas").getByRole("status");
  await expect(status).toHaveText("Copied");
  expect(await button.locator("svg").innerHTML(), "the icon of the button").not.toBe(icon);
  await expect(button).toBeFocused();

  await expect(status).toBeEmpty();
  expect(await button.locator("svg").innerHTML(), "the icon of the button").toBe(icon);

  // Pasting shows what the clipboard contains in every engine, also where a page may not read it.
  await page.goto(`${DESIGN_BOOK}text-area/empty/`);
  const target = page.locator(".book-canvas").getByLabel("Description");
  await target.focus();
  await page.keyboard.press("ControlOrMeta+V");
  await expect(target).toHaveValue(VALUE);
});

test.describe("with a clipboard that the test controls", () => {
  test.beforeEach(async ({ page }) => {
    await page.addInitScript(() => {
      Clipboard.prototype.writeText = () =>
        document.documentElement.dataset.refuse === undefined
          ? Promise.resolve()
          : Promise.reject(new DOMException("refused", "NotAllowedError"));
    });
    await page.goto(EXAMPLE);
    await waitForIslands(page);
    await copyButton(page).click();
    await expect(page.locator(".book-canvas").getByRole("status")).toHaveText("Copied");
  });

  test("a second click confirms for the whole time again", async ({ page }) => {
    // Measured in the page, so that a slow machine changes nothing. The clock of Playwright does not
    // work here: its timers have numbers that are too large for WASM, which then cannot stop them.
    const status = page.locator(".book-canvas").getByRole("status");
    await status.evaluate((element) => {
      new MutationObserver(() => {
        element.setAttribute(element.textContent ? "data-shown" : "data-emptied", String(performance.now()));
      }).observe(element, { childList: true, characterData: true, subtree: true });
    });
    await page.waitForTimeout(1000);
    await copyButton(page).click();
    await expect(status).toHaveAttribute("data-shown");
    await expect(status).toBeEmpty();
    const time = async (name: string) => Number(await status.getAttribute(name));
    // 2 seconds, or 1 if the timer of the first click still ran.
    expect((await time("data-emptied")) - (await time("data-shown"))).toBeGreaterThan(1700);
  });

  test("a refusal takes back an earlier confirmation", async ({ page }) => {
    await page.evaluate(() => {
      document.documentElement.dataset.refuse = "";
    });
    await copyButton(page).click();
    await expect(field(page)).toBeFocused();
    // Read once: a retry would wait until the timer of the first click empties it.
    expect(await page.locator(".book-canvas").getByRole("status").textContent()).toBe("");
  });
});

const REFUSALS = [
  {
    name: "the browser refuses to copy",
    script: () => {
      Clipboard.prototype.writeText = () => Promise.reject(new DOMException("refused", "NotAllowedError"));
    },
  },
  {
    // As over plain HTTP, where `navigator.clipboard` does not exist either.
    name: "the page is not secure",
    script: () => {
      Object.defineProperty(window, "isSecureContext", { value: false });
      Object.defineProperty(navigator, "clipboard", { value: undefined });
    },
  },
];

for (const { name, script } of REFUSALS) {
  test(`the button selects the value if ${name}`, async ({ page }) => {
    await page.addInitScript(script);
    await page.goto(EXAMPLE);
    await waitForIslands(page);

    await copyButton(page).click();
    await expect(field(page)).toBeFocused();
    const selected = await field(page).evaluate((element: HTMLInputElement) =>
      element.value.slice(element.selectionStart ?? 0, element.selectionEnd ?? 0),
    );
    expect(selected).toBe(VALUE);
    await expect(page.locator(".book-canvas").getByRole("status")).toBeEmpty();
  });
}

test.describe("without JavaScript", () => {
  test.use({ javaScriptEnabled: false });

  test("the value is shown without the button", async ({ page }) => {
    await page.goto(EXAMPLE);

    await expect(field(page)).toHaveValue(VALUE);
    await expect(field(page)).not.toBeEditable();
    await expect(page.locator(".book-canvas button")).toBeHidden();
  });
});
