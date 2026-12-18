---
status: accepted
---

# Leptos with server rendering and islands

The UI is written in Leptos so that the whole project stays in Rust. Pages are rendered on the server, and only marked islands become interactive through WASM. Large diffs stay plain HTML, and the WASM grows with interactivity instead of with the size of the app.

## Considered Options

- **Full hydration:** better documented and gives SPA navigation, but ships the whole app as WASM and hydrates every diff line. This was the fallback in case the spike in E0.3 failed.
- **Client-only SPA:** an empty page until the WASM has loaded.
- **Askama with htmx:** the leanest option; passed over in favour of Leptos.
- **TypeScript SPA (React, Svelte, Vue):** a richer ecosystem, at the cost of a second language and toolchain.

## Confirmation

The spike in E0.3 measured a highlighted diff with over 10,000 changed lines on which every line can be commented, in Chromium with 4× CPU throttling on localhost. With `content-visibility: auto` on blocks of lines, both variants stay within all limits. The table shows the slower of two test diffs, already computed and cached on the server:

| | Limit | One island per line | One island for the whole diff |
|---|---:|---:|---:|
| Diff visible | 1000 ms | 144 ms | 140 ms |
| Comment box usable | 3000 ms | 1457 ms | 870 ms |
| A click opens the comment box | 200 ms | 24 ms | 24 ms |
| Longest frame gap while scrolling | 100 ms | 40 ms | 35 ms |
| WASM and JavaScript with Brotli | | 74 KB | 52 KB |

The limit for scrolling stands for "does not hang noticeably". Without `content-visibility: auto`, both variants miss the limits for the comment box, the click and scrolling. The raw values are in the [comment on the epic](https://github.com/LouisSchmieder/ferrix/issues/3#issuecomment-7853654252). The rules for the diff view that follow from this are in [architecture.md](../architecture.md#diff-view).

## Consequences

- Every page has to work with ordinary page loads. The islands router, whose example still calls itself work in progress, may only improve on that.
- Leptos component libraries are small or inactive, so we maintain our own small component set.
- Leptos is below 1.0; upgrades cost time.
