// Measures the limits of #3.
// Usage: node browser.mjs <chromium|firefox> <runs> <CPU throttling> <path>...
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { chromium, firefox } from "playwright";
import { get, median, origin, root, startServer } from "./common.mjs";

const [browserName, runs, throttling, ...paths] = process.argv.slice(2);
const LIMITS = { visible: 1000, usable: 3000, click: 200, scrollGap: 100 };

// Runs in the page before any of its own code.
function instrument() {
  const m = (window.m = { longTasks: [] });
  const observe = (type, callback) => {
    if (PerformanceObserver.supportedEntryTypes.includes(type)) {
      new PerformanceObserver((list) => list.getEntries().forEach(callback)).observe({ type, buffered: true });
    }
  };
  observe("element", (entry) => (m.firstLine = entry.renderTime || entry.startTime));
  observe("longtask", (entry) => m.longTasks.push([Math.round(entry.startTime), Math.round(entry.duration)]));

  // Usable: a click on the last line, the last one to be hydrated, opens its comment box.
  document.addEventListener("DOMContentLoaded", () => {
    m.parsed = performance.now();
    const button = [...document.getElementsByClassName("c")].at(-1);
    const attempt = () => {
      button.click();
      setTimeout(() => {
        if (button.closest(".l").querySelector("textarea")) m.usable = performance.now();
        else attempt();
      }, 5);
    };
    attempt();
  });

  // Click: from the input event to the frame after the one that contains the comment box.
  window.addEventListener("click", (event) => {
    if (!event.isTrusted || !event.target.matches(".c")) return;
    m.click = null;
    const row = event.target.closest(".l");
    const check = () => {
      if (!row.querySelector("textarea")) return requestAnimationFrame(check);
      const { port1, port2 } = new MessageChannel();
      port1.onmessage = () => (m.click = performance.now() - event.timeStamp);
      port2.postMessage(0);
    };
    requestAnimationFrame(check);
  }, true);

  // Resolves once three more frames were produced, so the work caused before is done.
  m.settled = async () => {
    for (let frame = 0; frame < 3; frame++) await new Promise(requestAnimationFrame);
    await new Promise((done) => setTimeout(done));
  };

  m.recordFrames = () => {
    const gaps = [];
    let last = performance.now();
    let running = true;
    const frame = () => {
      const now = performance.now();
      gaps.push(now - last);
      last = now;
      if (running) requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
    return () => { running = false; return gaps; };
  };
}

async function run(browser, path) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  page.setDefaultTimeout(180_000);
  const errors = [];
  page.on("pageerror", (error) => errors.push(String(error)));
  page.on("console", (message) => ["error", "warning"].includes(message.type()) && errors.push(message.text()));
  if (throttling > 1) {
    const session = await context.newCDPSession(page);
    await session.send("Emulation.setCPUThrottlingRate", { rate: Number(throttling) });
  }
  await page.addInitScript(instrument);
  await page.goto(origin + path);
  await page.waitForFunction(() => window.m.usable);
  const load = await page.evaluate(() => {
    const navigation = performance.getEntriesByType("navigation")[0];
    const longest = Math.max(0, ...m.longTasks.map(([, duration]) => duration));
    const paint = performance.getEntriesByName("first-contentful-paint")[0]?.startTime;
    return {
      firstByte: navigation.responseStart, firstPaint: paint, firstLine: m.firstLine,
      visible: m.firstLine ?? paint, parsed: m.parsed, usable: m.usable, longestTask: longest,
      elements: document.getElementsByTagName("*").length,
    };
  });

  // Real input on lines at the start, in the middle and at the end.
  const count = await page.locator(".c").count();
  const clicks = [];
  for (const share of [0, 0.25, 0.5, 0.75, 0.999]) {
    const button = page.locator(".c").nth(Math.floor((count - 2) * share));
    await button.evaluate((element) => element.scrollIntoView({ block: "center" }));
    await page.evaluate(() => m.settled());
    const box = await button.boundingBox();
    await page.mouse.click(box.x + box.width / 2, box.y + 10);
    await page.waitForFunction(() => window.m.click);
    clicks.push(await page.evaluate(() => m.click));
  }
  const textarea = page.locator("textarea").first();
  await textarea.click();
  await page.keyboard.type("Hello");
  if ((await textarea.inputValue()) !== "Hello") errors.push("typing into the comment box failed");

  // Fast scrolling with the wheel, then a jump to each end.
  await page.evaluate(() => { scrollTo(0, 0); return m.settled(); });
  await page.mouse.move(700, 450);
  await page.evaluate(() => { m.stop = m.recordFrames(); });
  for (let step = 0; step < 100; step++) {
    await page.mouse.wheel(0, 1500);
    await page.waitForTimeout(16);
  }
  const scrolled = await page.evaluate(() => scrollY);
  const wheel = await page.evaluate(() => { const gaps = m.stop(); m.stop = m.recordFrames(); return gaps; });
  for (const end of ["document.body.scrollHeight", "0"]) {
    await page.evaluate(`scrollTo(0, ${end}); m.settled()`);
  }
  const jump = await page.evaluate(() => m.stop());
  const gaps = [...wheel, ...jump].sort((a, b) => a - b);
  await context.close();
  return {
    ...load, click: Math.max(...clicks), clicks, scrolled,
    wheelGap: Math.max(...wheel), jumpGap: Math.max(...jump),
    load: readFileSync("/proc/loadavg", "utf8").split(" ")[0],
    scrollGap: gaps.at(-1), scrollP95: gaps[Math.floor(gaps.length * 0.95)], frames: gaps.length, errors,
  };
}

const server = await startServer();
const browser = browserName === "firefox"
  ? await firefox.launch()
  : await chromium.launch({ channel: "chromium" });
const results = { browser: `${browserName} ${browser.version()}`, throttling: Number(throttling), pages: {} };
const columns = ["firstByte", "visible", "parsed", "usable", "longestTask", "click", "wheelGap", "jumpGap", "scrollGap", "scrollP95"];
console.log(`${results.browser}, ${throttling}x, median of ${runs}\n| page | ${columns.join(" | ")} | within limits |`);
console.log(`|---|${columns.map(() => "---:|").join("")}---|`);
try {
  for (const path of paths) await get(path); // fills the cache
  await run(browser, paths[0]); // discarded: the first page after the start of a browser is slower
  for (const path of paths) {
    const all = [];
    for (let index = 0; index < runs; index++) all.push(await run(browser, path));
    const medians = Object.fromEntries(columns.map((column) => [column, median(all.map((one) => one[column]))]));
    results.pages[path] = { medians, runs: all };
    const exceeded = Object.keys(LIMITS).filter((key) => !(medians[key] <= LIMITS[key]));
    const cells = columns.map((column) => medians[column]?.toFixed(0) ?? "n/a");
    console.log(`| ${path} | ${cells.join(" | ")} | ${exceeded.length ? `no: ${exceeded}` : "yes"} |`);
    const errors = new Set(all.flatMap((one) => one.errors));
    if (errors.size) console.log("errors:", [...errors]);
  }
} finally {
  await browser.close();
  await server.stop();
}
mkdirSync(`${root}/results`, { recursive: true });
const name = `${browserName}-${throttling}x-${process.env.LABEL ?? "islands"}`;
writeFileSync(`${root}/results/${name}.json`, JSON.stringify(results, null, 1));
