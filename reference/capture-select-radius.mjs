import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { createServer } from "vite";
import { chromium } from "playwright-core";
const root = import.meta.dirname;
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs") });
let browser;
try {
  await server.listen();
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true });
  const page = await browser.newPage({ viewport: { width: 1040, height: 1100 } });
  const evidence = [];
  for (const style of ["nova", "vega"]) {
    await page.goto(`http://127.0.0.1:4185/?scene=selects&style=${style}`, { waitUntil: "networkidle" });
    for (const radius of [0, 10, 20]) {
      const rows = await page.evaluate(({ style, radius }) => {
        // Radius is a global theme input: dependent custom properties resolve at :root.
        document.documentElement.style.setProperty("--radius", `${radius}px`);
        for (const scope of document.querySelectorAll(`.style-${style}`)) scope.style.setProperty("--radius", `${radius}px`);
        return ["default", "small"].map(size => ({ style, radius, size, computed: parseFloat(getComputedStyle(document.querySelector(`[data-testid="light-${size}-trigger"]`)).borderRadius) }));
      }, { style, radius });
      evidence.push(...rows);
    }
  }
  assert.equal(evidence.length, 12);
  await fs.writeFile(path.join(root, "../tests/fixtures/select-radius-browser.json"), JSON.stringify(evidence, null, 2) + "\n");
  console.log("12 actual official Select radius/size/style readings captured");
} finally {
  await browser?.close();
  await server.close();
}
