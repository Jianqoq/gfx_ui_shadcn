import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";
const root=import.meta.dirname,repo=path.resolve(root,".."),artifacts=path.join(repo,"artifacts");
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(artifacts,".vite-label-order"),optimizeDeps:{entries:["label-order.html"]},
 server:{port:4229,strictPort:true}});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||
  "C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:480,height:180},deviceScaleFactor:1});
 const errors=[],reports=[];
 const captionClick=async()=>{
  const b=await page.getByTestId("caption").boundingBox();
  await page.mouse.click(b.x+b.width/2,b.y+b.height/2);
 };
 const readFocus=()=>page.evaluate(()=>document.activeElement?.dataset.testid??null);
 const pointerCase=async(phase,seed,press,release="caption")=>{
  await page.getByTestId(seed).click();
  const before=await readFocus();
  assert.equal(before,seed,phase);
  const b=await page.getByTestId(press).boundingBox();
  await page.mouse.move(b.x+b.width/2,b.y+b.height/2);
  await page.mouse.down();
  const pressed=await readFocus();
  if(release==="outside") await page.mouse.move(400,140);
  if(release==="after-tab") await page.keyboard.press("Tab");
  await page.mouse.up();
  return {phase,before,pressed,released:await readFocus()};
 };
 const selectionCase=async(phase,drag,releaseAway=false)=>{
  await page.getByTestId("Second").click();
  const before=await page.evaluate(()=>window.firstLabelClicks);
  const b=await page.getByTestId("caption").boundingBox();
  const y=b.y+b.height/2;
  if(drag) {
   await page.mouse.move(b.x+1,y);
   await page.mouse.down();
   await page.mouse.move(b.x+b.width-1,y,{steps:10});
   if(releaseAway) await page.mouse.move(400,140);
   await page.mouse.up();
  } else {
   await page.mouse.click(b.x+b.width/2,y);
  }
  return page.evaluate(({phase,before})=>({
   phase,selection:getSelection().toString(),clicks:window.firstLabelClicks-before,
   focus:document.activeElement?.dataset.testid??null,
  }),{phase,before});
 };
 page.on("pageerror",error=>errors.push(error.message));
 for(const style of ["nova","vega"]) for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4229/label-order.html?style="+style+"&mode="+mode);
  await page.getByTestId("First").waitFor();await page.evaluate(()=>document.fonts.ready);
  const original=await page.getByTestId("First").elementHandle();
  const pointer_timing=[
   await pointerCase("caption","Second","caption"),
   await pointerCase("already-focused","First","caption"),
   await pointerCase("release-away","Second","caption","outside"),
   await pointerCase("descendant","First","Second"),
  ];
  await page.getByTestId("First").evaluate(node=>{
   window.firstLabelClicks=0;
   node.addEventListener("click",()=>{window.firstLabelClicks++;});
  });
  const selection_activation=[await selectionCase("default-drag",true)];
  const textPolicy=enabled=>page.getByTestId("caption").evaluate((node,active)=>{
   node.style.userSelect=active?"text":"";
  },enabled);
  await textPolicy(true);
  selection_activation.push(await selectionCase("text-drag",true),await selectionCase("text-click",false),
   await selectionCase("text-release-away",true,true));
  await textPolicy(false);
  const phases=[];
  for(const [phase,target] of [["initial","First"],["reordered","Second"],["inserted","Inserted"],
      ["removed","Second"],["restored","First"],["disabled","First"]]) {
   if(phase!=="initial"){
    await page.evaluate(op=>window.updateLabelOrder(op),phase);
    await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
   }
   const actual=await page.getByTestId("label").evaluate(node=>node.control?.dataset.testid??null);
   assert.equal(actual,target,phase+" control");
   assert.equal(await original.evaluate(node=>node===document.querySelector('[data-testid="First"]')),true);
   if(phase==="initial") {
    await page.getByTestId("Second").click();
    assert.equal(await page.getByTestId("Second").evaluate(n=>n===document.activeElement),true);
   } else if(phase==="reordered") {
    await page.getByTestId("First").click();
    await captionClick();
    assert.equal(await page.getByTestId("Second").evaluate(n=>n===document.activeElement),true);
    await page.keyboard.press("Tab");
    assert.equal(await page.getByTestId("First").evaluate(n=>n===document.activeElement),true);
   } else if(phase==="disabled") {
    const disabled=await pointerCase("disabled-caption","Second","caption");
    assert.equal(disabled.released,null);
    pointer_timing.push(disabled);
   }
   const focused=await page.evaluate(()=>document.activeElement?.dataset.testid?[document.activeElement.dataset.testid]:[]);
   phases.push({phase,target:actual,focused});
  }
  pointer_timing.push(await pointerCase("disabled-after-tab","Second","caption","after-tab"));
  await page.mouse.click(400,140);
  await textPolicy(true);
  selection_activation.push(await selectionCase("disabled-text-drag",true));
  await textPolicy(false);
  await page.mouse.click(400,140);
  const report={style,mode,phases,pointer_timing,selection_activation};
  reports.push(report);
  await page.evaluate(()=>Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{}))));
  await page.screenshot({path:path.join(artifacts,`browser-label-order-${style}-${mode}.png`)});
  await fs.writeFile(path.join(artifacts,`browser-label-order-${style}-${mode}.json`),JSON.stringify(report,null,2)+"\n");
  await original.dispose();
 }
 assert.deepEqual(errors,[]);
 const sources=Object.fromEntries(await Promise.all(["upstream/base/label.tsx","upstream/base/button.tsx","reference/label-order.tsx"]
  .map(async file=>[file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
 const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
 await fs.writeFile(path.join(repo,"tests/fixtures/label-order-browser.json"),
  JSON.stringify({commit,browser:browser.version(),sources,reports},null,2)+"\n");
 console.log("24 association states, 24 pointer focus sequences, and 20 selection sequences captured from Chromium.");
} finally {await browser?.close();await server.close();}
