// Opens the page of a running server in each locale, clicks the island's button twice and prints
// the texts before hydration, after hydration and after the clicks, plus console errors.
// Usage: node browser.mjs http://127.0.0.1:3089 en de
import { chromium } from 'playwright';

const [url, ...locales] = process.argv.slice(2);
const ids = ['signed-in', 'open', 'opened', 'lines', 'failed', 'finished', 'duration'];
const browser = await chromium.launch();
const results = {};
for (const locale of locales) {
  const context = await browser.newContext({ locale });
  const page = await context.newPage();
  const problems = [];
  page.on('console', (message) => {
    if (['error', 'warning'].includes(message.type())) problems.push(message.text());
  });
  page.on('pageerror', (error) => problems.push(String(error)));
  const texts = () =>
    page.evaluate(
      (ids) => Object.fromEntries(ids.map((id) => [id, document.getElementById(id)?.textContent])),
      ids,
    );
  const response = await page.goto(url, { waitUntil: 'commit' });
  const html = await response.text();
  await page.waitForLoadState('networkidle');
  const hydrated = await texts();
  await page.click('button');
  await page.click('button');
  await page.waitForFunction(() => /(^|\D)3\D/.test(document.getElementById('failed').textContent));
  const clicked = await texts();
  results[locale] = {
    server: Object.fromEntries(
      ids.map((id) => {
        const match = html.match(new RegExp(`id="${id}"[^>]*>(.*?)</p>`));
        return [id, match?.[1].replace(/<!--.*?-->|<!>/g, '')];
      }),
    ),
    hydrated,
    afterTwoClicks: clicked,
    console: problems,
  };
  await context.close();
}
await browser.close();
console.log(JSON.stringify(results, null, 2));
