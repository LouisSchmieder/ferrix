---
status: accepted, to be confirmed by E0.3
---

# Leptos with server rendering and islands

The UI is written in Leptos so that the whole project stays in Rust. Pages are rendered on the server, and only marked islands become interactive through WASM. Large diffs stay plain HTML, and the WASM grows with interactivity instead of with the size of the app.

## Considered Options

- **Full hydration:** better documented and gives SPA navigation, but ships the whole app as WASM and hydrates every diff line. This is the fallback if the spike in E0.3 fails.
- **Client-only SPA:** an empty page until the WASM has loaded.
- **Askama with htmx:** the leanest option; passed over in favour of Leptos.
- **TypeScript SPA (React, Svelte, Vue):** a richer ecosystem, at the cost of a second language and toolchain.

## Consequences

- Every page has to work with ordinary page loads. The islands router, whose example still calls itself work in progress, may only improve on that.
- Leptos component libraries are small or inactive, so we maintain our own small component set.
- Leptos is below 1.0; upgrades cost time.
