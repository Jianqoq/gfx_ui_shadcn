import fs from "node:fs/promises";
import path from "node:path";
import { createHash } from "node:crypto";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import { captureVisibility } from "./message-scroller-visibility-cases.mjs";

const root = import.meta.dirname;
const repo = path.resolve(root, "..");
const server = await createServer({
  root,
  configFile: path.join(root, "message-scroller.vite.config.mjs"),
  server: { port: 4199, strictPort: true },
});
const viewportSelector = "[data-testid=viewport]";
const rowSelector = "[data-testid=row-m1]";
let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
    ignoreDefaultArgs: ["--hide-scrollbars"],
  });
  const reports = [];
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 900, height: 650 } });
      try {
        await page.goto(`http://127.0.0.1:4199/message-scroller.html?style=${style}&mode=${mode}`);
        await page.waitForFunction(
          selector => window.scrollerState?.scrollable.start &&
            !document.querySelector(selector)?.hasAttribute("data-autoscrolling"),
          viewportSelector,
        );
        const viewport = page.locator(viewportSelector);
        const row = page.locator(rowSelector);
        const phases = [];
        let direction = "ltr";
        async function setDirection(value) {
          await page.locator("[data-testid=root]").evaluate((element, value) => {
            element.dir = value;
          }, value);
          direction = value;
        }
        async function record(name, width, height, left) {
          const gutter = direction === "rtl" ? 10 : 0;
          try {
            await page.waitForFunction(
              ([selector, width, height, left, gutter]) => {
                const element = document.querySelector(selector);
                return element.scrollWidth === width && element.clientHeight === height &&
                  element.scrollLeft === left && element.clientLeft === gutter;
              },
              [viewportSelector, width, height, left, gutter],
              { timeout: 3000 },
            );
          } catch (error) {
            const actual = await viewport.evaluate(element =>
              [element.scrollWidth, element.clientHeight, element.scrollLeft, element.clientLeft]);
            throw new Error(name + ": expected " + [width, height, left, gutter] + ", observed " + actual, { cause: error });
          }
          const snapshot = await viewport.evaluate((element, rowSelector) => {
            const row = element.querySelector(rowSelector).getBoundingClientRect();
            return {
              direction: getComputedStyle(element).direction,
              clientLeft: element.clientLeft,
              clientWidth: element.clientWidth,
              clientHeight: element.clientHeight,
              scrollWidth: element.scrollWidth,
              scrollHeight: element.scrollHeight,
              scrollTop: element.scrollTop,
              scrollLeft: element.scrollLeft,
              row: [row.x, row.y, row.width, row.height],
            };
          }, rowSelector);
          if (snapshot.direction !== direction || snapshot.clientWidth !== 510 ||
              snapshot.scrollHeight !== 592 || snapshot.scrollTop !== 352) {
            throw new Error(`${style}/${mode}/${name}: vertical layout or position changed`);
          }
          phases.push({ name, snapshot });
        }
        const setWidth = minimum => row.evaluate((element, value) => {
          element.style.minWidth = value + "px";
        }, minimum);
        await setWidth(498);
        await record("horizontal-exact", 510, 240, 0);
        await setWidth(499);
        await record("horizontal-one", 511, 230, 0);
        await setWidth(630);
        await record("horizontal-wide", 642, 230, 0);
        await viewport.focus();
        await page.keyboard.press("ArrowRight");
        await record("horizontal-key", 642, 230, 40);
        await page.mouse.move(190, 130);
        await page.mouse.wheel(51, 0);
        await record("horizontal-wheel", 642, 230, 91);
        await page.mouse.wheel(250, 0);
        await record("horizontal-end", 642, 230, 132);
        await page.mouse.move(320, 259);
        await page.mouse.down();
        await page.mouse.move(150, 259, { steps: 8 });
        await page.mouse.up();
        await record("horizontal-drag", 642, 230, 0);
        async function shiftWheel(x, y, delta) {
          await page.mouse.move(x, y);
          await page.keyboard.down("Shift");
          try {
            await page.mouse.wheel(0, delta);
          } finally {
            await page.keyboard.up("Shift");
          }
          await page.evaluate(() => new Promise(resolve =>
            requestAnimationFrame(() => requestAnimationFrame(resolve))
          ));
        }
        await shiftWheel(190, 130, 51);
        await record("horizontal-shift", 642, 230, 51);
        await shiftWheel(539, 130, 51);
        await record("horizontal-shift-on-rail", 642, 230, 102);
        await page.mouse.move(190, 130);
        await page.mouse.wheel(250, 0);
        await record("horizontal-before-fit", 642, 230, 132);
        await setWidth(486);
        await record("horizontal-fit", 510, 240, 0);
        await shiftWheel(190, 130, -51);
        await record("horizontal-shift-without-overflow", 510, 240, 0);
        await setDirection("rtl");
        await setWidth(498);
        await record("horizontal-rtl-exact", 510, 240, 0);
        await setWidth(499);
        await record("horizontal-rtl-one", 511, 230, 0);
        await setWidth(630);
        await record("horizontal-rtl-wide", 642, 230, 0);
        await viewport.focus();
        await page.keyboard.press("ArrowRight");
        await record("horizontal-rtl-key-leading-edge", 642, 230, 0);
        await page.keyboard.press("ArrowLeft");
        await record("horizontal-rtl-key", 642, 230, -40);
        await page.mouse.move(190, 130);
        await page.mouse.wheel(-51, 0);
        await record("horizontal-rtl-wheel", 642, 230, -91);
        await shiftWheel(190, 130, -51);
        await record("horizontal-rtl-end", 642, 230, -132);
        await page.mouse.move(230, 259);
        await page.mouse.down();
        await page.mouse.move(400, 259, { steps: 8 });
        await page.mouse.up();
        await record("horizontal-rtl-drag", 642, 230, 0);
        await shiftWheel(29, 130, -51);
        await record("horizontal-rtl-shift-on-rail", 642, 230, -51);
        await setWidth(590);
        await record("horizontal-rtl-resize", 602, 230, -51);
        await setWidth(530);
        await record("horizontal-rtl-clamp", 542, 230, -32);
        await setDirection("ltr");
        await record("horizontal-rtl-back-to-ltr", 542, 230, 0);
        await setWidth(486);
        const visibilityPhases = await captureVisibility(page);
        reports.push({ style, mode, phases, visibilityPhases });
        console.log(style + "/" + mode + ": " + phases.length + " horizontal and " + visibilityPhases.length + " visibility states");
      } finally {
        await page.close();
      }
    }
  }
  const inputs = [
    "reference/message-scroller.tsx",
    "reference/generated/reference.css",
    "reference/message-scroller.vite.config.mjs",
    "reference/message-scroller-visibility-cases.mjs",
    "upstream/base/message-scroller.tsx",
    "upstream/shadcn-react-0.3.1/manifest.json",
  ];
  const sources = Object.fromEntries(await Promise.all(inputs.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])));
  const result = { browser: await browser.version(), sources, reports };
  await fs.writeFile(
    path.join(repo, "tests/fixtures/message-scroller-horizontal-browser.json"),
    JSON.stringify(result, null, 2) + "\n",
  );
} finally {
  await browser?.close();
  await server.close();
}
