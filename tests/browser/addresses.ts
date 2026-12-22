// Where the tests find the server and the design book. The ports differ from those of a server
// started for development, so that the tests do not use it by mistake.

import { fileURLToPath } from "node:url";

export const SERVER_PORT = 3100;
export const SERVER = `http://127.0.0.1:${SERVER_PORT}`;

export const DESIGN_BOOK_PORT = 3101;
// The path below which the design book is served, as on GitHub Pages.
export const DESIGN_BOOK_PATH = "/ferrix/";
export const DESIGN_BOOK = `http://127.0.0.1:${DESIGN_BOOK_PORT}${DESIGN_BOOK_PATH}`;

// What `scripts/build-design-book` writes.
export const DESIGN_BOOK_DIRECTORY = fileURLToPath(new URL("../../target/design-book/", import.meta.url));
// The server that `cargo leptos build` writes, with the pseudo-language of development builds.
export const SERVER_BINARY = fileURLToPath(new URL("../../target/debug/ferrix", import.meta.url));
