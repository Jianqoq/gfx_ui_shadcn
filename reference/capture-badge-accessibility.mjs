import assert from "node:assert/strict";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const port = 4389;
const server = await createServer({
  root,
  configLoader: "runner",
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-badge-ax"),
  optimizeDeps: { entries: ["badges.html"] },
  server: { port, strictPort: true },
});
const labels = { "plain-label": "Verified", "leading-label": "Verified",
  "placeholder-label": "Placeholder", "invalid-label": "Invalid" };
const controls = { "link-default": ["link", "default"], custom: ["button", "Custom button"] };
let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  });
  const context = await browser.newContext({ viewport: { width: 860, height: 420 } });
  const page = await context.newPage();
  const client = await context.newCDPSession(page);
  await client.send("Accessibility.enable");
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto(`http://127.0.0.1:${port}/badges.html?style=${style}&mode=${mode}`);
    await page.getByTestId("plain-label").waitFor();
    const { root } = await client.send("DOM.getDocument");
    const tree = (await client.send("Accessibility.getFullAXTree")).nodes;
    async function nodeFor(id) {
      const { nodeId } = await client.send("DOM.querySelector", {
        nodeId: root.nodeId, selector: `[data-testid="${id}"]`,
      });
      const { node } = await client.send("DOM.describeNode", { nodeId, depth: 1 });
      return node;
    }
    for (const [id, name] of Object.entries(labels)) {
      const node = await nodeFor(id);
      const text = node.children.find(child => child.nodeType === 3);
      const ax = tree.find(entry => entry.backendDOMNodeId === text.backendNodeId);
      assert.equal(ax.role.value, "StaticText", `${style}/${mode}/${id}`);
      assert.equal(ax.name.value, name);
      assert.equal(ax.ignored, false);
      assert(!(ax.properties ?? []).some(property => property.name === "focusable" && property.value.value));
    }
    for (const [id, [role, name]] of Object.entries(controls)) {
      const node = await nodeFor(id);
      const ax = tree.find(entry => entry.backendDOMNodeId === node.backendNodeId);
      assert.equal(ax.role.value, role, `${style}/${mode}/${id}`);
      assert.equal(ax.name.value, name);
      assert((ax.properties ?? []).some(property => property.name === "focusable" && property.value.value));
    }
  }
  console.log("Passed 24 pinned Badge accessibility cases.");
} finally {
  await browser?.close();
  await server.close();
}
