import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = fileURLToPath(new URL("./", import.meta.url));
const server = await createServer({
  root,
  configLoader: "native",
  cacheDir: fileURLToPath(new URL("../artifacts/hover-card-inline-vite-cache/", import.meta.url)),
  optimizeDeps: { entries: ["hover-cards.tsx"] },
  server: { host: "127.0.0.1", port: 4185 },
});
const cases = [];
let browser;
try {
  await server.listen();
  browser = await chromium.launch({ channel: "chrome", headless: true });
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const id of ["hover-first", "hover-last", "hover-move", "hover-focus", "focus-bottom", "focus-flip"]) {
        const page = await browser.newPage({ viewport: { width: 960, height: 720 }, reducedMotion: "reduce" });
        const query = new URLSearchParams({ scene: "hover-cards", style, mode, delay: "220" });
        await page.goto(`${server.resolvedUrls.local[0]}?${query}`);
        const trigger = page.getByTestId("trigger");
        const lines = await trigger.evaluate(async (element, nearBottom) => {
          const host = document.createElement("p");
          element.parentElement.insertBefore(host, element);
          Object.assign(host.style, {
            position: "absolute", left: "280px", top: nearBottom ? "640px" : "160px",
            width: "188px", margin: "0", fontFamily: "Inter", fontSize: "14px", lineHeight: "20px",
          });
          host.append(element);
          element.style.cssText = "display:inline;color:inherit";
          element.textContent = "the strategy library for historical backtest configurations";
          await document.fonts.ready;
          return [...element.getClientRects()].map(({ x, y, width, height }) => ({ x, y, width, height }));
        }, id === "focus-flip");
        if (lines.length !== 3) throw new Error("Expected three inline link fragments");
        const center = ({ x, y, width, height }) => [x + width / 2, y + height / 2];
        const first = center(lines[0]);
        const last = center(lines.at(-1));
        const popup = page.getByTestId("content");
        if (id.startsWith("focus")) {
          await page.mouse.move(450, last[1]);
          await page.waitForTimeout(260);
          if (await popup.isVisible()) throw new Error("Hover in the gap opened the browser card");
          await trigger.focus();
        } else if (id === "hover-focus") {
          await page.mouse.move(...first);
          await page.mouse.move(...last);
          await trigger.focus();
        } else if (id === "hover-move") {
          await page.mouse.move(...first);
          await page.waitForTimeout(80);
          await page.mouse.move(...last);
        } else {
          await page.mouse.move(...(id === "hover-first" ? first : last));
        }
        await popup.waitFor();
        await popup.evaluate(async (element) => {
          await Promise.allSettled(element.getAnimations().map(animation => animation.finished));
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        });
        const placement = await popup.boundingBox();
        const side = await popup.getAttribute("data-side");
        if (side !== (id === "focus-flip" ? "top" : "bottom")) throw new Error(`Unexpected side ${side}`);
        if (id === "hover-last") {
          await page.mouse.move(...first);
          await popup.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
          if (JSON.stringify(await popup.boundingBox()) !== JSON.stringify(placement))
            throw new Error("The browser changed lines after opening");
        }
        cases.push({ style, mode, id, lines, placement, side });
        await page.close();
      }
    }
  }
  const output = new URL("../tests/fixtures/hover-card-inline-browser.json", import.meta.url);
  await writeFile(output, `[\n${cases.map(entry => "  " + JSON.stringify(entry)).join(",\n")}\n]\n`);
  console.log(`Captured ${cases.length} cases with Chromium ${browser.version()}`);
} finally {
  await browser?.close();
  await server.close();
}
