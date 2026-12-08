import assert from "node:assert/strict";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const port = 4391;
const server = await createServer({
  root,
  configLoader: "runner",
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-bubble-ax"),
  optimizeDeps: { entries: ["index.html"] },
  server: { port, strictPort: true },
});
const labels = {
  "default-start-content": "default / start",
  "default-end-content": "default / end",
  "default-start-reactions": "+2",
  "default-end-reactions": "+2",
};

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  });
  const context = await browser.newContext({ viewport: { width: 640, height: 840 } });
  const page = await context.newPage();
  const client = await context.newCDPSession(page);
  await client.send("Accessibility.enable");
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto(`http://127.0.0.1:${port}/?scene=bubbles&style=${style}&mode=${mode}`);
    await page.getByTestId("default-end-reactions").waitFor();
    const { root: document } = await client.send("DOM.getDocument");
    const { nodes } = await client.send("Accessibility.getFullAXTree");
    for (const [id, expected] of Object.entries(labels)) {
      const { nodeId } = await client.send("DOM.querySelector", {
        nodeId: document.nodeId,
        selector: `[data-testid="${id}"]`,
      });
      const { node } = await client.send("DOM.describeNode", { nodeId, depth: 1 });
      const text = node.children.find(child => child.nodeType === 3);
      const item = nodes.find(node => node.backendDOMNodeId === text.backendNodeId);
      assert.equal(item?.role.value, "StaticText", `${style}/${mode}/${id}`);
      assert.equal(item.name.value, expected);
      assert.equal(item.ignored, false);
      assert(!(item.properties ?? []).some(property => property.name === "focusable" && property.value.value));
    }
  }
  console.log("Passed 16 pinned Bubble accessibility cases.");
} finally {
  await browser?.close();
  await server.close();
}
