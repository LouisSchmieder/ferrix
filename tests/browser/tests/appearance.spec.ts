// A stored theme and mode apply from the first paint: the script in the `<head>` sets them before the
// browser creates the `<body>`, which nothing can be painted without, and without the WASM.

import { expect, test } from "@playwright/test";

import { DESIGN_BOOK, SERVER } from "../addresses.ts";
import { storeAppearance } from "../support.ts";

/** What the page recorded about the attributes of `<html>` until the `<body>` existed. */
type BeforeBody = { bodyCreated: boolean; theme: string | null; mode: string | null };

const PAGES = [
  { name: "the start page", address: SERVER },
  { name: "the design book", address: DESIGN_BOOK },
];

for (const { name, address } of PAGES) {
  test(`a stored theme and mode apply to ${name} from the first paint`, async ({ page }) => {
    await storeAppearance(page, "high-contrast", "dark");
    // Records the changes to the document in their order, from before the first byte of the page.
    await page.addInitScript(() => {
      const before: BeforeBody = { bodyCreated: false, theme: null, mode: null };
      (window as unknown as { beforeBody: BeforeBody }).beforeBody = before;
      new MutationObserver((records, observer) => {
        for (const record of records) {
          const target = record.target as Element;
          if (record.type === "attributes" && target === document.documentElement) {
            const value = target.getAttribute(record.attributeName ?? "");
            if (record.attributeName === "data-theme") before.theme = value;
            if (record.attributeName === "data-mode") before.mode = value;
          }
          if ([...record.addedNodes].some((node) => node.nodeName === "BODY")) {
            before.bodyCreated = true;
            observer.disconnect();
            return;
          }
        }
      }).observe(document, {
        subtree: true,
        childList: true,
        attributeFilter: ["data-theme", "data-mode"],
      });
    });
    // Without JavaScript files and WASM, only the script in the page itself can apply them.
    await page.route(/\.(js|wasm)$/, (route) => route.abort());

    await page.goto(address);

    const before = await page.evaluate(
      () => (window as unknown as { beforeBody: BeforeBody }).beforeBody,
    );
    expect(before).toEqual({ bodyCreated: true, theme: "high-contrast", mode: "dark" });
    // The page of the theme with high contrast in dark mode.
    await expect(page.locator("body")).toHaveCSS("background-color", "rgb(0, 0, 0)");
  });
}
