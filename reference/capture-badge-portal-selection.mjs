// Record selection against the pinned Badge and actual, shared body-mounted React Portals.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const port = 4382;
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-badge-portal-selection"),
  optimizeDeps: { entries: ["badge-portals.html"] },
  server: { port, strictPort: true },
});
const selectedText = page => page.evaluate(() => getSelection().toString());
const wholeDocument = page => page.evaluate(() => {
  getSelection().selectAllChildren(document.body);
  return getSelection().toString().trim();
});

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  });
  const page = await browser.newPage({ viewport: { width: 550, height: 300 }, deviceScaleFactor: 1 });
  const failures = [];
  page.on("pageerror", error => failures.push(error.message));
  const reports = [];
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const policy of ["all", "none"]) {
      await page.goto(`http://127.0.0.1:${port}/badge-portals.html?style=${style}&mode=${mode}&policy=${policy}`);
      await page.getByTestId("Portal").waitFor();
      await page.evaluate(() => document.fonts.ready);
      const local = await page.getByTestId("Local").boundingBox();
      const portal = await page.getByTestId("Portal").boundingBox();
      await page.evaluate(() => document.fonts.ready);
      assert.ok(local && portal && local.y + local.height < portal.y);

      await page.mouse.click(local.x + local.width * .4, local.y + local.height / 2);
      const owner = await selectedText(page);
      assert.equal(owner, policy === "all" ? "Local" : "");
      await page.evaluate(() => getSelection().removeAllRanges());
      const y = portal.y + portal.height / 2;
      await page.mouse.move(portal.x + portal.width * .28, y);
      await page.mouse.down();
      await page.mouse.move(portal.x + portal.width * .67, y, { steps: 8 });
      await page.mouse.up();
      const detached = await selectedText(page);
      assert.equal(detached, "ort");
      await page.getByTestId("owner").evaluate(node => { node.style.userSelect = "text"; });

      const order = await wholeDocument(page);
      await page.getByTestId("swap").click();
      await page.waitForFunction(() => document.querySelector("#root main > div")?.textContent === "Tail");
      const reordered = await wholeDocument(page);
      assert.equal(order, "Local\nTail\nNested\nPortal\nSibling");
      assert.equal(reordered, "Tail\nLocal\nNested\nPortal\nSibling");
      reports.push({ style, mode, policy, owner, detached, order, reordered });
    }
  }
  assert.deepEqual(failures, []);
  const { commit } = JSON.parse(await fs.readFile(path.resolve(root, "../upstream/manifest.json"), "utf8"));
  await fs.writeFile(path.resolve(root, "../tests/fixtures/badge-portal-selection-browser.json"),
    JSON.stringify({ commit, browser: browser.version(), platform: process.platform, reports }, null, 2) + "\n");
  console.log(`Passed ${reports.length} pinned Badge Portal selection cases.`);
} finally {
  await browser?.close();
  await server.close();
}
