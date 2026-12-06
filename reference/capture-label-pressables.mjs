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
  cacheDir: path.join(artifacts, ".vite-label-pressables"),
  optimizeDeps: {entries: ["label-pressables.html"]}, server: {port: 4372, strictPort: true}});
const cases = [
  {id:"toggle", state:"pressed", value:true, focus:"control"},
  {id:"toggle", state:"pressed", value:false, focus:"control", direct:true},
  {id:"toggle-disabled", state:"pressed", value:false, focus:"none", clicks:0},
  {id:"toggle-authored", state:"pressed", value:true, focus:"control", name:"Author name"},
  {id:"toggle-nonnative", state:"pressed", value:false, focus:"none", clicks:0,
    native:false, name:"Inner nonnative"},
  {id:"collapsible", state:"expanded", value:true, focus:"control"},
  {id:"accordion", state:"expanded", value:true, focus:"control"},
  {id:"select", state:"expanded", value:true, focus:"popup"},
  {id:"tab", state:"selected", value:true, focus:"control"}
];
let browser;
try {
  await server.listen();
  browser = await chromium.launch({executablePath: process.env.CHROME_PATH ??
    "C:/Program Files/Google/Chrome/Application/chrome.exe", headless:true});
  const page = await browser.newPage({viewport:{width:540, height:520}, deviceScaleFactor:1});
  const session = await page.context().newCDPSession(page);
  const errors = [], reports = [];
  page.on("pageerror", error => errors.push(error.message));
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4372/label-pressables.html?style=" + style + "&mode=" + mode);
    await page.getByTestId("toggle").waitFor();
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({path:path.join(artifacts, "browser-label-pressables-" + style + "-" + mode + ".png")});
    const phases = [];
    for (const {id, state, value, focus, direct = false, clicks = 1,
      native = true, name = "Label for " + id} of cases) {
      const caption = page.getByTestId(id);
      const control = page.locator("#" + id);
      const {root: document} = await session.send("DOM.getDocument");
      const {nodeId} = await session.send("DOM.querySelector",{nodeId:document.nodeId,selector:"#" + id});
      const {nodes} = await session.send("Accessibility.getPartialAXTree",{nodeId,fetchRelatives:false});
      assert.equal(nodes.find(node => !node.ignored)?.name?.value, name, id + " name");
      assert.equal(await caption.evaluate(el => el.closest("label")?.control?.id ?? null),
        native ? id : null, id + " label target");
      const old = await page.evaluate(id => window.labelButtonClicks[id] ?? 0, id);
      const box = await (direct ? control : caption).boundingBox();
      assert.ok(box, id + " click area");
      await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      const observed = await control.evaluate((el, attribute) => {
        const active = document.activeElement;
        const focus = active === el ? "control" : active?.closest('[data-slot="select-content"],[role="listbox"]') ? "popup" : "none";
        return {focus, value:el.getAttribute("aria-" + attribute) === "true",
          clicks:window.labelButtonClicks[el.id] ?? 0};
      }, state);
      observed.clicks -= old;
      assert.deepEqual(observed,{focus,value,clicks}, id + (direct ? " direct" : " label") +
        " focused " + await page.evaluate(() => document.activeElement?.outerHTML.slice(0, 140)));
      phases.push({id,state,direct,native,name,...observed});
      if (id === "select") await page.keyboard.press("Escape");
    }
    reports.push({style,mode,phases});
  }
  assert.deepEqual(errors, []);
  const files = ["label","toggle","collapsible","accordion","select","tabs"].map(name => "upstream/base/" + name + ".tsx")
    .concat(["reference/label-pressables.tsx","reference/capture-label-pressables.mjs"]);
  const sources = Object.fromEntries(await Promise.all(files.map(async file =>
    [file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
  const {commit} = JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
  await fs.writeFile(path.join(repo,"tests/fixtures/label-pressables-browser.json"),
    JSON.stringify({commit,browser:browser.version(),sources,reports},null,2) + "\n");
  console.log("36 official label/button interaction states verified.");
} finally {
  await browser?.close();
  await server.close();
}
