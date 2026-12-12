import assert from "node:assert/strict";
import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname;const artifacts=path.join(root,"../artifacts");
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:920,height:640},deviceScaleFactor:1});
 const errors=[];page.on("pageerror",error=>errors.push(error.message));const all=[];
 const metrics=()=>page.evaluate(()=>[...document.querySelectorAll("a[data-testid],output[data-testid],button[data-testid]")].map(n=>{
  const b=n.getBoundingClientRect(),s=getComputedStyle(n);return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},href:n.getAttribute("href"),color:s.color,decoration:s.textDecorationLine,offset:s.textUnderlineOffset,font:s.fontSize,line:s.lineHeight,cursor:s.cursor};
 }));
 for(const style of ["nova","vega"]) {
  await page.goto(`http://127.0.0.1:4185/?scene=prose-links&style=${style}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);await page.mouse.move(910,630);
  const idle=await metrics();await page.screenshot({path:path.join(artifacts,`browser-prose-links-${style}.png`)});
  const doc=page.getByTestId("light-doc"),status=page.getByTestId("light-status"),next=page.getByTestId("light-next");
  await doc.hover();const hover=await metrics();await page.screenshot({path:path.join(artifacts,`browser-prose-links-${style}-hover.png`)});
  await page.getByTestId("light-placeholder").hover();await page.screenshot({path:path.join(artifacts,`browser-prose-links-${style}-placeholder-hover.png`)});
  await page.mouse.move(910,630);await doc.focus();const focused=await doc.evaluate(n=>n.matches(":focus-visible"));assert.equal(focused,true);
  await page.screenshot({path:path.join(artifacts,`browser-prose-links-${style}-focus.png`)});
  await page.keyboard.press("Space");assert.equal(await status.textContent(),"Ready");
  await page.keyboard.press("Enter");assert.equal(await status.textContent(),"#docs · 1");
  await page.keyboard.press("Tab");assert.equal(await next.evaluate(n=>n===document.activeElement),true);
  await page.keyboard.press("Enter");assert.equal(await status.textContent(),"../next · 2");
  const original=await doc.elementHandle();
  await original.evaluate(node=>node.addEventListener("click", event=>event.preventDefault(), {once:true}));
  await page.getByTestId("light-toggle").click();assert.equal(await doc.getAttribute("href"),null);
  assert.equal(await original.evaluate(n=>n.isConnected),true);
  await page.getByTestId("light-trigger").focus();await page.keyboard.press("Tab");assert.equal(await next.evaluate(n=>n===document.activeElement),true);
  await page.getByTestId("light-toggle").click();assert.equal(await doc.getAttribute("href"),"#docs");
  await doc.focus();
  await page.keyboard.press("Enter");assert.equal(await status.textContent(),"../next · 2");
  await page.keyboard.press("Enter");assert.equal(await status.textContent(),"#docs · 3");
  await page.getByTestId("light-trigger").click();await page.waitForTimeout(260);assert.equal(await doc.count(),0);
  await page.getByTestId("light-trigger").click();await page.waitForTimeout(260);assert.equal(await status.textContent(),"Ready");
  assert.equal(await original.evaluate(n=>n.isConnected),false);
  for(const row of idle.filter(n=>n.id.endsWith("doc")||n.id.endsWith("placeholder")||n.id.endsWith("next")||n.id.endsWith("glyphs"))) {assert.equal(row.decoration,"underline");assert.equal(row.offset,"3px");assert.equal(row.font,"14px");assert.equal(row.line,"20px");}
  assert.notEqual(idle.find(n=>n.id==="light-doc").color,hover.find(n=>n.id==="light-doc").color);
  all.push({style,idle,hover});
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(artifacts,"browser-prose-links.json"),JSON.stringify(all,null,2)+"\n");
 console.log("Official prose links: styles, Enter/Space, placeholder Tab skipping, stable reconfiguration and fresh remount passed");
}finally{await browser?.close();await server.close()}
