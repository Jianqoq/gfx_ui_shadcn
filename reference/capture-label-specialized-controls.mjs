import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root = import.meta.dirname;
const repo = path.resolve(root, "..");
const artifacts = path.join(repo, "artifacts");
const entry = path.join(root, "input-otp-deps/node_modules/input-otp/dist/index.mjs");
await fs.access(entry).catch(() => {
  throw Error("Run npm ci --prefix reference/input-otp-deps --legacy-peer-deps before capturing Input OTP");
});
const server = await createServer({root, configFile:path.join(root, "vite.config.mjs"),
  cacheDir:path.join(artifacts, ".vite-label-specialized-controls"),
  resolve:{alias:{"input-otp":entry}},
  optimizeDeps:{entries:["label-specialized-controls.html"]},
  server:{port:4376, strictPort:true}});
let browser;
try {
  await server.listen();
  browser = await chromium.launch({executablePath:process.env.CHROME_PATH ??
    "C:/Program Files/Google/Chrome/Application/chrome.exe", headless:true});
  const page = await browser.newPage({viewport:{width:560, height:470}, deviceScaleFactor:1, reducedMotion:"reduce"});
  const session = await page.context().newCDPSession(page);
  const errors = [], reports = [];
  page.on("pageerror", error => errors.push(error.message));
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4376/label-specialized-controls.html?style=" + style + "&mode=" + mode);
    await page.locator('[data-row="otp-implicit"] input').waitFor();
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({path:path.join(artifacts, "browser-label-specialized-controls-" + style + "-" + mode + ".png")});
    const phases = [], names = [], otp_layout = [];
    for (const id of await page.locator("[data-row]").evaluateAll(rows => rows.map(row => row.dataset.row))) {
      const row = page.locator('[data-row="' + id + '"]');
      const kind = await row.getAttribute("data-kind");
      if (kind === "otp") {
        const layout = await row.evaluate(element => {
          const caption = element.querySelector("[data-caption]").getBoundingClientRect();
          const slots = element.querySelector('[data-slot="input-otp-group"]').getBoundingClientRect();
          return {gap:slots.x - caption.right, width:slots.width, height:slots.height};
        });
        otp_layout.push({id, ...layout});
      }
      const {root: document} = await session.send("DOM.getDocument");
      const selector = '[data-row="' + id + '"] ' + (kind === "radio" ? '[role="radio"]' : "input");
      const {nodeId} = await session.send("DOM.querySelector", {nodeId: document.nodeId, selector});
      const {nodes} = await session.send("Accessibility.getPartialAXTree", {nodeId, fetchRelatives:false});
      const control = nodes.find(node => !node.ignored);
      assert.ok(control, id);
      names.push({id, name:control.name?.value ?? "", range:kind === "range"});
      const inputSelector = kind === "radio" ? 'input[value="first"]' : "input";
      const labelable = await row.evaluate((element, selector) => {
        const input = element.querySelector(selector);
        const caption = element.querySelector("label");
        return caption.control === input || caption.control === element.querySelector('button[role="radio"]')
          && caption.control != null;
      }, inputSelector);
      assert.equal(labelable, id !== "range-explicit");
      const read = () => row.evaluate((element, selector) => {
        const input = element.querySelector(selector);
        const radio = element.querySelector('[role="radio"]');
        return {
          focused: document.activeElement === (radio ?? input),
          value: radio ? input.checked : input.value,
          changes: window.specializedLabelChanges[element.dataset.row] ?? 0,
        };
      }, inputSelector);
      const area = await row.locator("[data-caption]").boundingBox();
      assert.ok(area, id);
      const clickCaption = () => page.mouse.click(area.x + area.width / 2, area.y + area.height / 2);
      const before = await read();
      await clickCaption();
      const click = await read();
      if (kind === "radio") await clickCaption();
      if (kind === "range" && click.focused) await page.keyboard.press("ArrowRight");
      if (kind === "otp" && click.focused) await page.keyboard.type("7");
      const after = await read();
      phases.push({id, kind, labelable, before, click, after});
    }
    reports.push({style, mode, phases, names, otp_layout});
  }
  assert.deepEqual(errors, []);
  const files = ["label", "radio-group", "slider", "input-otp"].map(name => "upstream/base/" + name + ".tsx")
    .concat(["reference/label-specialized-controls.tsx", "reference/input-otp-deps/package-lock.json"]);
  const sources = Object.fromEntries(await Promise.all(files.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])));
  const {commit} = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"));
  await fs.writeFile(path.join(repo, "tests/fixtures/label-specialized-controls-browser.json"),
    JSON.stringify({commit, browser:browser.version(), sources, reports}, null, 2) + "\n");
  console.log("36 official specialized-control Label transactions captured.");
} finally {
  await browser?.close();
  await server.close();
}
