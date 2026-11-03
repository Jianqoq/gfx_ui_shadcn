import assert from "node:assert/strict"; import fs from "node:fs/promises"; import path from "node:path";
import { createServer } from "vite"; import { chromium } from "playwright-core";
const root = import.meta.dirname, artifacts = path.join(root, "../artifacts"), server = await createServer({ root, configFile: path.join(root, "vite.config.mjs") }); let browser;
try {
  await server.listen(); browser = await chromium.launch({ executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true }); const page = await browser.newPage({ viewport: { width: 1040, height: 1100 }, deviceScaleFactor: 1 }); const errors = []; page.on("pageerror", e => errors.push(e.message)); const evidence = [];
  async function visit(style, scene = "", mode = "light", align = "true") { await page.goto(`http://127.0.0.1:4185/?scene=selects&style=${style}&case=${scene}&mode=${scene ? mode : ""}&align=${align}`, { waitUntil: "networkidle" }); await page.evaluate(() => document.fonts.ready); }
  async function record(id) { return await page.evaluate(id => { const state = document.querySelector(`[data-testid="${id}-state"]`); const trigger = document.querySelector(`[data-testid="${id}-trigger"]`); const content = document.querySelector(`[data-testid="${id}-content"]`); return { state: JSON.parse(state.textContent), open: trigger.getAttribute("aria-expanded"), value: document.querySelector(`[data-testid="${id}-value"]`).textContent, focused: document.activeElement?.getAttribute("data-testid"), highlighted: [...document.querySelectorAll('[data-slot="select-item"]')].filter(n => n.hasAttribute("data-highlighted")).map(n => n.getAttribute("data-testid")), selected: [...document.querySelectorAll('[data-slot="select-item"]')].filter(n => n.getAttribute("aria-selected") === "true").map(n => n.getAttribute("data-testid")), content: content ? { role: content.getAttribute("role"), display: getComputedStyle(content).display } : null }; }, id); }
  for (const style of ["nova", "vega"]) {
    await visit(style); const boxes = await page.evaluate(() => [...document.querySelectorAll('[data-testid]')].filter(n => getComputedStyle(n).display !== "none").map(n => { const b = n.getBoundingClientRect(), s = getComputedStyle(n); return { id: n.dataset.testid, box: { x: b.x, y: b.y, width: b.width, height: b.height }, role: n.getAttribute("role"), font: s.fontSize, line: s.lineHeight, padding: [s.paddingLeft, s.paddingRight, s.paddingTop, s.paddingBottom], color: s.color, background: s.backgroundColor, radius: s.borderRadius, border: s.borderWidth, shadow: s.boxShadow }; })); await page.screenshot({ path: path.join(artifacts, `browser-selects-${style}.png`) }); const operations = [];
    for (const name of ["default", "selected", "multiple", "readonly", "disabled", "cancel-value", "cancel-open", "controlled"]) {
      await visit(style, name); const id = `light-${name}`, trigger = page.getByTestId(`${id}-trigger`); if (name === "disabled") { operations.push({ name, action: "initial", result: await record(id) }); continue; } await trigger.focus(); await page.waitForTimeout(30); await page.keyboard.press("ArrowDown"); await page.waitForTimeout(150); operations.push({ name, action: "ArrowDown", result: await record(id) });
      if (name !== "readonly" && name !== "cancel-open") { await page.keyboard.press("ArrowDown"); await page.keyboard.press("Enter"); await page.waitForTimeout(150); operations.push({ name, action: "ArrowDown Enter", result: await record(id) }); } await page.keyboard.press("Escape"); await page.waitForTimeout(150);
    }
    for (const align of ["true", "false"]) { await visit(style, "selected", "light", align); await page.getByTestId("light-selected-trigger").click(); await page.waitForTimeout(180); const result = await record("light-selected"); const geometry = await page.evaluate(() => [...document.querySelectorAll('[data-testid], [data-slot="select-scroll-up-button"], [data-slot="select-scroll-down-button"]')].map(n => { const b = n.getBoundingClientRect(), s = getComputedStyle(n); return { id: n.getAttribute("data-testid") || n.getAttribute("data-slot"), box: { x: b.x, y: b.y, width: b.width, height: b.height }, display: s.display, role: n.getAttribute("role"), color: s.color, background: s.backgroundColor, padding: [s.paddingLeft, s.paddingRight, s.paddingTop, s.paddingBottom], font: s.fontSize, line: s.lineHeight }; })); operations.push({ name: "selected", action: `pointer align=${align}`, result, geometry }); await page.screenshot({ path: path.join(artifacts, `browser-selects-${style}-open-align-${align}.png`) }); }
    for (const mode of ["light","dark"]) {
      await visit(style,"selected",mode,"true");
      const id=`${mode}-selected`;
      await page.getByTestId(`${id}-trigger`).click();
      await page.waitForTimeout(160);
      const geometry=await page.evaluate(()=>[...document.querySelectorAll('[data-testid]')].map(n=>{
        const b=n.getBoundingClientRect(),s=getComputedStyle(n);
        return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},background:s.backgroundColor,color:s.color};
      }));
      const popup=geometry.find(n=>n.id===`${id}-content`);
      assert.notEqual(popup.background,"rgba(0, 0, 0, 0)","the real Portal must inherit its source theme variables");
      const prefix=path.join(artifacts,`browser-select-popup-${style}-${mode}-selected`);
      await page.screenshot({path:`${prefix}.png`});
      await fs.writeFile(`${prefix}.json`,JSON.stringify(geometry,null,2)+"\n");
    }
    evidence.push({ style, boxes, operations });
  }
  assert.deepEqual(errors, []); for (const { style, operations } of evidence) { const op = (name, action) => operations.find(o => o.name === name && o.action === action).result; assert.equal(op("readonly", "ArrowDown").open, "false"); assert.equal(op("cancel-open", "ArrowDown").open, "false"); assert.equal(op("selected", "ArrowDown Enter").value, "Blueberry"); assert.equal(op("controlled", "ArrowDown Enter").value, "Banana"); }
  await fs.writeFile(path.join(root, "../tests/fixtures/select-browser.json"), JSON.stringify(evidence, null, 2) + "\n"); console.log("Pinned official Select geometry and actual keyboard/pointer/control contracts captured");
} finally { await browser?.close(); await server.close(); }
