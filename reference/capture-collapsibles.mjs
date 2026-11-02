import assert from "node:assert/strict";import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,out=path.join(root,"../artifacts"),server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
async function metrics(page){return page.evaluate(()=>[...document.querySelectorAll("[data-testid]")].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},expanded:n.getAttribute("aria-expanded"),disabled:n.getAttribute("aria-disabled"),controls:n.getAttribute("aria-controls"),tabIndex:n.tabIndex,hidden:n.getAttribute("hidden"),display:s.display,contentVisibility:s.contentVisibility,outline:s.outline,hiddenAncestor:n.parentElement.closest("[hidden]")!==null,padding:s.paddingTop,border:s.borderBottomWidth}}));}
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:920,height:900},deviceScaleFactor:1}),errors=[],scenes=[];page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"]) {
  await page.goto(`http://127.0.0.1:4185/?scene=collapsibles&style=${style}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
  await page.waitForFunction(()=>document.querySelector('[data-testid="light-retained"]').dataset.mounts==="1"&&document.querySelector('[data-testid="light-found"]').dataset.mounts==="1");
  const rows=await metrics(page);scenes.push({style,rows});await page.screenshot({path:path.join(out,`browser-collapsible-${style}.png`)});
  const trigger=id=>page.locator(`[data-testid="light-${id}-trigger"]`),panel=id=>page.locator(`[data-testid="light-${id}-panel"]`),count=id=>page.locator(`[data-testid="light-${id}-counter"]`);
  assert.equal(await panel("default").count(),0);assert.equal(await page.locator('[data-testid="light-default"]').getAttribute("data-mounts"),"0");
  await trigger("default").click();assert.equal(await trigger("default").getAttribute("aria-expanded"),"true");await page.locator('[data-testid="light-default-increment"]').click();assert.equal(await count("default").textContent(),"1");
  await trigger("default").click();await page.waitForFunction(()=>!document.querySelector('[data-testid="light-default-panel"]'));
  await trigger("default").click();assert.equal(await count("default").textContent(),"0");
  await trigger("retained").click();await page.locator('[data-testid="light-retained-increment"]').click();await trigger("retained").click();await trigger("retained").click();assert.equal(await count("retained").textContent(),"1");
  assert.equal(await panel("found").getAttribute("hidden"),"until-found");await page.locator('[data-testid="light-found-find"]').click();await page.waitForFunction(()=>document.querySelector('[data-testid="light-found-trigger"]').getAttribute("aria-expanded")==="true");
  assert.equal(await trigger("disabled").getAttribute("aria-disabled"),"true");assert.equal(await trigger("disabled").getAttribute("disabled"),null);assert.equal(await trigger("disabled").getAttribute("tabindex"),"0");
  const disabled=await trigger("disabled").boundingBox();await page.mouse.click(disabled.x+disabled.width/2,disabled.y+disabled.height/2);assert.equal(await trigger("disabled").getAttribute("aria-expanded"),"false");
  await trigger("disabled").focus();await page.keyboard.press("Enter");await page.keyboard.press("Space");assert.equal(await trigger("disabled").getAttribute("aria-expanded"),"false");
  await trigger("override").click();assert.equal(await trigger("override").getAttribute("aria-expanded"),"true");
  await trigger("controlled").click();assert.equal(await trigger("controlled").getAttribute("aria-expanded"),"false");await trigger("veto").click();assert.equal(await trigger("veto").getAttribute("aria-expanded"),"false");
  await trigger("default").focus();await page.keyboard.press("Enter");await page.waitForFunction(()=>!document.querySelector('[data-testid="light-default-panel"]'));await page.keyboard.down("Space");assert.equal(await trigger("default").getAttribute("aria-expanded"),"false");await page.keyboard.up("Space");assert.equal(await trigger("default").getAttribute("aria-expanded"),"true");
  const events=await page.evaluate(()=>window.collapsibleEvents);assert(events.some(e=>e.id==="light-found"&&e.reason==="none"));assert(events.some(e=>e.id==="light-controlled"&&e.open&&e.reason==="trigger-press"));
  await fs.writeFile(path.join(out,`browser-collapsible-events-${style}.json`),JSON.stringify(events,null,2)+"\n");
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(out,"browser-collapsible.json"),JSON.stringify(scenes,null,2)+"\n");console.log("Official Collapsible: default unmount/reset, keep-mounted state, until-found reveal, disabled focus, explicit override, controlled/canceled proposals and Enter/Space passed");
}finally{await browser?.close();await server.close()}
