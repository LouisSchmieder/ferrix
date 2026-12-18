// Opens a comment box on every line. Usage: node every-line.mjs <path>...
import { chromium } from "playwright";
import { origin, startServer } from "./common.mjs";

const server = await startServer();
const browser = await chromium.launch({ channel: "chromium" });
try {
  for (const path of process.argv.slice(2)) {
    const page = await browser.newPage();
    page.setDefaultTimeout(180_000);
    await page.goto(origin + path);
    await page.waitForFunction(() => {
      const last = [...document.querySelectorAll(".c")].at(-1);
      last.click();
      return last.closest(".l").querySelector("textarea");
    });
    const [lines, boxes] = await page.evaluate(async () => {
      for (const button of document.querySelectorAll(".c")) button.click();
      await new Promise((done) => setTimeout(done, 1000));
      const rows = [...document.querySelectorAll(".l")];
      return [rows.length, rows.filter((row) => row.querySelectorAll("textarea").length === 1).length];
    });
    // Closing one box leaves the others open.
    await page.locator(".box button[type=button]").first().click();
    const left = await page.locator("textarea").count();
    console.log(`${path}: ${boxes} of ${lines} lines open a comment box, ${left} left after closing one`);
    if (boxes !== lines || left !== lines - 1) process.exitCode = 1;
    await page.close();
  }
} finally {
  await browser.close();
  await server.stop();
}
