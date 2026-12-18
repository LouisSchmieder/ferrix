# Islands spike (#74)

Throwaway code that measures Leptos islands with a diff of 10,000 changed lines. The limits and the results are in #3.

- Variant A (`/a/...`): one island per line. Variant B (`/b/...`): one island for the whole diff.
- `?lazy` adds `content-visibility: auto` to blocks of up to 50 lines. `?cold` skips the cache of computed diffs.
- `./build` builds the server and one WASM bundle per variant; run `npm ci` in `measure/` first.
- `measure/all` runs all measurements, `measure/every-line.mjs` opens a comment box on every line.

## Highlighters (#75)

The server and `bench-highlight` are built with one highlighter each, chosen by a feature: `syntect-onig`, `syntect-fancy`, `arborium-few` (languages of the test files), `arborium-common` (34 languages) or `arborium-all`. Without one, the code is only escaped.

- `measure/highlighters` measures clean builds, binary size, time and server memory.
- `./check-licenses` checks each highlighter against the `deny.toml` of Ferrix.
- `results/highlighter-grammar-licenses.tsv` compares the license each `arborium` grammar declares with the one GitHub detects upstream; `?` means the source is not on GitHub.
- `arborium-common` was measured right after the others, in a run of its own.

## Test files

`testdata/` is created by `./fetch-testdata`. Git stores it with LF; `checker.ts` has CRLF upstream, which changes neither the diff nor the HTML:

| Diff | Source | License |
|---|---|---|
| `multi` | [Tauri](https://github.com/tauri-apps/tauri), `tauri-v2.5.0` to `tauri-v2.8.0` | Apache-2.0 or MIT |
| `single` | [TypeScript](https://github.com/microsoft/TypeScript), `src/compiler/checker.ts`, `v5.3.2` to `v5.9.2` | Apache-2.0 |

`results/` holds every single run. `chromium-4x-lazy.json` comes from an earlier start of `measure/all` that was cancelled after this part; the other files were recorded about 15 minutes later with the same build.
