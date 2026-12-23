// Where the tests find the server and the design book.
//
// Each run serves both on free ports of its own, so that runs in several worktrees at the same time
// each test their own build, and a server started for development is never used by mistake. The
// first process that loads this module, the one that reads `playwright.config.ts`, picks the ports
// and puts them into its environment. The workers and the web servers it starts inherit them.
//
// To test a server or design book that is already running, give its address in
// `FERRIX_TEST_SERVER` or `FERRIX_TEST_DESIGN_BOOK`, the latter with the path below.

import { createServer } from "node:net";
import { fileURLToPath } from "node:url";

/** A port that is free right now. The operating system picks it. */
function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const server = createServer();
    server.unref();
    server.on("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      server.close(() => {
        if (address !== null && typeof address === "object") {
          resolve(address.port);
        } else {
          reject(new Error("the operating system gave no port"));
        }
      });
    });
  });
}

/**
 * The port in the environment variable `name`, after choosing a free one if it is not set yet. The
 * run sets these variables itself; they are not meant to be set by hand.
 */
async function port(name: string): Promise<number> {
  process.env[name] ??= String(await freePort());
  const value = Number(process.env[name]);
  if (!Number.isInteger(value) || value < 1 || value > 65535) {
    throw new Error(`${name} is ${process.env[name]}, which is no port`);
  }
  return value;
}

/** An address given in the environment variable `name`, without a slash at the end. */
function given(name: string): string | undefined {
  const value = process.env[name];
  return value ? value.replace(/\/+$/, "") : undefined;
}

// The path below which the design book is served, as on GitHub Pages.
export const DESIGN_BOOK_PATH = "/ferrix/";

/** The address of a running server to test instead of starting one. */
export const GIVEN_SERVER = given("FERRIX_TEST_SERVER");
/** The address of a running design book to test instead of serving one, with its path. */
export const GIVEN_DESIGN_BOOK = given("FERRIX_TEST_DESIGN_BOOK");
// Below the root, the tests would no longer catch addresses that are not relative.
if (GIVEN_DESIGN_BOOK !== undefined && new URL(GIVEN_DESIGN_BOOK).pathname === "/") {
  throw new Error(`FERRIX_TEST_DESIGN_BOOK must name the path below which the design book is served, such as ${DESIGN_BOOK_PATH}`);
}

export const SERVER_PORT = GIVEN_SERVER ? undefined : await port("FERRIX_TEST_SERVER_PORT");
export const SERVER = GIVEN_SERVER ?? `http://127.0.0.1:${SERVER_PORT}`;

export const DESIGN_BOOK_PORT = GIVEN_DESIGN_BOOK ? undefined : await port("FERRIX_TEST_DESIGN_BOOK_PORT");
export const DESIGN_BOOK = GIVEN_DESIGN_BOOK ? `${GIVEN_DESIGN_BOOK}/` : `http://127.0.0.1:${DESIGN_BOOK_PORT}${DESIGN_BOOK_PATH}`;

// What `scripts/build-design-book` writes.
export const DESIGN_BOOK_DIRECTORY = fileURLToPath(new URL("../../target/design-book/", import.meta.url));
// The server that `cargo leptos build` writes, with the pseudo-language of development builds.
export const SERVER_BINARY = fileURLToPath(new URL("../../target/debug/ferrix", import.meta.url));
