import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = import.meta.dirname;
const artifacts = path.resolve(root, "../artifacts");
const parts = ["skeleton", "retry", "swatch", "overlap", "spill", "spinner", "fixed"];
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-loading-composition"),
  optimizeDeps: { entries: ["index.html"] },
  server: { port: 4221, strictPort: true },
});
let browser;
try {
  await server.listen();
  await fs.mkdir(artifacts, { recursive: true });
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  });
  const page = await browser.newPage({ viewport: { width: 360, height: 220 }, deviceScaleFactor: 1 });
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Accessibility.enable");
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      await page.goto(`http://127.0.0.1:4221/?scene=loading-composition&style=${style}&mode=${mode}`);
      const spinner = page.getByRole("status", { name: "Loading" });
      await spinner.waitFor();
      const { root: documentNode } = await cdp.send("DOM.getDocument");
      const { nodeId } = await cdp.send("DOM.querySelector", {
        nodeId: documentNode.nodeId, selector: '[data-testid="spinner"]',
      });
      const { nodes: [status] } = await cdp.send("Accessibility.getPartialAXTree", {
        nodeId, fetchRelatives: false,
      });
      const properties = Object.fromEntries(status.properties.map(({ name, value }) => [name, value.value]));
      assert.equal(status.role.value, "status");
      assert.equal(status.name.value, "Loading");
      assert.equal(properties.live, "polite");
      assert.equal(properties.atomic, true);
      assert.notEqual(properties.focusable, true);
      assert.equal(await spinner.evaluate(node => node.getAnimations()[0].effect.getTiming().duration), 1000);
      await page.evaluate(() => document.fonts.ready);
      const file = path.join(artifacts, `browser-loading-composition-${style}-${mode}`);
      const frames = [];
      for (const [pulse, spin, expected] of [[0, 0, 1], [500, 125, .75], [1000, 250, .5], [1500, 375, .75]]) {
        const frame = await page.evaluate(async ({ pulse, spin, parts }) => {
          const node = id => document.querySelector(`[data-testid="${id}"]`);
          for (const [id, time] of [["skeleton", pulse], ["spinner", spin]]) {
            const animation = node(id).getAnimations()[0];
            animation.pause();
            await animation.ready;
            animation.currentTime = time;
          }
          const boxes = Object.fromEntries(parts.map(id => {
            const { x, y, width, height } = node(id).getBoundingClientRect();
            return [id, [x, y, width, height]];
          }));
          const surface = getComputedStyle(node("skeleton"));
          return { pulse, spin, boxes, opacity: Number(surface.opacity), radius: parseFloat(surface.borderTopLeftRadius) };
        }, { pulse, spin, parts });
        assert.equal(frame.opacity, expected);
        assert.equal(frame.radius, 8);
        frames.push(frame);
        await page.screenshot({ path: `${file}-${pulse}.png` });
      }
      const ink = () => spinner.evaluate(node => getComputedStyle(node).stroke);
      assert.equal(await ink(), "rgb(37, 94, 195)");
      await page.getByTestId("recolor").click();
      assert.equal(await ink(), "rgb(234, 87, 56)");
      await page.mouse.move(350, 205);
      await page.screenshot({ path: `${file}-recolor.png` });
      await page.keyboard.press("Tab");
      assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), "retry");
      await page.keyboard.press("Space");
      await page.getByTestId("retry").click();
      assert.equal(await page.getByRole("button", { name: "Retry (2)" }).count(), 1);
      await page.emulateMedia({ reducedMotion: "reduce" });
      for (const id of ["skeleton", "spinner"]) {
        assert.notEqual(await page.getByTestId(id).evaluate(node => getComputedStyle(node).animationName), "none");
      }
      await page.emulateMedia({ reducedMotion: "no-preference" });
      await fs.writeFile(`${file}.json`, JSON.stringify(frames, null, 2) + "\n");
    }
  }
  assert.deepEqual(errors, []);
  console.log("Four pinned Chromium loading-composition scenes passed");
} finally {
  await browser?.close();
  await server.close();
}
