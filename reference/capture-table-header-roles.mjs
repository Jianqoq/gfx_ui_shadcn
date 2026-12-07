import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = import.meta.dirname;
const cases = JSON.parse(await fs.readFile(path.join(root, "../tests/fixtures/table-header-role-cases.json"), "utf8"));
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs") });
let browser;
try {
 await server.listen();
 browser = await chromium.launch({
  executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  headless: true,
 });
 const page = await browser.newPage();
 const cdp = await page.context().newCDPSession(page);
 let count = 0;
 for (const style of ["nova", "vega"]) {
  await page.goto("http://127.0.0.1:4185/?scene=tables&headerRoles&style=" + style, { waitUntil: "networkidle" });
  const { root: document } = await cdp.send("DOM.getDocument");
  for (const mode of ["light", "dark"]) {
   for (const example of cases) {
    for (const [index, cell] of example.cells.entries()) {
     const id = [mode, example.id, index].join("-");
     const { nodeId } = await cdp.send("DOM.querySelector", { nodeId: document.nodeId, selector: '[data-testid="' + id + '"]' });
     assert.notEqual(nodeId, 0, id);
     const { nodes } = await cdp.send("Accessibility.getPartialAXTree", { nodeId, fetchRelatives: false });
     const node = nodes.find(node => !node.ignored);
     if (cell.hidden) {
      assert.equal(node, undefined, id);
     } else {
      assert.equal(node?.role?.value, cell.role ?? "cell", id);
      assert.equal(node?.name?.value ?? "", cell.text?.trim() ?? "", id);
     }
     count++;
    }
   }
  }
 }
 console.log("Official Table header roles and text: " + count + " inspected cells");
} finally {
 await browser?.close();
 await server.close();
}
