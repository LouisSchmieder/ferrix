// Answers every request on the ports the tests used to share, 3100 and 3101, with 200. CI starts it
// before the tests: if they ever take fixed ports again, or test a server that already listens,
// Playwright stops with "already used" or the tests see this page and fail.

import { createServer } from "node:http";

for (const port of [3100, 3101]) {
  createServer((_request, response) => {
    response.writeHead(200, { "content-type": "text/html; charset=utf-8" }).end("<!doctype html><title>Decoy</title><p>Decoy");
  }).listen(port, "127.0.0.1");
}
