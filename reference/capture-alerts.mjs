import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
export async function captureAlerts(page,artifacts){
  await page.setViewportSize({width:1040,height:740});
  for(const selected of ["nova","vega"]){
    await page.goto(`http://127.0.0.1:4185/?scene=alerts&style=${selected}`,{waitUntil:"networkidle"});
    await page.evaluate(()=>document.fonts.ready);
    const metrics=await page.locator('[role="alert"]').evaluateAll(nodes=>nodes.map(n=>{
      const s=getComputedStyle(n),b=n.getBoundingClientRect();
      return {id:n.dataset.testid,bounds:{x:b.x,y:b.y,width:b.width,height:b.height},padding:[s.paddingTop,s.paddingRight,s.paddingBottom,s.paddingLeft],gap:[s.rowGap,s.columnGap],columns:s.gridTemplateColumns,role:n.getAttribute("role"),parts:[...n.children].map(p=>{const r=p.getBoundingClientRect(),c=getComputedStyle(p);return{slot:p.getAttribute("data-slot")||p.tagName,x:r.x-b.x,y:r.y-b.y,width:r.width,height:r.height,color:c.color,font:c.fontWeight,line:c.lineHeight,row:c.gridRow,column:c.gridColumn}})};
    }));
    await fs.writeFile(path.join(artifacts,`browser-alerts-${selected}-metrics.json`),JSON.stringify(metrics,null,2)+"\n");
    const icon=metrics.find(n=>n.id==="light-alert-icon");assert.equal(icon.bounds.height,selected==="nova"?60:68);
    assert.equal(icon.parts[0].width,16);assert.equal(icon.parts[0].height,16);
    const action=metrics.find(n=>n.id==="light-alert-action");assert.equal(action.padding[1],"72px");
    assert.equal(action.parts.find(p=>p.slot==="alert-action").y,selected==="nova"?9:11);
    await page.screenshot({path:path.join(artifacts,`browser-alerts${selected==="nova"?"":"-vega"}.png`),animations:"disabled"});
    await page.getByTestId("light-alert-toggle").click();
    assert.equal(await page.getByTestId("light-alert-error").evaluate(n=>getComputedStyle(n).color),await page.getByTestId("light-alert-plain").evaluate(n=>getComputedStyle(n).color));
    await page.getByTestId("light-alert-dismiss").click();
    assert.equal(await page.getByTestId("light-alert-action").evaluate(n=>getComputedStyle(n).paddingRight),selected==="nova"?"10px":"16px");
    await page.screenshot({path:path.join(artifacts,`browser-alerts-updated${selected==="nova"?"":"-vega"}.png`),animations:"disabled"});
  }
}
