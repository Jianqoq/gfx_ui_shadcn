import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root=import.meta.dirname;
const artifacts=path.resolve(root,"../artifacts");
const server=await createServer({
  root,configFile:path.join(root,"vite.config.mjs"),
  cacheDir:path.join(artifacts,".vite-badge-selection"),
  optimizeDeps:{entries:["badges.html"]},server:{port:4224,strictPort:true},
});
let browser;
try {
  await server.listen();
  browser=await chromium.launch({
    executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless:true,
  });
  const page=await browser.newPage({viewport:{width:860,height:600},deviceScaleFactor:1});
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  const reports=[];
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    await page.goto(`http://127.0.0.1:4224/badges.html?style=${style}&mode=${mode}`);
    await page.getByTestId("decoration-direct").waitFor();
    await page.evaluate(()=>document.fonts.ready);
    const selection=await page.evaluate(()=>{
      const ids=["decoration-direct","decoration-nested","decoration-blockified","decoration-atomic","decoration-absolute"];
      const text=id=>document.querySelector(`[data-testid="${id}"]`).firstChild;
      const selection=getSelection();
      const members=ids.map((id,index)=>{
        let separatorBefore="";
        let separatorAfterText=false;
        if(index) {
          const previous=text(ids[index-1]),current=text(id);
          const left=Array.from(previous.data).at(-1) ?? "";
          const right=Array.from(current.data)[0] ?? "";
          selection.setBaseAndExtent(previous,previous.length-left.length,current,right.length);
          const between=selection.toString();
          separatorBefore=between.slice(left.length,between.length-right.length);
          selection.setBaseAndExtent(previous,previous.length,current,0);
          const empty=selection.toString();
          selection.setBaseAndExtent(previous,previous.length-left.length,current,0);
          const leftOnly=selection.toString().slice(left.length);
          selection.setBaseAndExtent(previous,previous.length,current,right.length);
          const rightOnly=selection.toString().slice(0,-right.length);
          if(empty===separatorBefore && leftOnly===separatorBefore && rightOnly===separatorBefore) {
            separatorAfterText=false;
          } else if(empty==="" && leftOnly===separatorBefore && rightOnly==="") {
            separatorAfterText=true;
          } else {throw new Error("Unmodeled rendered-text boundary");}
        }
        return {id,text:text(id).data,separatorBefore,separatorAfterText};
      });
      const specs=[
        ["forward",0,1,1,3],["backward",1,3,0,1],["three",0,1,2,4],
        ["single",1,1,1,4],["empty",0,1,0,1],["all-text",0,0,4,8],
        ["atomic-empty",3,6,4,0],["atomic-right",3,6,4,2],
        ["atomic-left",3,5,4,0],["atomic-both",3,5,4,2],
        ["block-empty",2,10,3,0],["block-left",2,8,3,0],
      ];
      const cases=specs.map(([id,a,ai,b,bi])=>{
        selection.setBaseAndExtent(text(ids[a]),ai,text(ids[b]),bi);
        const bytes=(node,index)=>new TextEncoder().encode(node.data.slice(0,index)).length;
        return {id,anchor:{member:ids[a],byte:bytes(text(ids[a]),ai)},
          active:{member:ids[b],byte:bytes(text(ids[b]),bi)},selected:selection.toString()};
      });
      selection.removeAllRanges();
      return {members,cases};
    });
    assert.equal(selection.cases[0].selected,"irect\nNes");
    assert.equal(selection.cases[1].selected,"irect\nNes");
    const drags=[];
    for(const id of ["plain-label","placeholder-label","link-default-label","custom-label"]) {
      await page.evaluate(()=>getSelection().removeAllRanges());
      const b=await page.getByTestId(id).boundingBox();
      await page.mouse.move(b.x+.1,b.y+b.height/2);
      await page.mouse.down();
      await page.mouse.move(b.x+b.width-.1,b.y+b.height/2,{steps:16});
      await page.mouse.up();
      const result=await page.evaluate(id=>{
        const s=getSelection();
        const label=document.querySelector(`[data-testid="${id}"]`);
        const host=label.closest('[data-slot="badge"]');
        return {id,tag:host.tagName,href:host.getAttribute("href"),
          text:label.textContent,selected:s.toString(),userSelect:getComputedStyle(host).userSelect};
      },id);
      drags.push(result);
      if(id==="plain-label") {
        await page.screenshot({path:path.join(artifacts,`browser-badge-selection-${style}-${mode}.png`)});
      }
    }
    assert.equal(drags[0].selected,"Verified");
    assert.equal(drags[1].selected,"Placeholder");
    assert.equal(drags[2].selected,"");
    assert.equal(drags[3].selected,"");
    reports.push({style,mode,...selection,drags});
  }
  assert.deepEqual(errors,[]);
  for(const report of reports) {
    assert.deepEqual(report.members,reports[0].members);
    assert.deepEqual(report.cases,reports[0].cases);
    assert.deepEqual(report.drags,reports[0].drags);
  }
  const commit=JSON.parse(await fs.readFile(path.resolve(root,"../upstream/manifest.json"),"utf8")).commit;
  await fs.writeFile(path.resolve(root,"../tests/fixtures/badge-selection-browser.json"),
    JSON.stringify({commit,browser:browser.version(),reports},null,2)+"\n");
  console.log("Four pinned Badge selection oracles passed text ranges and ordinary pointer drags");
} finally {
  await browser?.close();
  await server.close();
}
