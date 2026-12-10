import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = fileURLToPath(new URL("./", import.meta.url));
const server = await createServer({
  root,
  configLoader: "native",
  cacheDir: fileURLToPath(new URL("../artifacts/tooltip-clip-vite-cache/", import.meta.url)),
  optimizeDeps: { entries: ["tooltip-clipping.html"] },
  server: { host: "127.0.0.1", port: 4197 },
});
const cuts = [[100, 160], [205, 160], [100, 205], [225, 160], [100, 222], [380, 270], [100, 160]];
const steps = [...cuts.map(cut => ({ cut, pointer: null })), { cut: [380, 270], pointer: [440, 300] }];
const cases = [];
let browser;
try {
  await server.listen();
  browser = await chromium.launch({ channel: "chrome", headless: true });
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const kind of ["none", "x", "y", "both", "keyboard"]) {
        const page = await browser.newPage({ viewport: { width: 760, height: 580 }, reducedMotion: "reduce" });
        const query = new URLSearchParams({ style, mode, axis: kind === "keyboard" ? "both" : kind });
        await page.goto(`${server.resolvedUrls.local[0]}tooltip-clipping.html?${query}`);
        const trigger = page.getByTestId("trigger");
        await trigger.waitFor();
        if (kind === "keyboard") await trigger.focus();
        else await page.mouse.move(205, 205);
        const popup = page.getByTestId("popup");
        await popup.waitFor();
        const states = [];
        for (const {cut, pointer} of steps) {
          await page.evaluate(cut => window.setTooltipClip(cut), cut);
          // Only the clipping ancestor moves. Force an update even when the trigger's
          // element rectangle and the IntersectionObserver ratio have not changed.
          await page.setViewportSize({ width: 761, height: 580 });
          await page.setViewportSize({ width: 760, height: 580 });
          if (pointer) await page.mouse.move(...pointer);
          states.push(await popup.evaluate(async (element, {cut, pointer}) => {
            await Promise.allSettled(element.getAnimations().map(animation => animation.finished));
            await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(resolve))));
            const positioner = element.parentElement;
            const caption = element.querySelector('[data-testid="caption"]');
            const target = caption.getBoundingClientRect();
            const hit = element.contains(document.elementFromPoint(target.x + target.width / 2, target.y + target.height / 2));
            const { x, y, width, height } = element.getBoundingClientRect();
            return {
              cut, pointer, hidden: positioner.hasAttribute("data-anchor-hidden"), hit,
              painted: getComputedStyle(positioner).visibility === "visible" && Number(getComputedStyle(positioner).opacity) === 1,
              side: positioner.dataset.side, bounds: [x, y, width, height],
            };
          }, {cut, pointer}));
        }
        cases.push({ style, mode, kind, states });
        await page.close();
      }
    }
  }
  const output = new URL("../tests/fixtures/tooltip-clipping-browser.json", import.meta.url);
  await writeFile(output, `[\n${cases.map(entry => "  " + JSON.stringify(entry)).join(",\n")}\n]\n`);
  console.log(`Captured ${cases.length} sequences with Chromium ${browser.version()}`);
} finally {
  await browser?.close();
  await server.close();
}
