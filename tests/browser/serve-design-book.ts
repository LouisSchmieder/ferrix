// Serves the exported design book below a path, as GitHub Pages does, so that the tests also catch
// addresses that are not relative. Run with Node, which strips the types.

import { createReadStream } from "node:fs";
import { stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, sep } from "node:path";

import { DESIGN_BOOK_DIRECTORY, DESIGN_BOOK_PATH, DESIGN_BOOK_PORT } from "./addresses.ts";

const TYPES: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".wasm": "application/wasm",
};

// The file for the path of a request, or nothing if the path lies outside the design book.
function file(path: string): string | undefined {
  if (!path.startsWith(DESIGN_BOOK_PATH)) {
    return undefined;
  }
  const relative = normalize(decodeURIComponent(path.slice(DESIGN_BOOK_PATH.length)));
  if (relative.split(sep).includes("..")) {
    return undefined;
  }
  return join(DESIGN_BOOK_DIRECTORY, relative.endsWith(sep) || relative === "." ? join(relative, "index.html") : relative);
}

if (DESIGN_BOOK_PORT === undefined) {
  throw new Error("FERRIX_TEST_DESIGN_BOOK names a running design book, so there is none to serve");
}

createServer(async (request, response) => {
  const path = file(new URL(request.url ?? "/", "http://localhost").pathname);
  const found = path ? await stat(path).catch(() => undefined) : undefined;
  if (!path || !found?.isFile()) {
    response.writeHead(404).end();
    return;
  }
  response.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream" });
  createReadStream(path).pipe(response);
}).listen(DESIGN_BOOK_PORT, "127.0.0.1");
