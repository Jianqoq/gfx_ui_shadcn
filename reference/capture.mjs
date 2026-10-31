import "./generate.mjs";
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { createServer } from "vite";
import { chromium } from "playwright-core";
const artifacts = path.resolve(import.meta.dirname, "../artifacts");
await fs.mkdir(artifacts,{recursive:true});
const server = await createServer({root:import.meta.dirname, configFile:path.join(import.meta.dirname,"vite.config.mjs")});
let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
  const page=await browser.newPage({viewport:{width:920,height:750},deviceScaleFactor:1});
  const errors=[]; page.on("pageerror",e=>errors.push(e.message));
  await page.goto("http://127.0.0.1:4185/",{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  await page.getByTestId("light-checkbox-Unchecked").waitFor();
  assert.deepEqual(errors,[]);
  await page.screenshot({path:path.join(artifacts,"browser-controls.png")});
  const metrics=await page.locator('[data-testid]').evaluateAll(nodes=>nodes.map(n=>{
    const b=n.getBoundingClientRect(),c=getComputedStyle(n);
    return {id:n.dataset.testid,width:b.width,height:b.height,color:c.color,background:c.backgroundColor,fontSize:c.fontSize,fontWeight:c.fontWeight,borderRadius:c.borderRadius,boxShadow:c.boxShadow,opacity:c.opacity,tag:n.tagName,disabled:n.hasAttribute("data-disabled")};
  }));
  await fs.writeFile(path.join(artifacts,"browser-controls-metrics.json"),JSON.stringify(metrics,null,2)+"\n");
  await page.getByTestId("light-checkbox-Unchecked").click();
  assert.equal(await page.getByTestId("light-checkbox-Unchecked").getAttribute("aria-checked"),"true");
  await page.keyboard.press("Tab"); await page.keyboard.press("Space");
  assert.equal(await page.getByTestId("light-checkbox-Checked").getAttribute("aria-checked"),"false");
  await page.keyboard.press("Tab"); await page.keyboard.press("Enter");
  assert.equal(await page.getByTestId("light-checkbox-Mixed").getAttribute("aria-checked"),"mixed");
  assert.equal(await page.getByTestId("light-checkbox-Mixed").locator("..").locator("input[type=checkbox]").isChecked(),false);
  await page.keyboard.press("Space");
  assert.equal(await page.getByTestId("light-checkbox-Mixed").locator("..").locator("input[type=checkbox]").isChecked(),true);
  await page.keyboard.press("Tab"); await page.keyboard.press("Space");
  assert.equal(await page.getByTestId("light-checkbox-Read only").getAttribute("aria-checked"),"false");
  await page.keyboard.press("Tab");
  assert.equal(await page.getByTestId("light-checkbox-Invalid").evaluate(n=>n===document.activeElement),true);
  await page.getByTestId("light-switch-Notifications").click(); await page.keyboard.press("Space");
  assert.equal(await page.getByTestId("light-switch-Notifications").getAttribute("aria-checked"),"false");
  await page.keyboard.press("Enter");
  assert.equal(await page.getByTestId("light-switch-Notifications").getAttribute("aria-checked"),"true");
  await page.getByTestId("light-complete").click();
  assert.equal(await page.getByTestId("light-progress").getAttribute("aria-valuenow"),"100");
  assert.equal(await page.getByTestId("dark-progress").getAttribute("aria-valuenow"),"42");
  await page.setViewportSize({width:1000,height:760});
  await page.goto("http://127.0.0.1:4185/?scene=foundation",{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  await page.getByRole("button",{name:"Default",exact:true}).click();
  await page.screenshot({path:path.join(artifacts,"browser-foundation.png"),animations:"disabled"});
  await page.setViewportSize({width:920,height:580});
  await page.goto("http://127.0.0.1:4185/?scene=buttons",{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  await page.screenshot({path:path.join(artifacts,"browser-buttons.png"),animations:"disabled"});
  const button = page.getByTestId("light-button-Default");
  const translate = () => button.evaluate(n=>{
    n.getAnimations().forEach(a=>a.finish());
    return getComputedStyle(n).translate;
  });
  await button.hover(); await page.mouse.down(); assert.equal(await translate(),"0px 1px");
  await page.mouse.move(919,570); assert.equal(await translate(),"0px 1px"); await page.mouse.up();
  await button.focus(); await page.keyboard.down("Space"); assert.equal(await translate(),"0px 1px"); await page.keyboard.up("Space");
  await page.keyboard.down("Enter"); assert.equal(await translate(),"none"); await page.keyboard.up("Enter");
  const popup = page.getByTestId("light-button-Popup");
  await popup.focus(); await page.keyboard.down("Space");
  assert.equal(await popup.evaluate(n=>{n.getAnimations().forEach(a=>a.finish());return getComputedStyle(n).translate}),"none");
  await page.keyboard.up("Space");
  const buttonMetrics=[];
  for (const mode of ["light","dark"]) {
    for (const variant of ["outline","secondary","ghost"]) {
      const control=page.getByTestId(`${mode}-button-Expanded ${variant}`);
      const read=()=>control.evaluate(n=>{n.getAnimations().forEach(a=>a.finish());const c=getComputedStyle(n);return {background:c.backgroundColor,color:c.color}});
      await page.mouse.move(919,570); const normal=await read();
      await control.hover(); const hovered=await read();
      buttonMetrics.push({mode,variant,normal,hovered});
    }
  }
  await fs.writeFile(path.join(artifacts,"browser-button-states.json"),JSON.stringify(buttonMetrics,null,2)+"\n");
  assert.equal(buttonMetrics[3].normal.background,"oklab(1 0 0 / 0.045)");
  assert.equal(buttonMetrics[3].hovered.background,"oklab(1 0 0 / 0.075)");
  assert.equal(buttonMetrics[5].hovered.background,"oklab(0.269 0 0 / 0.5)");
  await page.mouse.move(919,570);
  await page.getByTestId("dark-button-Destructive").focus();
  await page.screenshot({path:path.join(artifacts,"browser-buttons-focus.png"),animations:"disabled"});
  await page.getByTestId("light-button-Link").hover();
  await page.screenshot({path:path.join(artifacts,"browser-buttons-link.png"),animations:"disabled"});
  await page.setViewportSize({width:920,height:640});
  await page.goto("http://127.0.0.1:4185/?scene=layout",{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  await page.screenshot({path:path.join(artifacts,"browser-layout-parts.png"),animations:"disabled"});
  const ratios=await page.locator('[data-slot="aspect-ratio"]').evaluateAll(nodes=>nodes.map(n=>{const b=n.getBoundingClientRect();return [b.width,b.height]}));
  assert.deepEqual(ratios,[[320,180],[120,120],[320,180],[120,120]]);
  await page.setViewportSize({width:920,height:400});
  await page.goto("http://127.0.0.1:4185/?scene=loading",{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  for (const [time,opacity] of [[0,1],[500,.75],[1000,.5],[1500,.75],[2000,1]]) {
    const actual=await page.locator('[data-slot="skeleton"]').first().evaluate((n,time)=>{const a=n.getAnimations()[0];a.pause();a.currentTime=time;return Number(getComputedStyle(n).opacity)},time);
    assert.ok(Math.abs(actual-opacity)<.00001);
  }
  await page.screenshot({path:path.join(artifacts,"browser-loading.png"),animations:"disabled"});
  assert.deepEqual(errors,[]);
  console.log("Official Base 1.6.0 browser reference and keyboard acceptance passed");
} finally { await browser?.close(); await server.close(); }
