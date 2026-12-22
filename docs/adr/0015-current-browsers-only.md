# Support the current Chrome, Firefox and Safari only

Ferrix supports the current versions of Chrome, Firefox and Safari, and Edge as a Chromium browser. Older versions are not supported. A browser feature that all three support in their current version may be used without a fallback and without a polyfill.

The browser tests run in Chromium, Firefox and WebKit, the engines of these browsers, so CI finds out when a feature behaves differently in one of them.

The components lean on the browser instead of JavaScript of our own: the dropdown menu is a popover placed with anchor positioning, and the confirmation dialog is a modal `<dialog>` opened with invoker commands (`commandfor` and `command`). All three browsers have supported these for about a year, and they keep the WASM small and the components usable before the islands run.

## Considered Options

- **The last two versions of each browser, or a share of users as with Browserslist:** wider reach, but features that arrived in the last year would need a fallback or would wait, and CI would have to test old versions as well. Ferrix is self-hosted by teams that develop software, who keep their browsers current.
- **Chromium only, as the tests ran before:** least effort in CI, but differences in Firefox and Safari would only show up with users.
- **Tests in the branded browsers instead of the engines:** Playwright can drive installed Chrome and Edge, but not Safari on any platform, only its own WebKit build. On Linux that build is close to Safari, not the same; a difference that only Safari shows is not caught.

## Consequences

- Before using a browser feature, check that the current Chrome, Firefox and Safari support it, for example in the compatibility tables of [MDN](https://developer.mozilla.org/). A feature that one of them lacks needs a fallback or waits.
- No polyfills, no CSS prefixes for old versions, no build step that lowers JavaScript or CSS for older browsers.
- A user with an older browser may find parts of the UI broken. Ferrix does not detect or warn about it.
- Every browser test runs in all three engines, in CI in one job per engine, which triples the runner minutes they take. A check that does not apply to an engine is left out there, with the reason in the test; the rest of the test still runs.
- Playwright can read the browser's own accessibility tree only from Chromium, through CDP; checks of it run in Chromium alone.
