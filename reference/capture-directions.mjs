import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
await import("./generate.mjs");
const fragment=process.argv.includes("--fragment");
const fixture=fragment?"directions-fragment":"directions";
const root=import.meta.dirname, artifacts=path.resolve(root,"../artifacts");
await fs.mkdir(artifacts,{recursive:true});
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:640,height:620},deviceScaleFactor:1});
 const errors=[];page.on("pageerror",e=>errors.push(e.message));
 const focused=async id=>assert.equal(await page.getByTestId(id).evaluate(n=>n===document.activeElement),true,id);
 const values=async expected=>{for(const [id,value] of Object.entries(expected)) assert.equal(await page.getByTestId(id).locator("span").last().textContent(),value,id);};
 const metrics=async()=>page.locator("[data-testid]").evaluateAll(nodes=>nodes.map(n=>{const b=n.getBoundingClientRect();return{id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height}}}));
 for(const style of ["nova","vega"]) for(const mode of ["light","dark"]) {
  await page.goto(`http://127.0.0.1:4185/?scene=directions&style=${style}&mode=${mode}&fragment=${fragment?1:0}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
  await values({outside:"ltr",inherited:"rtl",nested:"ltr",portal:"rtl",sibling:"rtl"});
  assert.equal(await page.locator("main").evaluate(n=>n.children.length),6,"providers add no DOM wrapper");
  assert.equal(await page.locator("main").getAttribute("dir"),null);
  const a=await page.getByTestId("toggle-a").boundingBox(),b=await page.getByTestId("toggle-b").boundingBox();assert(a.x<b.x,"context alone does not mirror CSS layout");
  await page.mouse.move(630,610);const initial=await metrics();
  await page.screenshot({path:path.join(artifacts,`browser-${fixture}-${style}-${mode}-rtl.png`),animations:"disabled"});
  await page.getByTestId("toggle-b").focus();await page.keyboard.press("ArrowRight");await focused("toggle-a");
  await page.getByTestId("radio-b").focus();await page.keyboard.press("ArrowRight");await focused("radio-a");assert.equal(await page.getByTestId("radio-a").getAttribute("aria-checked"),"true");
  await page.getByTestId("toggle").click();await values({outside:"ltr",inherited:"ltr",nested:"ltr",portal:"ltr",sibling:"rtl"});
  await page.getByTestId("toggle-b").focus();await page.keyboard.press("ArrowRight");await focused("toggle-c");
  await page.getByTestId("radio-b").focus();await page.keyboard.press("ArrowRight");await focused("radio-c");assert.equal(await page.getByTestId("radio-c").getAttribute("aria-checked"),"true");
  await page.getByTestId("toggle").click();await page.getByTestId("toggle").click();await page.mouse.move(630,610);
  await page.screenshot({path:path.join(artifacts,`browser-${fixture}-${style}-${mode}-ltr.png`),animations:"disabled"});
  await fs.writeFile(path.join(artifacts,`browser-${fixture}-${style}-${mode}.json`),JSON.stringify({initial,final:await metrics(),steps:["rtl:toggle-b->toggle-a","rtl:radio-b->radio-a","ltr:toggle-b->toggle-c","ltr:radio-b->radio-c"]},null,2)+"\n");
 }
 assert.deepEqual(errors,[]);console.log("Pinned DirectionProvider: 4 windows, no DOM/CSS direction mutation, nested defaults, sibling/portal contexts, 16 keyboard transitions verified");
} finally {await browser?.close();await server.close();}
