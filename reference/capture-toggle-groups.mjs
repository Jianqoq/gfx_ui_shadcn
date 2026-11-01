import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
export async function captureToggleGroups(page,artifacts){
  await page.setViewportSize({width:1040,height:900});
  for(const style of ["nova","vega"]){
    await page.goto(`http://127.0.0.1:4185/?scene=toggle-groups&style=${style}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
    const suffix=style==="nova"?"":"-vega";
    const metrics=await page.locator('[data-slot="toggle-group"], [data-slot="toggle-group-item"]').evaluateAll(nodes=>nodes.map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid,text:n.textContent,attributes:Object.fromEntries([...n.attributes].filter(a=>a.name.startsWith("data-")).map(a=>[a.name,a.value])),flow:s.flexDirection,align:s.alignItems,width:b.width,height:b.height,tabIndex:n.tabIndex,orientation:n.getAttribute("aria-orientation"),pressed:n.getAttribute("aria-pressed"),font:s.fontSize,weight:s.fontWeight,padding:[s.paddingLeft,s.paddingRight],radius:[s.borderTopLeftRadius,s.borderTopRightRadius,s.borderBottomRightRadius,s.borderBottomLeftRadius],border:[s.borderLeftWidth,s.borderTopWidth,s.borderRightWidth,s.borderBottomWidth],gap:s.gap}}));
    const single=metrics.find(n=>n.id==="light-single"),vertical=metrics.find(n=>n.id==="light-vertical");
    assert.equal(single.attributes["data-orientation"],"horizontal");assert.equal(single.attributes["data-horizontal"],undefined);
    assert.equal(vertical.flow,"column");assert.equal(vertical.attributes["data-orientation"],"vertical");
    const first=metrics.find(n=>n.id==="light-single-a");assert.deepEqual(first.radius,[style==="nova"?"10px":"8px","0px","0px",style==="nova"?"10px":"8px"]);assert.deepEqual(first.border,["1px","1px","1px","1px"]);
    await fs.writeFile(path.join(artifacts,`browser-toggle-groups-${style}-metrics.json`),JSON.stringify(metrics,null,2)+"\n");
    await page.mouse.move(1020,880);await page.screenshot({path:path.join(artifacts,`browser-toggle-groups${suffix}.png`),animations:"disabled"});
    const id=name=>page.getByTestId(`light-${name}`);
    const pressed=async(name,value)=>assert.equal(await id(name).getAttribute("aria-pressed"),String(value));
    const focused=async name=>assert.equal(await id(name).evaluate(n=>n===document.activeElement),true,name);
    await id("before").focus();await page.keyboard.press("Tab");await focused("single-a");await pressed("single-b",true);
    await page.keyboard.press("ArrowRight");await focused("single-b");await page.keyboard.press("ArrowRight");await focused("single-c");await pressed("single-c",false);
    await page.screenshot({path:path.join(artifacts,`browser-toggle-groups-focus${suffix}.png`),animations:"disabled"});
    await page.keyboard.press("Space");await pressed("single-c",true);await pressed("single-b",false);
    await page.keyboard.press("Space");await pressed("single-c",false);await page.keyboard.press("Space");await pressed("single-c",true);
    await page.keyboard.press("Shift+Tab");await focused("before");await page.keyboard.press("Tab");await focused("single-c");await page.keyboard.press("Tab");await focused("multiple-a");
    await page.keyboard.press("ArrowRight");await page.keyboard.press("Space");await pressed("multiple-a",true);await pressed("multiple-b",true);
    await id("veto-item").click();await pressed("veto-item",false);assert.equal(await id("group-status").textContent(),"Item veto");
    await id("veto-group").click();await pressed("veto-group",false);assert.equal(await id("group-status").textContent(),"Group veto");
    await id("controlled-a").click();await pressed("controlled-a",false);await pressed("controlled-b",true);
    await id("rtl-b").focus();await page.keyboard.press("ArrowRight");await focused("rtl-a");await page.keyboard.press("ArrowLeft");await focused("rtl-b");
    await id("vertical-Buy").focus();await page.keyboard.press("ArrowDown");await focused("vertical-Buy");await page.keyboard.press("ArrowRight");await focused("vertical-Sell");await page.keyboard.press("End");await focused("vertical-Longer label");await page.keyboard.press("Home");await focused("vertical-Buy");
    await id("disable-a").click();await id("before").focus();await page.keyboard.press("Tab");await focused("single-c");
    await id("hide-b").click();await id("single-c").focus();await page.keyboard.press("Home");await focused("single-c");
    await id("reset").click();await id("reverse").click();assert.deepEqual(await page.getByTestId("light-single").getByRole("button").allTextContents(),["C","A","B","Disabled"]);
    await id("single-c").focus();await page.keyboard.press("ArrowRight");await focused("single-a");await pressed("single-b",true);
    await page.mouse.move(1020,880);await page.screenshot({path:path.join(artifacts,`browser-toggle-groups-updated${suffix}.png`),animations:"disabled"});
  }
}
