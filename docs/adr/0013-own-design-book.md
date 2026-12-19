# Our own design book instead of Storybook

Every component is shown with its variants and states in a **design book**, a website of our own. The crate `ferrix-design-book` renders it with Leptos, like the product, and exports it as static files, which are deployed to GitHub Pages. It is separate from any instance, and the binary `ferrix` contains nothing of it.

The components stay in `ferrix-web`, and the design book loads the same CSS and WASM as the product. What it shows is therefore what users get, and the components can be tested there without a server or a database.

## Considered Options

- **The tool Storybook:** widely used and rich in features. We would have to build and maintain the rendering of server-rendered Leptos components in it, and it needs a second toolchain in JavaScript.
- **`leptos_forge`:** made for Leptos, but hardly used: 16 downloads in 90 days when we decided in December 2026, and its last release was in October 2025.

## Consequences

- Islands that call server functions do not work in the design book, because it has no server.
- We build and maintain navigation, examples and export ourselves.
- The website is public, also while the repository is private.
