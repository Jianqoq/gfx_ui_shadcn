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
const server = await createServer({
  root, configFile:path.join(root, "vite.config.mjs"),
  cacheDir:path.join(artifacts, ".vite-label-sidebar"),
  resolve:{alias:{"@/registry/bases/base/hooks/use-mobile":path.join(repo,"upstream/build/use-mobile.ts")}},
  optimizeDeps:{entries:["label-sidebar.html"]},
  server:{port:4382, strictPort:true},
});
let browser;
try {
  await server.listen();
  browser = await chromium.launch({executablePath:process.env.CHROME_PATH ??
    "C:/Program Files/Google/Chrome/Application/chrome.exe", headless:true});
  const page = await browser.newPage({viewport:{width:960,height:410},deviceScaleFactor:1,reducedMotion:"reduce"});
  const cdp = await page.context().newCDPSession(page);
  const reports = [], errors = [];
  page.on("pageerror", error => errors.push(error.message));
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    await page.goto("http://127.0.0.1:4382/label-sidebar.html?style=" + style + "&mode=" + mode);
    await page.locator("#rail").waitFor();
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({path:path.join(artifacts, "browser-label-sidebar-" + style + "-" + mode + ".png")});
    const phases = [], names = [];
    for (const id of ["group","menu","authored","disabled","fieldset","primary","primary-link","sub-link","rail","trigger"]) {
      const {root: document} = await cdp.send("DOM.getDocument");
      const {nodeId} = await cdp.send("DOM.querySelector", {nodeId:document.nodeId, selector:"#" + id});
      const {nodes} = await cdp.send("Accessibility.getPartialAXTree", {nodeId,fetchRelatives:false});
      const owner = nodes.find(node => !node.ignored);
      assert.ok(owner, id);
      names.push({id,name:owner.name?.value ?? ""});
      const caption = page.locator('[data-caption="' + id + '"]');
      const link = id === "primary-link" || id === "sub-link";
      assert.equal(await caption.evaluate(node => node.closest("label").control?.id), link ? undefined : id);
      const area = await caption.boundingBox();
      assert.ok(area, id);
      await page.mouse.click(area.x + area.width / 2, area.y + area.height / 2);
      const result = await page.evaluate(id => ({
        id,
        focus:document.activeElement?.id || null,
        open:document.querySelector("output").dataset.open === "true",
        clicks:window.sidebarLabelCount[id] ?? 0,
        disabled:document.getElementById(id).matches(":disabled"),
      }), id);
      assert.equal(result.focus, result.disabled || link ? null : id, id);
      assert.equal(result.clicks, result.disabled || link || id === "rail" ? 0 : 1, id);
      assert.equal(result.open, id !== "rail", id);
      phases.push(result);
    }
    reports.push({style,mode,phases,names});
  }
  assert.deepEqual(errors, []);
  const files = ["sidebar","label","button"].map(name => "upstream/base/" + name + ".tsx")
    .concat(["reference/label-sidebar.tsx","upstream/build/use-mobile.ts"]);
  const sources = Object.fromEntries(await Promise.all(files.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
  const {commit} = JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
  await fs.writeFile(path.join(repo,"tests/fixtures/label-sidebar-browser.json"),
    JSON.stringify({commit,browser:browser.version(),sources,reports},null,2) + "\n");
  console.log("40 Sidebar caption clicks and 40 computed names captured from Chromium.");
} finally {
  await browser?.close();
  await server.close();
}
