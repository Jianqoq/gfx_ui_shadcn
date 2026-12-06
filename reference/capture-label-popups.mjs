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
const server = await createServer({root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-label-popups"),
  optimizeDeps: {entries: ["label-popups.html"]}, server: {port: 4372, strictPort: true}});
const cases = [
  {id:"dialog-open", focus:"dialog-close", open:true},
  {id:"dialog-close", focus:"dialog-open", open:false},
  {id:"dialog-generic", focus:null, open:false, clicks:0, native:false, name:"Generic dialog"},
  {id:"combobox", focus:"combobox", open:true},
  {id:"combobox-popup", focus:"combobox-popup-input", open:true},
  {id:"navigation", focus:"navigation", open:true},
  {id:"attachment", focus:"attachment", open:null},
  {id:"anchor", focus:null, open:null, clicks:0, native:false, name:"Anchor"},
  {id:"anchor", focus:"anchor", open:null, native:false, name:"Anchor", direct:true},
];
let browser;
try {
  await server.listen();
  browser = await chromium.launch({executablePath: process.env.CHROME_PATH ??
    "C:/Program Files/Google/Chrome/Application/chrome.exe", headless:true});
  const page = await browser.newPage({viewport:{width:600, height:520}, deviceScaleFactor:1, reducedMotion:"reduce"});
  const session = await page.context().newCDPSession(page);
  const errors = [], reports = [];
  page.on("pageerror", error => errors.push(error.message));
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    await page.goto("http://127.0.0.1:4372/label-popups.html?style=" + style + "&mode=" + mode);
    await page.getByTestId("dialog-open").waitFor();
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({path:path.join(artifacts, "browser-label-popups-" + style + "-" + mode + ".png")});
    const phases = [];
    for (const {id, focus, open, clicks = 1, native = true, direct = false, name = "Label for " + id} of cases) {
      const caption = page.getByTestId(id);
      await caption.waitFor();
      assert.equal(await caption.evaluate(el => el.control?.id ?? null), native ? id : null, id);
      const {root: document} = await session.send("DOM.getDocument");
      const {nodeId} = await session.send("DOM.querySelector", {nodeId: document.nodeId, selector:"#" + id});
      const {nodes} = await session.send("Accessibility.getPartialAXTree", {nodeId, fetchRelatives:false});
      assert.equal(nodes.find(node => !node.ignored)?.name?.value, name, id + " name");
      const before = await page.evaluate(id => window.labelPopupClicks[id] ?? 0, id);
      const area = await (direct ? page.locator('#' + id) : caption).boundingBox();
      assert.ok(area, id);
      await page.mouse.click(area.x + area.width / 2, area.y + area.height / 2);
      const expected = {focus, open, clicks};
      const read = () => page.evaluate(({id,before}) => {
        const key = id === "dialog-close" ? "dialog-open" : id;
        const expanded = document.getElementById(key)?.getAttribute("aria-expanded");
        return {focus: document.activeElement?.id || null, open: expanded == null ? null : expanded === "true",
          clicks: (window.labelPopupClicks[id] ?? 0) - before};
      }, {id,before});
      let actual = await read();
      const deadline = Date.now() + 1800;
      while (JSON.stringify(actual) !== JSON.stringify(expected) && Date.now() < deadline) {
        await page.waitForTimeout(30);
        actual = await read();
      }
      assert.deepEqual(actual, expected, id);
      phases.push({id, name, native, direct, ...actual});
      if (id === "combobox" || id === "combobox-popup" || id === "navigation") {
        await page.keyboard.press("Escape");
      }
    }
    reports.push({style, mode, phases});
  }
  assert.deepEqual(errors, []);
  const files = ["label","dialog","combobox","navigation-menu","attachment"].map(name => "upstream/base/" + name + ".tsx")
    .concat(["reference/label-popups.tsx","reference/capture-label-popups.mjs"]);
  const sources = Object.fromEntries(await Promise.all(files.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
  const {commit} = JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
  await fs.writeFile(path.join(repo,"tests/fixtures/label-popups-browser.json"),
    JSON.stringify({commit, browser:browser.version(), sources, reports},null,2) + "\n");
  console.log("36 official popup and anchor Label states verified.");
} finally {
  await browser?.close();
  await server.close();
}
