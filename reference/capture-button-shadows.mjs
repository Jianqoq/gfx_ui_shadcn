import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";

export async function captureButtonShadows(page, artifacts) {
  for (const style of ["nova", "vega"]) {
    await page.setViewportSize({ width: 1040, height: 520 });
    await page.goto(`http://127.0.0.1:4185/?scene=button-shadows&style=${style}`, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    await page.mouse.move(1020, 500);
    const nodes = await page.locator("[data-testid]").evaluateAll(nodes => nodes.map(n => {
      const b = n.getBoundingClientRect(), s = getComputedStyle(n);
      return { id: n.dataset.testid, x: b.x, y: b.y, width: b.width, height: b.height,
        shadow: s.boxShadow, opacity: s.opacity, radius: s.borderRadius };
    }));
    const png = await page.screenshot({
      path: path.join(artifacts, `browser-button-shadows-${style}.png`), animations: "disabled",
    });
    // Read the real composited screenshot, including the deliberately gray dark-mode canvas.
    const pixels = await page.evaluate(async ({ data, nodes }) => {
      const image = new Image();
      image.src = `data:image/png;base64,${data}`;
      await image.decode();
      const canvas = document.createElement("canvas");
      canvas.width = image.width;
      canvas.height = image.height;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(image, 0, 0);
      const pixel = (x, y) => [...ctx.getImageData(Math.floor(x), Math.floor(y), 1, 1).data];
      return nodes.map(n => ({ id: n.id, body: pixel(n.x + 4, n.y + n.height / 2),
        below: pixel(n.x + n.width / 2, n.y + n.height + 1) }));
    }, { data: png.toString("base64"), nodes });
    for (const n of nodes.filter(n => n.id.endsWith("-normal") || n.id.endsWith("-disabled"))) {
      assert.equal(n.shadow.includes("0.05"), style === "vega" && n.id.includes("-outline-"), n.id);
      assert.equal(n.opacity, n.id.endsWith("-disabled") ? "0.5" : "1");
    }
    let transition = [];
    if (style === "vega") {
      await page.getByTestId("light-trigger").click();
      transition = await page.getByTestId("light-animated").evaluate(n => {
        const animation = n.getAnimations().find(a => a.transitionProperty === "box-shadow");
        if (!animation) throw Error("Official box-shadow transition missing");
        animation.pause();
        return [0, 37.5, 75, 112.5, 150].map(time => {
          animation.currentTime = time;
          return { time, shadow: getComputedStyle(n).boxShadow };
        });
      });
    }
    if (style === "nova") await page.getByTestId("light-trigger").click();
    await page.mouse.move(1020, 500);
    await page.screenshot({ path: path.join(artifacts, `browser-button-shadows-active-${style}.png`),
      animations: "disabled" });
    await fs.writeFile(path.join(artifacts, `browser-button-shadows-${style}.json`),
      JSON.stringify({ nodes, pixels, transition }, null, 2) + "\n");
  }
}

if (process.argv[1] === import.meta.filename) {
  await import("./generate.mjs");
  const { createServer } = await import("vite");
  const { chromium } = await import("playwright-core");
  const artifacts = path.resolve(import.meta.dirname, "../artifacts");
  await fs.mkdir(artifacts, { recursive: true });
  const server = await createServer({ root: import.meta.dirname,
    configFile: path.join(import.meta.dirname, "vite.config.mjs") });
  let browser;
  try {
    await server.listen();
    browser = await chromium.launch({
      executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
      headless: true,
    });
    const page = await browser.newPage({ deviceScaleFactor: 1 });
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    await captureButtonShadows(page, artifacts);
    assert.deepEqual(errors, []);
    console.log("Official button shadows and transition sampled");
  } finally {
    await browser?.close();
    await server.close();
  }
}
