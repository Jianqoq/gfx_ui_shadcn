import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
export async function captureToggles(page,artifacts){
  await page.setViewportSize({width:1040,height:840});
  for(const selected of ["nova","vega"]){
    await page.goto(`http://127.0.0.1:4185/?scene=toggles&style=${selected}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
    const metrics=await page.locator('[data-slot="toggle"]').evaluateAll(nodes=>nodes.map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid,width:b.width,height:b.height,pressed:n.getAttribute("aria-pressed"),font:s.fontSize,line:s.lineHeight,weight:s.fontWeight,gap:s.columnGap,padding:[s.paddingLeft,s.paddingRight],border:s.borderLeftWidth,color:s.color,background:s.backgroundColor,radius:s.borderTopLeftRadius,shadow:s.boxShadow}}));
    await fs.writeFile(path.join(artifacts,`browser-toggles-${selected}-metrics.json`),JSON.stringify(metrics,null,2)+"\n");
    const icon=metrics.find(n=>n.id==="light-toggle-icon");assert.equal(icon.width,36);assert.equal(icon.height,selected==="nova"?32:36);
    await page.mouse.move(1020,820);await page.screenshot({path:path.join(artifacts,`browser-toggles${selected==="nova"?"":"-vega"}.png`),animations:"disabled"});
    const target=page.getByTestId("light-toggle-icon");await target.click();assert.equal(await target.getAttribute("aria-pressed"),"true");
    await page.keyboard.press("Space");assert.equal(await target.getAttribute("aria-pressed"),"false");await page.keyboard.press("Enter");assert.equal(await target.getAttribute("aria-pressed"),"true");
    const cancel=page.getByTestId("light-toggle-cancel");await cancel.click();assert.equal(await cancel.getAttribute("aria-pressed"),"false");assert.equal(await page.getByTestId("light-toggle-status").textContent(),"Canceled");
    const invalid=page.getByTestId("light-toggle-Invalid outline");await invalid.focus();await page.keyboard.press("Tab");await page.keyboard.press("Shift+Tab");assert.equal(await invalid.evaluate(n=>n.matches(":focus-visible")),true);
    await page.screenshot({path:path.join(artifacts,`browser-toggles-focus${selected==="nova"?"":"-vega"}.png`),animations:"disabled"});
    await page.getByTestId("light-toggle-custom-child").click();assert.equal(await page.getByTestId("light-toggle-status").textContent(),"Custom clicked");assert.equal(await page.getByTestId("light-toggle-custom").getAttribute("aria-pressed"),"false");
    await page.getByTestId("light-toggle-reconfigure").click();await page.getByTestId("light-toggle-custom-child").click();assert.equal(await page.getByTestId("light-toggle-status").textContent(),"Custom clicked");assert.equal(await page.getByTestId("light-toggle-custom").getAttribute("aria-pressed"),"false");
    await page.goto(`http://127.0.0.1:4185/?scene=toggles&style=${selected}&groups=1`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
    const group=page.getByTestId("light-group-single"),items=group.getByRole("button");
    assert.deepEqual(await items.evaluateAll(nodes=>nodes.map(n=>n.tabIndex)),[0,-1,-1,-1]);
    await items.nth(0).focus();await page.keyboard.press("ArrowRight");assert.equal(await items.nth(1).evaluate(n=>n===document.activeElement),true);assert.equal(await items.nth(1).getAttribute("aria-pressed"),"true");
    await page.keyboard.press("ArrowRight");assert.equal(await items.nth(3).evaluate(n=>n===document.activeElement),true);assert.equal(await items.nth(3).getAttribute("aria-pressed"),"false");await page.keyboard.press("Space");assert.equal(await items.nth(3).getAttribute("aria-pressed"),"true");assert.equal(await items.nth(1).getAttribute("aria-pressed"),"false");
    await page.keyboard.press("End");assert.equal(await items.nth(3).evaluate(n=>n===document.activeElement),true);await page.keyboard.press("Home");assert.equal(await items.nth(0).evaluate(n=>n===document.activeElement),true);
  }
}
