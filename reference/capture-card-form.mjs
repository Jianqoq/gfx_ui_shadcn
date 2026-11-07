import {createServer} from "vite";
import {chromium} from "playwright-core";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import assert from "node:assert/strict";
import "./generate.mjs";
const repo=path.resolve(import.meta.dirname,".."),artifacts=path.join(repo,"artifacts");
await fs.mkdir(artifacts,{recursive:true});
const server=await createServer({root:import.meta.dirname,configFile:path.join(import.meta.dirname,"vite.config.mjs"),
 cacheDir:path.join(artifacts,".vite-card-form"),optimizeDeps:{entries:["card-form.html"]},server:{port:4232,strictPort:true}});
await server.listen();let browser;
try {
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:560,height:520},deviceScaleFactor:1}),reports=[],errors=[];
 page.on("pageerror",error=>errors.push(error.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto(`http://127.0.0.1:4232/card-form.html?style=${style}&mode=${mode}`);
  await page.getByTestId("card").waitFor();await page.evaluate(()=>document.fonts.ready);
  await page.evaluate(()=>{window.cardOwners=new Map(["card","name","private","notifications","save"].map(id=>[id,document.querySelector(`[data-testid="${id}"]`)]));});
  const phases=[];
  for(const phase of ["initial","typed","check_label","check_space","check_again","switch_label","switch_enter","switch_again","save","small","theme","default","reset"]) {
   if(phase==="typed") {
    await page.getByTestId("name-label").click();await page.keyboard.type("Atlas");await page.keyboard.press("Tab");
   }else if(["check_label","check_again"].includes(phase))await page.getByTestId("private-label").click();
   else if(phase==="check_space")await page.keyboard.press("Space");
   else if(["switch_label","switch_again"].includes(phase))await page.getByTestId("notifications-label").click();
   else if(phase==="switch_enter")await page.keyboard.press("Enter");
   else if(["small","default"].includes(phase))await page.getByTestId("size").click();
   else if(phase==="theme")await page.getByTestId("mode").click();
   else if(["save","reset"].includes(phase))await page.getByTestId(phase).click();
   await page.mouse.move(540,500);
   await page.evaluate(()=>Promise.all(document.getAnimations().filter(animation=>
    animation.effect?.getComputedTiming().iterations!==Infinity).map(animation=>animation.finished.catch(()=>{}))));
   const state=await page.evaluate(()=>{
    const find=id=>document.querySelector(`[data-testid="${id}"]`);
    const data=JSON.parse(find("data").textContent),box=node=>{const b=node.getBoundingClientRect();return{x:b.x,y:b.y,width:b.width,height:b.height};};
    for(const[id,node]of window.cardOwners)if(node!==find(id))throw Error("Card remounted "+id);
    if(find("name").value!==data.name)throw Error("Input state and value diverged");
    for(const id of ["private","notifications"])if(find(id).getAttribute("aria-checked")!==String(data[id]))throw Error("Checked state diverged "+id);
    return {data,save_disabled:find("save").disabled,focused:document.activeElement?.dataset.testid??null,
     controls:[["name","name-label"],["private","private-label"],["notifications","notifications-label"]].map(([id,label])=>({
      id,label,declared_name:find(id).getAttribute("aria-label"),disabled:find(id).matches(":disabled")||find(id).getAttribute("aria-disabled")==="true"})),
     boxes:["card","header","title","description","action","content","footer","name","private","notifications","save"].map(id=>({id,box:box(find(id))}))};
   });
   assert.equal(state.data.name,["initial","reset"].includes(phase)?"":"Atlas");
   if(["small","theme","default"].includes(phase))assert.deepEqual(
    [state.data.private,state.data.notifications,state.data.saves],[true,true,1]);
   if(["initial","small","theme"].includes(phase))await page.screenshot({path:path.join(artifacts,`browser-card-form-${style}-${mode}-${phase}.png`)});
   phases.push({phase,...state});
  }
  reports.push({style,mode,phases});
 }
 assert.deepEqual(errors,[]);
 const sources=Object.fromEntries(await Promise.all(["card","checkbox","switch","input","label","button"].map(async name=>{
  const file=`upstream/base/${name}.tsx`;return[file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")];
 })));
 const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
 await fs.writeFile(path.join(repo,"tests/fixtures/card-form-browser.json"),JSON.stringify({commit,browser:browser.version(),sources,reports},null,2)+"\n");
 console.log("52 retained source Card form states verified in Chromium.");
}finally{await browser?.close();await server.close();}
