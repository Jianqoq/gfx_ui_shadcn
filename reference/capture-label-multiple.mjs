import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";
const root=import.meta.dirname,repo=path.resolve(root,".."),artifacts=path.join(repo,"artifacts");
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(artifacts,".vite-label-multiple"),optimizeDeps:{entries:["label-multiple.html"]},
 server:{port:4230,strictPort:true}});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||
  "C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:480,height:220},deviceScaleFactor:1});
 const errors=[],reports=[];
 page.on("pageerror",error=>errors.push(error.message));
 for(const style of ["nova","vega"]) for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4230/label-multiple.html?style="+style+"&mode="+mode);
  await page.getByTestId("input").waitFor();await page.evaluate(()=>document.fonts.ready);
  const original=await page.getByTestId("input").elementHandle();
  const phases=[];
  for(const phase of ["initial","first_click","typed","second_click","tab"]) {
   if(phase==="first_click") await page.getByTestId("first").click();
   else if(phase==="typed") await page.keyboard.type("Alice");
   else if(phase==="second_click") {
    await page.getByTestId("other").click();
    await page.getByTestId("second").click();
   } else if(phase==="tab") await page.keyboard.press("Tab");
   const state=await page.evaluate(()=>{
    const input=document.querySelector('[data-testid="input"]');
    return {labels:Array.from(input.labels,label=>label.dataset.testid),
     label_names:Array.from(input.labels,label=>label.textContent),
     focused:document.activeElement?.dataset.testid??null,value:input.value,
     font_size:parseFloat(getComputedStyle(input).fontSize)};
   });
   assert.deepEqual(state.labels,["first","second"]);
   assert.equal(state.focused,phase==="initial"?null:phase==="tab"?"other":"input");
   assert.equal(state.value,["initial","first_click"].includes(phase)?"":"Alice");
   assert.equal(await original.evaluate(node=>node===document.querySelector('[data-testid="input"]')),true);
   phases.push({phase,...state});
   if(phase==="initial"||phase==="typed") {
    await page.evaluate(()=>Promise.all(document.getAnimations()
     .filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{}))));
    await page.screenshot({path:path.join(artifacts,`browser-label-multiple-${style}-${mode}-${phase}.png`)});
   }
  }
  const cdp=await page.context().newCDPSession(page);
  const {root:dom}=await cdp.send("DOM.getDocument");
  async function platformName(id) {
   const {nodeId}=await cdp.send("DOM.querySelector",{nodeId:dom.nodeId,selector:`[data-testid="${id}"]`});
   const {nodes}=await cdp.send("Accessibility.getPartialAXTree",{nodeId,fetchRelatives:false});
   return nodes.find(node=>node.role?.value==="textbox")?.name?.value??null;
  }
  const computed_name=await platformName("input");
  const fragment_name=await platformName("other");
  assert.equal(computed_name,"Account name Legal name");
  assert.equal(fragment_name,"Billing name");
  const wrapped=page.getByTestId("other");
  const fragment_value=await wrapped.inputValue();
  assert.equal(fragment_value,"Member");
  const box=await wrapped.boundingBox();assert.ok(box);
  const report={style,mode,phases,browser_computed_name:computed_name,
   browser_fragment_name:fragment_name,browser_fragment_value:fragment_value,
   wrapped_input_box:[box.x,box.y,box.width,box.height]};
  reports.push(report);await cdp.detach();await original.dispose();
  await fs.writeFile(path.join(artifacts,`browser-label-multiple-${style}-${mode}.json`),JSON.stringify(report,null,2)+"\n");
 }
 assert.deepEqual(errors,[]);
 const sources=Object.fromEntries(await Promise.all(["upstream/base/label.tsx","upstream/base/input.tsx","reference/label-multiple.tsx"]
  .map(async file=>[file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
 const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
 await fs.writeFile(path.join(repo,"tests/fixtures/label-multiple-browser.json"),
  JSON.stringify({commit,browser:browser.version(),sources,reports},null,2)+"\n");
 console.log("20 actual source multiple-label association, pointer, typing and Tab states verified.");
} finally {await browser?.close();await server.close();}
