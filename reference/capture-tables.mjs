import assert from "node:assert/strict";
import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,artifacts=path.join(root,"../artifacts");
const spans=Boolean(process.env.SHADCN_TEST_TABLE_ROW_SPAN);
const sections=Boolean(process.env.SHADCN_TEST_TABLE_SECTIONS);
const controls=Boolean(process.env.SHADCN_TEST_TABLE_CONTROLS);
const rtl=Boolean(process.env.SHADCN_TEST_TABLE_RTL);
const columns=Boolean(process.env.SHADCN_TEST_TABLE_COLUMNS);
const columnCollapse=Boolean(process.env.SHADCN_TEST_TABLE_COLUMN_COLLAPSE);
const columnPaint=Boolean(process.env.SHADCN_TEST_TABLE_COLUMN_PAINT);
const sizing=Boolean(process.env.SHADCN_TEST_TABLE_SIZING);
const blockSizing=Boolean(process.env.SHADCN_TEST_TABLE_BLOCK_SIZING);
const captionSizing=Boolean(process.env.SHADCN_TEST_TABLE_CAPTION_SIZING);
const wrapping=Boolean(process.env.SHADCN_TEST_TABLE_WRAPPING);
const mixedFlow=Boolean(process.env.SHADCN_TEST_TABLE_MIXED_FLOW);
const capture = mixedFlow ? "table-mixed-flow" : wrapping ? "table-cell-wrapping" : captionSizing ? "table-caption-sizing" : blockSizing ? "table-block-sizing" : sizing ? "table-sizing" : columnPaint ? "table-column-paint" : columns ? "table-columns" : columnCollapse ? "table-column-collapse" : rtl ? "table-rtl" : controls ? "table-controls" : sections ? "table-sections" : spans ? "table-spans" : "tables";
async function verifyCaptionAccessibility(page) {
 const session=await page.context().newCDPSession(page);
 try {
  const {root}=await session.send("DOM.getDocument");
  for (const mode of ["light","dark"]) {
   const selector='[data-testid="'+mode+'-caption-multiple-table"]';
   const table=page.locator(selector);
   const {nodeId}=await session.send("DOM.querySelector",{nodeId:root.nodeId,selector});
   const inspect=async()=>{
    const {nodes}=await session.send("Accessibility.getPartialAXTree",{nodeId,fetchRelatives:false});
    const node=nodes.find(node=>node.role?.value==="table");
    return [node?.name?.value,node?.description?.value];
   };
   assert.deepEqual(await inspect(),["Short report",undefined]);
   await table.evaluate(node=>node.setAttribute("aria-label","Explicit table name"));
   assert.deepEqual(await inspect(),["Explicit table name","Short report"]);
   await table.evaluate(node=>{node.removeAttribute("aria-label");node.caption.hidden=true;});
   assert.deepEqual(await inspect(),["VeryLongCaptionWithoutAnyBreakOpportunity",undefined]);
   await table.evaluate(node=>node.caption.remove());
   assert.deepEqual(await inspect(),["VeryLongCaptionWithoutAnyBreakOpportunity",undefined]);
  }
 } finally {
  await session.detach();
 }
}
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:1040,height:(captionSizing||columnCollapse)?1344:1100},deviceScaleFactor:1});const errors=[];page.on("pageerror",e=>errors.push(e.message));const all=[];
 for(const style of ["nova","vega"]) {
  await page.goto(`http://127.0.0.1:4185/?scene=tables&style=${style}${mixedFlow?"&mixedFlow":wrapping?"&wrapping":captionSizing?"&captionSizing":blockSizing?"&blockSizing":sizing?"&sizing":columnPaint?"&columnPaint":columns?"&columns":columnCollapse?"&columnCollapse":rtl?"&rtl":controls?"&controls":sections?"&sections":spans?"&rowSpans":""}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
  const rows=await page.evaluate(controls=>[...document.querySelectorAll("[data-testid]")].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},role:n.tagName.toLowerCase(),padding:[s.paddingTop,s.paddingRight,s.paddingBottom,s.paddingLeft],font:s.fontSize,line:s.lineHeight,weight:s.fontWeight,color:s.color,background:s.backgroundColor,border:[s.borderTopWidth,s.borderBottomWidth],scrollWidth:n.scrollWidth,...(controls?{focusable:n.tabIndex>=0,invokable:n.tagName==="BUTTON"||n.getAttribute("role")==="checkbox"}:{})}}),controls||columnCollapse||mixedFlow);
  const get=id=>rows.find(r=>r.id===`light-${id}`);
  if(mixedFlow){
   const cell=(fixture,child)=>get(`${fixture}-body-cell-0-0-${child}`).box;
   assert.equal(cell("mixed-overlay","start").y,cell("mixed-overlay","next").y);
   assert.equal(cell("mixed-overlay","block").y,cell("mixed-overlay","start").y+20);
   assert.equal(cell("mixed-wrap","wrap").y,cell("mixed-wrap","end").y+20);
   assert.equal(cell("mixed-rtl","start").x,cell("mixed-rtl","next").x+62);
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   for(const mode of ["light","dark"]){
    const button=page.getByTestId(`${mode}-mixed-control-body-cell-0-0-details-control`);
    assert.equal(await button.getAttribute("aria-expanded"),"false");
    await button.click();
    assert.equal(await button.getAttribute("aria-expanded"),"true");
   }
   all.push({style,rows,scrolled:[]});
   continue;
  }
  if(columnCollapse){
   const box=id=>get(id).box;
   assert.equal(box("collapse-open-table").width,300);
   assert.equal(box("collapse-middle-table").width,210);
   assert.equal(box("collapse-middle-body-cell-0-1").width,0);
   assert.equal(box("collapse-middle-body-cell-1-0").width,70);
   assert.equal(box("collapse-rtl-body-cell-0-2").x,box("collapse-rtl-table").x);
   assert.equal(box("collapse-all-table").width,0);
   assert.equal(box("collapse-caption-table").width,342);
   assert.equal(box("collapse-override-table").width,90);
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   const ax=await page.context().newCDPSession(page);
   try {
    const {root}=await ax.send("DOM.getDocument");
    for(const mode of ["light","dark"]){
     const id=`${mode}-collapse-interaction-body-cell-2-1`;
     const {nodeId}=await ax.send("DOM.querySelector",{nodeId:root.nodeId,selector:`[data-testid="${id}"]`});
     const {nodes}=await ax.send("Accessibility.getPartialAXTree",{nodeId});
     assert.ok(nodes.some(node=>!node.ignored&&node.role?.value==="cell"&&node.name?.value==="Inside collapse"));
     assert.ok(nodes.some(node=>!node.ignored&&node.role?.value==="button"&&node.name?.value==="Inside collapse"));
    }
   } finally {
    await ax.detach();
   }
   for(const mode of ["light","dark"]){
    const id=`${mode}-collapse-interaction-body-cell-1-0`;
    const cell=await page.getByTestId(id).boundingBox();
    const button=page.getByTestId(`${id}-control`);
    const rect=await button.boundingBox();
    const x=cell.x+cell.width+4,y=rect.y+rect.height/2;
    assert.ok(x<rect.x+rect.width);
    await page.mouse.click(x,y);
    assert.equal(await button.getAttribute("aria-expanded"),"true");
    await page.mouse.click(rect.x+16,y);
    assert.equal(await button.getAttribute("aria-expanded"),"false");
    const collapsed=page.getByTestId(`${mode}-collapse-interaction-body-cell-2-1-control`);
    const hiddenRect=await collapsed.boundingBox();
    await page.mouse.click(hiddenRect.x+16,hiddenRect.y+hiddenRect.height/2);
    assert.equal(await collapsed.getAttribute("aria-expanded"),"true");
   }
   const textLines=await page.evaluate(()=>["light","dark"].map(mode=>{
    const cell=document.querySelector('[data-testid="'+mode+'-collapse-wrap-body-cell-1-0"]');
    const range=document.createRange();
    range.selectNodeContents(cell);
    return {id:cell.dataset.testid,lines:[...range.getClientRects()].map(rect=>rect.toJSON())};
   }));
   assert.ok(textLines.every(entry=>entry.lines.length===5));
   all.push({style,rows,scrolled:[],textLines});
   continue;
  }
  if(columnPaint){
   await page.screenshot({path:path.join(artifacts,"browser-"+capture+"-"+style+".png")});
   for(const mode of ["light","dark"]){
    const id=mode+"-paint-scroll-table";
    await page.getByTestId(id).evaluate(table=>table.parentElement.scrollLeft=80);
    assert.equal(await page.getByTestId(id).evaluate(table=>table.parentElement.scrollLeft),80);
   }
   await page.mouse.move(1000,1050);
   const scrolled=await page.evaluate(()=>[...document.querySelectorAll('[data-testid*="-paint-scroll-"]')].map(node=>{
    const {x,y,width,height}=node.getBoundingClientRect();
    return {id:node.dataset.testid,box:{x,y,width,height}};
   }));
   await page.screenshot({path:path.join(artifacts,"browser-"+capture+"-"+style+"-scroll.png")});
   all.push({style,rows,scrolled});
   continue;
  }
  if(columns){
   const fixtures=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/table-column-cases.json"),"utf8"));
   for(const mode of ["light","dark"]){
    const box=id=>rows.find(row=>row.id===`${mode}-${id}`).box;
    for(const test of fixtures){
     const grid=box(`${test.id}-table`);
     assert.equal(grid.width,test.expected.grid,test.id);
     let edge=test.gridDirection==="rtl"?grid.x+grid.width:grid.x;
     for(const [index,width] of test.expected.widths.entries()){
      const cell=box(`${test.id}-body-cell-0-${index}`);
      assert.equal(cell.width,width,`${test.id} cell ${index}`);
      const rightToLeft=test.gridDirection==="rtl";
      assert.equal(rightToLeft?cell.x+cell.width:cell.x,edge,`${test.id} track ${index}`);
      edge+=rightToLeft?-width:width;
     }
    }
   }
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   all.push({style,rows,scrolled:[]});
   continue;
  }
  if(wrapping){
   const box=id=>get(id).box;
   assert.equal(box("wrap-default-table").width,478.359375);
   assert.equal(box("wrap-normal-table").width,180);
   assert.equal(box("wrap-normal-body-row-0").height,116);
   assert.equal(box("wrap-auto-body-row-0").height,56);
   assert.equal(box("wrap-maximum-body-cell-0-0").width,125.109375);
   assert.equal(box("wrap-unbreakable-table").width,376.921875);
   assert.equal(box("wrap-anywhere-body-row-0").height,76);
   assert.ok(box("wrap-head-head-row-0").height>40);
   const textLines=await page.evaluate(()=>[...document.querySelectorAll('[data-testid*="-wrap-"][data-testid$="-cell-0-0"]')].map(cell=>{
    const range=document.createRange();
    range.selectNodeContents(cell);
    return {id:cell.dataset.testid,lines:[...range.getClientRects()].map(rect=>rect.toJSON())};
   }));
   assert.equal(textLines.find(entry=>entry.id==="light-wrap-normal-body-cell-0-0").lines.length,5);
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   all.push({style,rows,scrolled:[],textLines});
   continue;
  }
  if(captionSizing){
   const box=id=>get(id).box;
   assert.equal(box("caption-word-table").width,308.28125);
   assert.equal(box("caption-grid-limit-table").width,box("caption-word-table").width);
   assert.equal(box("caption-wrap-table").width,180);
   assert.equal(box("caption-wrap-caption").height,60);
   assert.equal(box("caption-fixed-table").width,264);
   assert.equal(box("caption-max-table").width,180);
   assert.equal(box("caption-max-caption").width,120);
   for(const mode of ["light","dark"]){
    for(const direction of ["ltr","rtl"]){
     const caption=page.getByTestId(`${mode}-caption-mixed-${direction}-caption`);
     const lines=await caption.evaluate(node=>{
      const host=node.getBoundingClientRect();
      const range=document.createRange();
      range.selectNodeContents(node);
      const byLine=new Map();
      for(const rect of range.getClientRects()){
       if(rect.width===0) continue;
       const [left,right]=byLine.get(rect.top)??[Infinity,-Infinity];
       byLine.set(rect.top,[Math.min(left,rect.left-host.left),Math.max(right,rect.right-host.left)]);
      }
      return [...byLine].sort(([a],[b])=>a-b).map(([,edges])=>edges);
     });
     assert.deepEqual(lines,[[20.046875,99.953125],direction==="ltr"?[0,308.28125]:[-188.28125,120],[5.359375,114.640625]]);
    }
   }
   assert.equal(box("caption-multiple-caption-0").width,box("caption-multiple-caption-1").width);
   assert.equal(box("caption-multiple-caption-1").y-box("caption-multiple-caption-0").y,36);
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   for(const mode of ["light","dark"]){
    const id=`${mode}-caption-word-table`;
    const viewport=await page.getByTestId(id).evaluate(node=>{
     const {x,y,width,height}=node.parentElement.getBoundingClientRect();
     return {x,y,width,height};
    });
    await page.mouse.move(viewport.x+viewport.width/2,viewport.y+viewport.height/2);
    await page.mouse.wheel(80,0);
    await page.waitForFunction(id=>document.querySelector(`[data-testid="${id}"]`).parentElement.scrollLeft===80,id);
   }
   await page.mouse.move(1000,1050);
   const scrolled=await page.evaluate(()=>[...document.querySelectorAll('[data-testid*="-caption-word-"]')].map(node=>{
    const {x,y,width,height}=node.getBoundingClientRect();
    return {id:node.dataset.testid,box:{x,y,width,height}};
   }));
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}-scroll.png`)});
   await verifyCaptionAccessibility(page);
   all.push({style,rows,scrolled});
   continue;
  }
  if(blockSizing){
   const height=id=>get(id).box.height;
   assert.equal(height("height-grid-table"),204);
   assert.equal(height("height-grid-body-row-0"),45.75);
   assert.equal(height("height-section-fixed-body"),90);
   assert.equal(height("height-minmax-table"),134);
   assert.equal(height("height-viewport-table"),130);
   assert.equal(height("height-span-body-cell-0-0"),90);
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   all.push({style,rows,scrolled:[]});
   continue;
  }
  if(sizing){
   const width=id=>get(id).box.width;
   assert.equal(width("sizing-preferred-head-0"),124);
   assert.equal(width("sizing-minimum-table"),420);
   assert.equal(width("sizing-percent-head-0"),144);
   assert.equal(width("sizing-max-table"),300);
   assert.equal(width("sizing-content-table"),160);
   for(const [row,expected] of [39.265625,78.53125,19.625].entries()){
    assert.equal(width(`sizing-content-body-cell-${row}-0-content`),expected);
   }
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   all.push({style,rows,scrolled:[]});
   continue;
  }
  if(rtl){
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   for(const mode of ["light","dark"]){
    for(const [fixture,delta] of [["rtl-overflow",-80],["rtl-local",80]]){
     const id=`${mode}-${fixture}-table`;
     const table=page.getByTestId(id);
     const box=await table.evaluate(element=>{
      const viewport=element.parentElement;
      const {x,y,width,height}=viewport.getBoundingClientRect();
      return {x,y,width,height,direction:getComputedStyle(viewport).direction,grid:getComputedStyle(element).direction};
     });
     assert.equal(box.direction,delta<0?"rtl":"ltr");
     assert.equal(box.grid,"rtl");
     await page.mouse.move(box.x+box.width/2,box.y+box.height/2);
     await page.mouse.wheel(delta,0);
     await page.waitForFunction(([id,delta])=>document.querySelector(`[data-testid="${id}"]`).parentElement.scrollLeft===delta,[id,delta]);
    }
   }
   await page.mouse.move(1000,1050);
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}-scroll.png`),animations:"disabled"});
   const scrolled=await page.evaluate(()=>[...document.querySelectorAll("[data-testid]")].filter(n=>/rtl-(overflow|local)-/.test(n.dataset.testid)).map(n=>{
    const {x,y,width,height}=n.getBoundingClientRect();
    return {id:n.dataset.testid,box:{x,y,width,height}};
   }));
   all.push({style,rows,scrolled});
   continue;
  }
  if(controls){
   assert.equal(get("control-states-head-0").padding[1],"0px");
   assert.equal(get("control-states-cell-0-0").padding[1],"0px");
   assert.equal(get("control-states-cell-1-0").padding[1],"8px");
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   for(const mode of ["light","dark"]) {
    for(const row of [0,1]){
     const button=page.getByTestId(`${mode}-control-states-cell-${row}-2-control`);
     await button.click();
     assert.equal(await button.getAttribute("aria-expanded"),"true");
     const id=`${mode}-control-states-row-${row}`;
     const bounds=await page.getByTestId(id).evaluate(element=>{
      const {x,y,width,height}=element.getBoundingClientRect();
      return {x,y,width,height};
     });
     assert.deepEqual(bounds,rows.find(row=>row.id===id).box);
    }
   }
   await page.mouse.move(1000,1050);
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}-open.png`),animations:"disabled"});
   for(const mode of ["light","dark"]) {
    const button=page.getByTestId(`${mode}-control-states-cell-0-2-control`);
    await button.click();
    assert.equal(await button.getAttribute("aria-expanded"),"false");
   }
   await page.mouse.move(1000,1050);
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}-closed.png`),animations:"disabled"});
   all.push({style,rows,scrolled:[]});
   continue;
  }
  if(sections){
   const y=id=>get(id).box.y;
   for (const fixture of ["section-order","section-empty"]) {
    const order=["first-header","body-start","body-middle","second-header","second-footer","body-end","first-footer"];
    const actual=order.map(id=>y(`${fixture}-${id}`));
    assert.deepEqual(actual,actual.toSorted((a,b)=>a-b));
   }
   assert.equal(get("section-empty-first-header").box.height,0);
   assert.equal(get("section-empty-first-footer").box.height,0);
   assert.equal(y("section-exterior-first-footer")-y("section-exterior-table"),0.5);
   await page.screenshot({path:path.join(artifacts,`browser-${capture}-${style}.png`)});
   all.push({style,rows,scrolled:[]});
   continue;
  }
  if(spans){
   const bottom=id=>get(id).box.y+get(id).box.height;
   assert.equal(bottom("span-mixed-cell-0-0"), bottom("span-mixed-row-1"));
   assert.equal(bottom("span-mixed-cell-0-2"), bottom("span-mixed-row-2"));
   assert.equal(bottom("span-boundary-cell-0-0"),get("span-boundary-body-2").box.y);
   assert.equal(bottom("span-boundary-cell-0-1"),get("span-boundary-body-2").box.y);
   assert.equal(get("span-height-cell-0-0").box.height>=136,true);
   assert.equal(get("span-empty-row-second-row-0").box.height,0);
   assert.equal(get("span-empty-row-second-row-1").box.height,52);
   await page.screenshot({ path:path.join(artifacts,`browser-table-spans-${style}.png`) });
   all.push({style,rows,scrolled:[]});
   continue;
  }
  assert.equal(get("default-head-0").font,"14px");assert.equal(get("default-head-0").weight,"500");assert.equal(get("default-caption").box.y>get("default-footer").box.y,true);
  assert.equal(get("default-cell-0-0").box.width,get("default-head-0").box.width);
  assert.equal(get("narrow-table").box.width>220,true);
  assert.equal(get("default-footer-cell-0").weight,"500");
  assert.equal(get("captions-caption-1").box.y-get("captions-caption-0").box.y,36);
  await page.screenshot({path:path.join(artifacts,`browser-tables-${style}.png`)});
  await page.locator('[data-testid="light-default-row-0"]').hover();await page.waitForTimeout(200);
  const hover=await page.locator('[data-testid="light-default-row-0"]').evaluate(n=>getComputedStyle(n).backgroundColor);
  await page.screenshot({path:path.join(artifacts,`browser-tables-${style}-hover.png`)});
  await page.locator('[data-testid="light-narrow-table"]').evaluate(n=>n.parentElement.scrollLeft=80);
  await page.mouse.move(1000,1050);
  await page.screenshot({path:path.join(artifacts,`browser-tables-${style}-scroll.png`),animations:"disabled"});
  const scrolled=await page.evaluate(()=>[...document.querySelectorAll('[data-testid^="light-narrow-"]')].map(n=>{const b=n.getBoundingClientRect();return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height}}}));
  all.push({style,rows,hover,scrolled});
 }
 assert.deepEqual(errors,[]);await fs.writeFile(capture==="tables"?path.join(root,"../tests/fixtures/tables-browser.json"):path.join(artifacts,`browser-${capture}.json`),JSON.stringify(all,null,2)+"\n");console.log(`Official Table capture: ${capture}`);
}finally{await browser?.close();await server.close()}
