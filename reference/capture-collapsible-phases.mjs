import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const output = path.join(root, "../artifacts");
const port = 4265;
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-collapsible-phases"),
  server: { port },
});

async function observe(page, id, action) {
  return page.evaluate(async ({ id, action }) => {
    const find = (id) => document.querySelector(`[data-testid="${id}"]`);
    const root = find(id);
    const trigger = find(`${id}-trigger`);
    const rows = [];
    const snapshot = () => {
      const phase = (element) => {
        if (!element) return null;
        if (element.hasAttribute("data-starting-style")) return "starting";
        if (element.hasAttribute("data-ending-style")) return "ending";
        return "resting";
      };
      const row = {
        open: root.hasAttribute("data-open"),
        root: phase(root),
        trigger: phase(trigger),
        panel: phase(find(`${id}-panel`)),
      };
      if (JSON.stringify(rows.at(-1)) !== JSON.stringify(row)) rows.push(row);
    };
    const observer = new MutationObserver(snapshot);
    observer.observe(root, {
      attributes: true,
      attributeFilter: ["data-starting-style", "data-ending-style", "data-open", "hidden"],
      childList: true,
      subtree: true,
    });
    snapshot();
    if (action === "toggle") trigger.click();
    if (action === "reveal") find(`${id}-find`).click();
    for (let i = 0; i < 3; i++) await new Promise(requestAnimationFrame);
    snapshot();
    observer.disconnect();
    return rows;
  }, { id: `light-${id}`, action });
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

  const initialOpen = (await observe(page, "initial")).at(-1);
  const plainOpen = await observe(page, "default", "toggle");
  const plainClose = await observe(page, "default", "toggle");
  const veto = await observe(page, "veto", "toggle");
  const controlled = await observe(page, "controlled", "toggle");

  await page.addStyleTag({ content: `
    :is([data-testid=light-default-panel],[data-testid=light-found-panel]) {
      overflow: hidden; height: var(--collapsible-panel-height); transition: height 600ms linear;
      padding: 0 !important;
    }
    :is([data-testid=light-default-panel],[data-testid=light-found-panel])
      :is([data-testid=light-default-body],[data-testid=light-found-body]) { height: 48px; }
    :is([data-testid=light-default-panel],[data-testid=light-found-panel]):is([data-starting-style],[data-ending-style]) { height: 0; }
  ` });

  const panel = page.getByTestId("light-default-panel");
  const finish = () => panel.evaluate((element) => {
    element.getAnimations().forEach((animation) => animation.finish());
  });
  const waitAuto = () => page.waitForFunction(() => document.querySelector('[data-testid="light-default-panel"]')
    ?.style.getPropertyValue("--collapsible-panel-height") === "auto");

  const motionOpen = await observe(page, "default", "toggle");
  await finish();
  await waitAuto();
  const motionClose = await observe(page, "default", "toggle");
  const reverse = await observe(page, "default", "toggle");
  await finish();
  await waitAuto();
  await observe(page, "default", "toggle");
  await finish();
  await panel.waitFor({ state: "detached" });
  const motionClosed = (await observe(page, "default")).at(-1);
  const reveal = await observe(page, "found", "reveal");

  assert.deepEqual(errors, []);
  assert.equal(plainOpen[1]?.root, "starting");
  assert.equal(plainOpen[1]?.panel, "resting");
  assert.equal(motionOpen[1]?.panel, "starting");
  assert.equal(motionClose[1]?.root, "resting");
  assert.equal(motionClose[2]?.root, "ending");
  assert.equal(reverse[1]?.trigger, "starting");
  assert.equal(reveal[1]?.trigger, "starting");
  assert.equal(reveal[1]?.panel, "resting");
  assert.equal(veto.length, 1);
  assert.equal(controlled.length, 1);
  const report = { initialOpen, plainOpen, plainClose, veto, controlled, motionOpen, motionClose, reverse, motionClosed, reveal };
  await fs.mkdir(output, { recursive: true });
  await fs.writeFile(path.join(output, "browser-collapsible-phases.json"), JSON.stringify(report, null, 2) + "\n");
  console.log(JSON.stringify(report));
} finally {
  await browser?.close();
  await server.close();
}
