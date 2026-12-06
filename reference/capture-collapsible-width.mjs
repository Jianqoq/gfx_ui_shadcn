import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const output = path.join(root, "../artifacts");
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-collapsible-width"),
  server: { port: 4266 },
});
const styles = `
  [data-testid=light-default] { width: 240px; padding: 0 !important; container-type: inline-size; }
  [data-testid=light-default-panel] {
    box-sizing: border-box; width: var(--collapsible-panel-width);
    padding: 6px 8px 10px 12px !important; overflow: hidden;
    transition: width 600ms linear;
  }
  [data-testid=light-default-panel]:is([data-starting-style],[data-ending-style]) { width: 0; }
  [data-testid=light-default-body] {
    display: block !important; width: calc(100cqw - 20px); height: 48px;
  }
  [data-testid=light-default-body] > * { display: none; }
`;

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
  await page.goto("http://127.0.0.1:4266/?scene=collapsibles&style=nova", { waitUntil: "networkidle" });
  await page.addStyleTag({ content: styles });
  const rootNode = page.getByTestId("light-default");
  const trigger = page.getByTestId("light-default-trigger");
  const panel = page.getByTestId("light-default-panel");
  const waitForTrack = () => page.waitForFunction(() =>
    document.querySelector("[data-testid=light-default-panel]")?.getAnimations()
      .some((animation) => animation.transitionProperty === "width"),
  );
  const read = () => panel.evaluate((node) => ({
    width: node.style.getPropertyValue("--collapsible-panel-width"),
    height: node.style.getPropertyValue("--collapsible-panel-height"),
    displayed: node.getBoundingClientRect().width,
    ending: node.hasAttribute("data-ending-style"),
  }));
  const sample = (fraction) => panel.evaluate((node, fraction) => {
    const track = node.getAnimations().find((animation) => animation.transitionProperty === "width");
    track.pause();
    track.currentTime = track.effect.getTiming().duration * fraction;
  }, fraction);
  const finish = () => panel.evaluate((node) => node.getAnimations().forEach((animation) => animation.finish()));
  const waitForAuto = () => page.waitForFunction(() =>
    document.querySelector("[data-testid=light-default-panel]")?.style
      .getPropertyValue("--collapsible-panel-width") === "auto",
  );

  await trigger.click();
  await waitForTrack();
  await sample(0.5);
  const opening = await read();
  await finish();
  await waitForAuto();
  const open = await read();
  await rootNode.evaluate((node) => { node.style.width = "180px"; });
  const resized = await read();

  await trigger.click();
  await waitForTrack();
  await sample(0.5);
  const closing = await read();
  await finish();
  await panel.waitFor({ state: "detached" });

  const report = { opening, open, resized, closing };
  console.log(JSON.stringify(report));
  assert.deepEqual(errors, []);
  assert.equal(opening.width, "240px");
  assert.equal(opening.height, "64px");
  assert.equal(opening.displayed, 120);
  assert.equal(open.displayed, 240);
  assert.equal(resized.displayed, 180);
  assert.equal(closing.displayed, 90);
  assert.equal(closing.ending, true);
  await fs.mkdir(output, { recursive: true });
  await fs.writeFile(path.join(output, "browser-collapsible-width.json"), JSON.stringify(report, null, 2) + "\n");
} finally {
  await browser?.close();
  await server.close();
}
