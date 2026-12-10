import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = fileURLToPath(new URL("./", import.meta.url));
const server = await createServer({
  root,
  configLoader: "native",
  cacheDir: fileURLToPath(new URL("../artifacts/hover-card-clip-vite-cache/", import.meta.url)),
  optimizeDeps: { entries: ["hover-cards.tsx"] },
  server: { host: "127.0.0.1", port: 4195 },
});
const stages = [260, 350, 400, 440, 260];
const cases = [];
let browser;
try {
  await server.listen();
  browser = await chromium.launch({ channel: "chrome", headless: true });
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const kind of ["rect", "inline-bottom", "inline-top"]) {
        const page = await browser.newPage({ viewport: { width: 960, height: 720 }, reducedMotion: "reduce" });
        const query = new URLSearchParams({ scene: "hover-cards", style, mode, delay: "0" });
        await page.goto(`${server.resolvedUrls.local[0]}?${query}`);
        const anchor = page.getByTestId("trigger");
        await anchor.evaluate(async (element, kind) => {
          const clip = document.createElement("div");
          const host = document.createElement("p");
          Object.assign(clip.style, {
            position: "absolute", left: "260px", top: kind === "inline-top" ? "620px" : "140px",
            width: "340px", height: "210px", overflow: "hidden",
          });
          Object.assign(host.style, {
            position: "absolute", left: "20px", top: "20px", width: "188px",
            margin: "0", fontFamily: "Inter", fontSize: "14px", lineHeight: "20px",
          });
          element.parentElement.insertBefore(clip, element);
          clip.append(host);
          host.append(element);
          clip.dataset.testid = "clip";
          if (kind === "rect") {
            element.style.cssText = "display:flex;align-items:center;justify-content:center;width:120px;height:32px";
          } else {
            element.style.cssText = "display:inline;color:inherit";
            element.textContent = "the strategy library for historical backtest configurations";
          }
          await document.fonts.ready;
        }, kind);
        await anchor.focus();
        const clip = page.getByTestId("clip");
        const popup = page.getByTestId("content");
        await popup.waitFor();
        const states = [];
        for (const cut of stages) {
          await clip.evaluate((element, cut) => {
            element.style.left = cut + "px";
            element.firstElementChild.style.left = (280 - cut) + "px";
          }, cut);
          // Keep the reference box fixed and request a positioning update after changing only
          // the ancestor's left edge. A resize also updates a fully clipped reference.
          await page.setViewportSize({ width: 961, height: 720 });
          await page.setViewportSize({ width: 960, height: 720 });
          states.push(await popup.evaluate(async (element, cut) => {
            await Promise.allSettled(element.getAnimations().map(animation => animation.finished));
            await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(resolve))));
            const positioner = element.parentElement;
            const action = element.querySelector('[data-testid="action"]');
            const target = action.getBoundingClientRect();
            const hit = action.contains(document.elementFromPoint(target.x + target.width / 2, target.y + target.height / 2));
            const { x, y, width, height } = element.getBoundingClientRect();
            return {
              cut, hidden: positioner.hasAttribute("data-anchor-hidden"), hit,
              painted: getComputedStyle(positioner).visibility === "visible" && Number(getComputedStyle(positioner).opacity) === 1,
              side: positioner.dataset.side, bounds: [x, y, width, height],
            };
          }, cut));
        }
        cases.push({ style, mode, kind, states });
        await page.close();
      }
    }
  }
  const output = new URL("../tests/fixtures/hover-card-clipping-browser.json", import.meta.url);
  await writeFile(output, `[\n${cases.map(entry => "  " + JSON.stringify(entry)).join(",\n")}\n]\n`);
  console.log(`Captured ${cases.length} sequences with Chromium ${browser.version()}`);
} finally {
  await browser?.close();
  await server.close();
}
