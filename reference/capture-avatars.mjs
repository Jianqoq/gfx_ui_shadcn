import assert from "node:assert/strict";
import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,artifacts=path.join(root,"../artifacts");
const server=await createServer({
  root,
  configFile:path.join(root,"vite.config.mjs"),
  cacheDir:path.join(artifacts,".vite-avatars"),
});let browser;
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:1040,height:1080},deviceScaleFactor:1});const errors=[];page.on("pageerror",e=>errors.push(e.message));const all=[];
 for(const style of ["nova","vega"]) {
  await page.goto(`http://127.0.0.1:4185/?scene=avatars&style=${style}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
  const rows=await page.evaluate(()=>[...document.querySelectorAll("[data-testid]")].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n),after=getComputedStyle(n,"::after");return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},display:s.display,font:s.fontSize,line:s.lineHeight,color:s.color,background:s.backgroundColor,radius:s.borderRadius,margin:[s.marginLeft,s.marginRight],status:n.getAttribute('data-image-loading-status'),after:{blend:after.mixBlendMode,border:after.borderWidth,color:after.borderColor}}}));
  const get=id=>rows.find(r=>r.id===`light-${id}`);
  assert.equal(get("default").box.width,32);assert.equal(get("small").box.width,24);assert.equal(get("large").box.width,40);
  assert.equal(get("small-fallback").font,"12px");assert.equal(get("large-fallback").font,"14px");
  assert.equal(get("portrait-fallback"),undefined);assert.notEqual(get("portrait-image"),undefined);assert.notEqual(get("missing-fallback"),undefined);
  assert.equal(get("badge-small-badge-icon").display,"none");assert.equal(get("group-mixed-count").box.width,24);assert.equal(get("group-hidden-count").box.width,24);
  assert.equal(get("default").after.blend,"darken");assert.equal(rows.find(r=>r.id==='dark-default').after.blend,"lighten");
  for (const mode of ["light", "dark"]) {
    for (const [direction, offsets, countWidth] of [["ltr", [0,24,48], 40], ["rtl", [108,84,68], 24]]) {
      const box = part => rows.find(row => row.id === `${mode}-${direction}-wrapped-${part}`).box;
      const origin = box("group").x;
      assert.deepEqual(["first", "wrapper", "count"].map(part => box(part).x - origin), offsets);
      assert.equal(box("count").width, countWidth);
    }
    const promoted = ["group-default", "standalone-overlap", "cross-group-overlap", "clipped-overlap", "opaque-overlap"];
    const isolated = ["identity-transform-overlap", "translated-overlap", "identity-blur-overlap", "nested-filter-overlap"];
    for (const group of [...promoted, ...isolated]) {
      const id = `${mode}-${group}-a-badge`;
      const box = rows.find(row => row.id === id).box;
      const top = await page.evaluate(({x, y, width}) =>
        document.elementFromPoint(x + width - 2, y + 3)?.closest("[data-testid]")?.dataset.testid,
        box);
      assert.equal(top, isolated.includes(group) ? `${mode}-${group}-b` : id);
    }
  }
  await page.screenshot({path:path.join(artifacts,`browser-avatars-${style}.png`)});all.push({style,rows});
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(root,"../tests/fixtures/avatars-browser.json"),JSON.stringify(all,null,2)+"\n");console.log("Official Avatar: all six parts, three sizes, cover images, fallback, badge icons, group rings and hidden/mixed size selectors captured");
}finally{await browser?.close();await server.close()}
