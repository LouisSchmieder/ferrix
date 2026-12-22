# Translate on the server, islands get texts as props

Pages translate with `leptos_i18n` on the server. Islands get translated texts as props and contain no translation library. The feature `islands` of `leptos_i18n` is not used.

Only the server knows keys, plural rules and formatting, so the library stays replaceable: an update that breaks `leptos_i18n`, or its end, affects only server code. Islands receive only the texts they need by construction, and no formatter ever weighs on the WASM.

## Considered Options

- **`leptos_i18n` in islands, with its feature `islands`:** islands could compute plurals and dates themselves. The feature is experimental, and the [spike in #89](https://github.com/LouisSchmieder/ferrix/issues/4#issuecomment-7950168917) measured 48 KB of WASM and JavaScript with Brotli at best, 93 KB as soon as a text anywhere contains a date, and 197 KB with the ICU data of all locales, against a budget of 150 KB. Smaller data needs `datagen`, which downloads CLDR during the build.
- **`leptos-fluent`:** about a tenth of the downloads, and we found no documentation on islands. Not examined.

## Consequences

- Every island text is a prop the server fills: one texts struct per island, such as `PipelineTexts`, passed as a single prop and built in one place on the server.
- An island cannot compute a new plural or date itself. Such texts come from the server, usually in the response of the server action that changed them. If an island ever has to format by itself, the browser's `Intl` API through `js-sys` adds no ICU data; this was not measured.
- The compiler does not stop a hard-coded literal in an island. Review has to, unless a check is added later.
- `leptos_i18n_build` generates the module `i18n` as code. It contains functions that Ferrix does not use and two `expect` on fixed language names. `build.rs` gives this module, and only it, an `allow` for `dead_code`, `unused_imports` and `clippy::expect_used`: the one exception to the rule that no lint is silenced in production code.
- `leptos_i18n_build` only warns about missing keys, so `build.rs` parses the files again with `leptos_i18n_parser` and fails on every warning. That crate makes no stability promise for this API.
