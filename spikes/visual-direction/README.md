# Visual direction spike (#88)

Throwaway drafts for choosing how Ferrix looks. The choice and the values that follow from it are recorded in #4.

Open `index.html` in a browser. `page.html?draft=a|b|c&mode=light|dark` shows one draft; without `mode` it follows the system. All three drafts share the markup in `page.html` and differ only in their stylesheet.

| Draft | Greys | Accent | Layout | Base size | Table row |
|---|---|---|---|---|---|
| A Hairline | cool slate | blue | project tabs under the header, white surfaces divided by 1px lines | 13px | 32px |
| B Panels | warm stone | violet | left sidebar, white panels on a tinted page, softer corners | 14px | 40px |
| C Ledger | pure zinc | none: "ink", near-black or near-white | narrow left rail, dark header in both modes, square corners, monospace for identifiers | 13px | 30px |

C goes past the decision "one accent colour" on purpose: it shows how it looks when only status has a hue. Each draft could take another accent.

Every draft defines its colours once with the CSS function `light-dark()`, and `color-scheme` on the root selects the variant. This would also fit the inline script from "Themes and mode" in `docs/architecture.md`: it only has to set `color-scheme`.

## Measurements

`results/contrast.md` lists every pair of text colour and background as rendered in Chromium, for each draft and mode, with its WCAG 2.2 contrast ratio. Form field borders are checked against 3:1. All pairs pass; disabled controls are exempt and listed only. `results/screenshots/` holds a full-page screenshot of each draft and mode at 1280px.

```sh
cd measure && npm ci && cd .. && node measure/run.mjs
```
