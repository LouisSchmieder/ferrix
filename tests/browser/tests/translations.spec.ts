// In the pseudo-language `en-XA`, every text is bracketed: `[Ƒéŕŕîẋ···]`. A text without brackets did
// not come from a translation file. Development builds of the server contain the pseudo-language.
// A new page goes into `PAGES`.

import { expect, test } from "@playwright/test";

import { SERVER } from "../addresses.ts";
import { invitationLink, NO_INVITATIONS } from "../invitation.ts";
import { waitForIslands } from "../support.ts";

/** A text that a user sees or a screen reader reads, and whether it belongs to an island. */
type Text = { text: string; inIsland: boolean };

const PAGES = [
  { name: "the start page", address: () => SERVER },
  ...(NO_INVITATIONS ? [] : [{ name: "the page of an invitation", address: invitationLink }]),
];

// The browser sends it as `Accept-Language`.
test.use({ locale: "en-XA" });

for (const { name, address } of PAGES) {
  test(`no text on ${name} is hard-coded, in the page and in islands`, async ({ page }) => {
    await page.goto(address());
    await waitForIslands(page);

    const texts: Text[] = await page.evaluate(() => {
      const found: Text[] = [{ text: document.title, inIsland: false }];
      const inIsland = (element: Element | null) => element?.closest("leptos-island") != null;
      const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        const parent = node.parentElement;
        if (parent?.closest("script, style") == null && node.textContent?.trim()) {
          found.push({ text: node.textContent, inIsland: inIsland(parent) });
        }
      }
      const attributes = [
        "aria-label",
        "aria-description",
        "aria-roledescription",
        "aria-valuetext",
        "title",
        "alt",
        "placeholder",
      ];
      for (const attribute of attributes) {
        for (const element of document.body.querySelectorAll(`[${attribute}]`)) {
          found.push({ text: element.getAttribute(attribute) ?? "", inIsland: inIsland(element) });
        }
      }
      // The labels of buttons that are inputs; other inputs hold what the user typed, and the value
      // of a `<button>` is form data that is never shown.
      const buttons = 'input[type="button"], input[type="submit"], input[type="reset"]';
      for (const element of document.body.querySelectorAll<HTMLInputElement>(buttons)) {
        if (element.value.trim()) {
          found.push({ text: element.value, inIsland: inIsland(element) });
        }
      }
      return found;
    });

    expect(texts.filter((text) => text.inIsland).length, "texts in islands").toBeGreaterThan(0);
    expect(texts.filter((text) => !text.inIsland).length, "texts outside islands").toBeGreaterThan(0);
    const hardCoded = texts.filter(({ text }) => !/^\[.*\]$/s.test(text.trim()));
    expect(hardCoded, "texts that are not in the pseudo-language").toEqual([]);
  });
}
