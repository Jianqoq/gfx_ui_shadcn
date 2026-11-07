import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = import.meta.dirname;
const artifacts = path.resolve(root, "../artifacts");
const parts = ["card", "header", "title", "description", "action", "details", "content", "body", "footer", "continue"];

async function capture(page, style, mode, port, optical) {
  const errors = [];
  const recordError = error => errors.push(error.message);
  page.on("pageerror", recordError);
  await page.goto(`http://127.0.0.1:${port}/?scene=card-structure&style=${style}&mode=${mode}`);
  await page.getByTestId("title").waitFor();
  if (optical === "none") {
    await page.locator("main").evaluate(el => { el.style.fontOpticalSizing = "none"; });
  }
  await page.evaluate(() => document.fonts.ready);
  assert.equal(await page.evaluate(() => document.compatMode), "CSS1Compat");
  assert.equal(await page.getByRole("heading", { name: "Saved workspace" }).count(), 0);
  const owners = await Promise.all(parts.map(id => page.getByTestId(id).elementHandle()));
  const suffix = optical === "none" ? "-optical-none" : "";
  const file = path.join(artifacts, `browser-card-structure-${style}-${mode}${suffix}`);
  const phases = {};
  for (const phase of ["initial", "expanded", "hidden", "restored"]) {
    if (phase !== "initial") await page.getByTestId("cycle").click();
    for (const [index, owner] of owners.entries()) {
      assert.equal(await owner.evaluate((el, id) => el === document.querySelector(`[data-testid="${id}"]`), parts[index]), true);
    }
    const result = await page.evaluate(parts => {
      const node = id => document.querySelector(`[data-testid="${id}"]`);
      const box = id => {
        const element = node(id);
        if (!element.getClientRects().length) return null;
        const { x, y, width, height } = element.getBoundingClientRect();
        return [x, y, width, height];
      };
      const card = getComputedStyle(node("card"));
      const title = getComputedStyle(node("title"));
      const text = document.createRange();
      text.selectNodeContents(node("title"));
      return {
        layout: Object.fromEntries(parts.map(id => [id, box(id)])),
        padding: [parseFloat(card.paddingTop), parseFloat(card.paddingBottom)],
        titleSize: parseFloat(title.fontSize),
        titleAdvance: text.getBoundingClientRect().width,
        footerSlot: node("footer").getAttribute("data-slot"),
      };
    }, parts);
    const small = phase === "expanded" || phase === "hidden";
    const spacing = style === "nova" ? (small ? 12 : 16) : (small ? 16 : 24);
    assert.deepEqual(result.padding, [spacing, style === "nova" && small ? 0 : spacing]);
    assert.equal(result.titleSize, small ? 14 : 16);
    assert.equal(result.footerSlot, small ? "card-footer" : null);
    assert.equal(result.layout.footer !== null, phase === "expanded");
    phases[phase] = result;
    if (phase === "initial" || phase === "expanded") {
      await page.mouse.move(410, 390);
      await page.screenshot({ path: `${file}-${phase}.png` });
    }
  }
  assert.deepEqual(phases.restored, phases.initial);
  await page.getByTestId("cycle").focus();
  await page.keyboard.press("Tab");
  assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), "details");
  await page.keyboard.press("Space");
  await page.getByTestId("details").click();
  const activations = Number(await page.getByTestId("activations").textContent());
  assert.equal(activations, 2);
  assert.deepEqual(errors, []);
  page.off("pageerror", recordError);
  await fs.writeFile(`${file}.json`, JSON.stringify({ phases, activations }, null, 2) + "\n");
}

const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-card-structure"),
  optimizeDeps: { entries: ["index.html"] },
  server: { port: 4220, strictPort: true },
});
let browser;
try {
  await server.listen();
  const { port } = server.httpServer.address();
  await fs.mkdir(artifacts, { recursive: true });
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  });
  const page = await browser.newPage({ viewport: { width: 420, height: 400 }, deviceScaleFactor: 1 });
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      await capture(page, style, mode, port, "auto");
      await capture(page, style, mode, port, "none");
    }
  }
  console.log("Four pinned Chromium Card structure scenes and four optical-none isolation scenes passed");
} finally {
  await browser?.close();
  await server.close();
}
