// Records HTML sizes and server memory. Usage: node server.mjs <path>...
// Every path gets a fresh server. Peaks are VmHWM, reset before each step.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { brotliCompressSync, constants } from "node:zlib";
import { get, root, startServer } from "./common.mjs";

const results = {};
const brotli = (html, quality) =>
  brotliCompressSync(html, { params: { [constants.BROTLI_PARAM_QUALITY]: quality } }).length;

async function steps(path, cold) {
  const server = await startServer();
  const memory = (key) =>
    Number(readFileSync(`/proc/${server.pid}/status`, "utf8").match(new RegExp(`${key}:\\s+(\\d+)`))[1]) / 1024;
  const peak = async (requests) => {
    writeFileSync(`/proc/${server.pid}/clear_refs`, "5");
    await Promise.all(Array.from({ length: requests }, () => get(path + (cold ? "?cold" : ""))));
    return memory("VmHWM");
  };
  const result = { started: memory("VmRSS") };
  if (!cold) {
    const html = await get(path);
    Object.assign(result, { html: html.length, brotli5: brotli(html, 5), brotli11: brotli(html, 11) });
    result.idle = memory("VmRSS");
  }
  result.peak1 = await peak(1);
  result.peak10 = await peak(10);
  result.after = memory("VmRSS");
  await server.stop();
  result.log = server.lines.split("\n").slice(1, 3);
  return result;
}

for (const path of process.argv.slice(2)) {
  results[path] = { cached: await steps(path, false), cold: await steps(path, true) };
  console.log(path, results[path]);
}
mkdirSync(`${root}/results`, { recursive: true });
writeFileSync(`${root}/results/${process.env.LABEL ?? "islands"}-server.json`, JSON.stringify(results, null, 1));
