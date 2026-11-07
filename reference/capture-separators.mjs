import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = import.meta.dirname;
const artifacts = path.resolve(root, "../artifacts");
const boxes = ["default", "intrinsic", "intrinsic-sibling", "rtl", "rtl-sibling", "live", "column", "presentation", "authored"];

async function measure(page) {
  return page.evaluate(ids => Object.fromEntries(ids.map(id => {
    const el = document.querySelector(`[data-testid="${id}"]`);
    const { x, y, width, height } = el.getBoundingClientRect();
    return [id, [x, y, width, height]];
  })), boxes);
}

async function snapshot(page) {
  const layout = await measure(page);
  const live = await page.getByTestId("live").evaluate(el => ({
    axis: el.getAttribute("aria-orientation"),
    marker: el.dataset.orientation ?? null,
    role: el.getAttribute("role"),
    slot: el.dataset.slot,
  }));
  return { layout, live };
}

async function capture(page, style, mode, port) {
  const errors = [];
  const recordError = error => errors.push(error.message);
  page.on("pageerror", recordError);
  await page.goto(`http://127.0.0.1:${port}/?scene=separators&style=${style}&mode=${mode}`);
  await page.getByTestId("default").waitFor();
  await page.evaluate(() => document.fonts.ready);
  assert.equal(await page.evaluate(() => document.compatMode), "CSS1Compat");

  await page.getByRole("separator", { name: "Default divider" }).waitFor();
  assert.equal(await page.getByRole("separator").count(), 5);
  assert.equal(await page.getByTestId("default").evaluate(el => el.tabIndex), -1);
  assert.equal(await page.getByTestId("authored").evaluate(el => el.localName), "button");
  assert.equal(await page.getByTestId("authored").getAttribute("data-slot"), "custom-divider");
  const identity = await page.getByTestId("live").elementHandle();
  const phases = { initial: await snapshot(page) };
  const initial = phases.initial.layout;
  assert.deepEqual(initial.default.slice(2), [432, 1]);
  assert.deepEqual(initial.intrinsic.slice(2), [1, 32]);
  assert.deepEqual(initial.rtl.slice(2), [1, 48]);
  assert.deepEqual(initial.column.slice(2), [1, 0]);
  assert.deepEqual(initial.presentation.slice(2), [96, 3]);

  const file = path.join(artifacts, `browser-separators-${style}-${mode}`);
  await page.screenshot({ path: `${file}.png` });
  for (const [button, phase, axis, marker, size] of [
    ["rotate", "vertical", "vertical", "vertical", [1, 41]],
    ["override", "overridden", "vertical", "horizontal", [176, 1]],
    ["override", "removed", "vertical", null, [0, 0]],
    ["override", "restored", "vertical", "vertical", [1, 41]],
    ["rotate", "horizontal", "horizontal", "horizontal", [176, 1]],
  ]) {
    await page.getByTestId(button).click();
    const result = await snapshot(page);
    assert.deepEqual(result.live, { axis, marker, role: "separator", slot: "separator" });
    assert.deepEqual(result.layout.live.slice(2), size);
    assert.equal(await identity.evaluate(el => el.isConnected && el === document.querySelector('[data-testid="live"]')), true);
    phases[phase] = result;
    if (phase === "vertical") {
      await page.mouse.move(470, 330);
      await page.screenshot({ path: `${file}-vertical.png` });
    }
  }

  await page.evaluate(() => (document.activeElement instanceof HTMLElement) && document.activeElement.blur());
  await page.getByTestId("rotate").focus();
  const tab = [];
  for (const expected of ["override", "authored", "after"]) {
    await page.keyboard.press("Tab");
    tab.push(await page.evaluate(() => document.activeElement.dataset.testid));
    assert.equal(tab.at(-1), expected);
  }
  await page.getByRole("button", { name: "Custom divider" }).click();
  await page.keyboard.press("Space");
  const activations = Number(await page.getByTestId("activations").textContent());
  assert.equal(activations, 2);
  assert.deepEqual(errors, []);
  page.off("pageerror", recordError);
  await fs.writeFile(`${file}.json`, JSON.stringify({ phases, tab, activations }, null, 2) + "\n");
}

const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), cacheDir: path.join(artifacts, ".vite-separators"),
  optimizeDeps: { entries: ["index.html"] }, server: { port: 4219, strictPort: true },
});
let browser;
try {
  await server.listen();
  const { port } = server.httpServer.address();
  await fs.mkdir(artifacts, { recursive: true });
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true,
  });
  const page = await browser.newPage({ viewport: { width: 480, height: 340 }, deviceScaleFactor: 1 });
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      await capture(page, style, mode, port);
    }
  }
  console.log("Four pinned Chromium Separator scenes passed");
} finally {
  await browser?.close();
  await server.close();
}
