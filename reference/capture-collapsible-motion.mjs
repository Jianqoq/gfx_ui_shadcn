import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const port = 4264;
const output = path.join(root, "../artifacts");
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-collapsible-motion"),
  server: { port },
});

const styles = `
  [data-testid=light-default-panel] {
    box-sizing: border-box; width: 180px !important;
    padding: 6px 8px 10px 12px !important;
    height: var(--collapsible-panel-height); overflow: hidden;
    transition: height 600ms linear;
  }
  [data-testid=light-default-panel]:is([data-starting-style],[data-ending-style]) { height: 0; }
  [data-testid=light-default-body] { display: block !important; width: 140px; height: 48px; }
`;

function readPanel(panel) {
  return {
    width: panel.style.getPropertyValue("--collapsible-panel-width"),
    height: panel.style.getPropertyValue("--collapsible-panel-height"),
    displayed: panel.getBoundingClientRect().height,
    starting: panel.hasAttribute("data-starting-style"),
    ending: panel.hasAttribute("data-ending-style"),
  };
}

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  });
  const page = await browser.newPage({ viewport: { width: 920, height: 900 } });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto(`http://127.0.0.1:${port}/?scene=collapsibles&style=nova`, { waitUntil: "networkidle" });
  await page.addStyleTag({ content: styles });
  const trigger = page.getByTestId("light-default-trigger");
  const panel = page.getByTestId("light-default-panel");
  const waitForTrack = () => page.waitForFunction(() =>
    document.querySelector('[data-testid="light-default-panel"]')?.getAnimations()
      .some((animation) => animation.transitionProperty === "height"),
  );
  const finish = () => panel.evaluate((node) => node.getAnimations().forEach((animation) => animation.finish()));
  const pauseHalfway = () => panel.evaluate((node) => {
    const track = node.getAnimations().find((animation) => animation.transitionProperty === "height");
    track.pause();
    track.currentTime = track.effect.getTiming().duration / 2;
  });

  await trigger.click();
  await waitForTrack();
  await pauseHalfway();
  const opening = await panel.evaluate(readPanel);
  await finish();
  await page.waitForFunction(() => document.querySelector('[data-testid="light-default-panel"]')
    ?.style.getPropertyValue("--collapsible-panel-height") === "auto");
  const open = await panel.evaluate(readPanel);

  await page.getByTestId("light-default-body").evaluate((node) => { node.style.height = "65px"; });
  const resized = await panel.evaluate(readPanel);
  await trigger.click();
  await waitForTrack();
  await pauseHalfway();
  const closing = await panel.evaluate(readPanel);
  await finish();
  await panel.waitFor({ state: "detached" });
  const found = await page.getByTestId("light-found-panel").evaluate(readPanel);

  await page.addStyleTag({
    content: "[data-testid=light-default-panel] { transition-timing-function: cubic-bezier(.3, 1.6, .6, 1.6) }",
  });
  await trigger.click();
  await waitForTrack();
  await finish();
  await page.waitForFunction(() => document.querySelector('[data-testid="light-default-panel"]')
    ?.style.getPropertyValue("--collapsible-panel-height") === "auto");
  await trigger.click();
  await waitForTrack();
  await pauseHalfway();
  const overshoot = await panel.evaluate(readPanel);
  assert.equal(overshoot.displayed, 16);
  assert.equal(overshoot.ending, true);
  assert.equal(await page.getByTestId("light-default-body").count(), 1);
  await finish();
  await panel.waitFor({ state: "detached" });

  assert.deepEqual(errors, []);
  assert.equal(open.displayed, 64);
  assert.equal(resized.displayed, 81);
  assert.equal(opening.height, "64px");
  assert.equal(opening.width, "180px");
  assert.equal(opening.displayed, 32);
  assert.equal(closing.height, "81px");
  assert.equal(closing.width, "180px");
  assert.equal(closing.displayed, 40.5);
  assert.equal(closing.ending, true);
  assert.equal(found.starting, true);
  const report = { opening, open, resized, closing, found, overshoot };
  await fs.mkdir(output, { recursive: true });
  await fs.writeFile(path.join(output, "browser-collapsible-motion.json"), JSON.stringify(report, null, 2) + "\n");
  console.log(JSON.stringify(report));
} finally {
  await browser?.close();
  await server.close();
}
