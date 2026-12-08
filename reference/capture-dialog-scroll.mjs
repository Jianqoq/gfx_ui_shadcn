// Reference evidence for the pinned native Dialog scroll/lifetime acceptance scenes.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { createServer } from "vite";
import { chromium } from "playwright-core";
const root=import.meta.dirname, evidence=[];
const artifacts=path.join(root,"../artifacts");
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),configLoader:"native",
  cacheDir:path.join(artifacts,"dialog-scroll-vite-cache"),optimizeDeps:{entries:["dialogs.tsx"]}});
let browser;
const settle=page=>page.evaluate(async()=>{await document.fonts.ready;
    await Promise.all(document.getAnimations().map(a=>a.finished.catch(()=>{})));});
const doc=page=>page.evaluate(()=>window.scrollY);
const wheel=async(page,where)=>{await page.mouse.move(...where);await page.mouse.wheel(0,80);
    await page.waitForTimeout(120);};
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
  for(const kind of ["modal","nonmodal","trap","held","force-open"]) {
    const page=await browser.newPage({viewport:{width:960,height:720},deviceScaleFactor:1});
    const errors=[];page.on("pageerror",e=>errors.push(e.message));
    await page.goto(`http://127.0.0.1:4185/?scene=dialogs&style=nova&kind=${kind}&scroll=1`,{waitUntil:"networkidle"});
    await page.evaluate(()=>{window.scrollTo(0,50);});
    await page.getByTestId("trigger").focus();await page.keyboard.press("Enter");await settle(page);
    assert.equal(await doc(page),50);
    const locked=!["nonmodal","trap"].includes(kind), points=[];
    const read=async(label)=>{const p={label,document:await doc(page),inner:await page.getByTestId("scroll-viewport").evaluate(n=>n.scrollTop),popup:await page.getByTestId("content").boundingBox()};points.push(p);return p;};
    await wheel(page,[10,650]);let expected=locked?50:130;
    assert.equal(await doc(page),expected);await read("outside");
    const pane=page.getByTestId("scroll-viewport"), b=await pane.boundingBox();
    await wheel(page,[b.x+20,b.y+20]);
    assert.equal(await pane.evaluate(n=>n.scrollTop),80);assert.equal(await doc(page),expected);await read("inside");
    // Set up an exact edge, then send real input. Browser wheel chaining occurs when the gesture
    // starts at the boundary, not by pretending the complete overshoot has already scrolled.
    await pane.evaluate(n=>{n.scrollTop=260;});await wheel(page,[b.x+20,b.y+20]);
    if(!locked)expected+=80;
    assert.equal(await doc(page),expected);await read("edge");
    await page.getByTestId("nested-trigger").focus();await page.keyboard.press("Enter");await settle(page);
    await wheel(page,[10,650]);assert.equal(await doc(page),expected);
    await page.keyboard.press("Escape");await page.getByTestId("nested-content").waitFor({state:"hidden"});
    await wheel(page,[10,650]);if(!locked)expected+=80;
    assert.equal(await doc(page),expected);await read("nested-lock-retired");
    if(kind==="modal") {
      for(const [id,label,unlocked] of [["mode-nonmodal","live-nonmodal",true],
          ["mode-trap","live-trap",true],["mode-modal","live-modal",false]]) {
        await page.getByTestId(id).evaluate(n=>n.click());await settle(page);
        await wheel(page,[10,650]);if(unlocked)expected+=80;
        assert.equal(await doc(page),expected);await read(label);
      }
    }
    if(kind==="force-open") {
      await page.getByTestId("imperative-close").evaluate(n=>n.click());await settle(page);
      assert.equal(await pane.evaluate(n=>n.scrollTop),0);
      await wheel(page,[10,650]);assert.equal(await doc(page),expected);await read("force-open-remount");
    }
    await page.keyboard.press("Escape");await settle(page);
    if(kind==="held") {
      await wheel(page,[10,650]);expected+=80;assert.equal(await doc(page),expected);await read("held-unlocked");
      await page.getByTestId("imperative-close").evaluate(n=>n.click());await settle(page);
    }
    await page.getByTestId("content").waitFor({state:"hidden"});
    await wheel(page,[10,650]);expected+=80;assert.equal(await doc(page),expected);
    assert.deepEqual(errors,[]);
    evidence.push({kind,points,closedDocument:expected,state:JSON.parse(await page.getByTestId("state").textContent())});
    await page.close();
  }
  await fs.mkdir(artifacts,{recursive:true});
  await fs.writeFile(path.join(artifacts,"browser-dialog-scroll.json"),JSON.stringify(evidence,null,2)+"\n");
  console.log(`Dialog scroll reference: ${evidence.length} actual browser cases passed`);
} finally { await browser?.close();await server.close(); }
