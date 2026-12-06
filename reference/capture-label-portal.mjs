import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root=import.meta.dirname, repo=path.resolve(root,".."), artifacts=path.join(repo,"artifacts");
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(artifacts,".vite-label-portal"),optimizeDeps:{entries:["label-portal.html"]},
 server:{port:4367,strictPort:true}});
const expected=[
 ["implicit","Local","Local"],["direct","Local","Remote"],["explicit","Remote","Remote"],
 ["hidden",null,"Remote"],["detached",null,null],["returned","Remote","Remote"],
 ["disabled","Remote",null],["generic",null,null],["implicit_again","Local","Local"]
];
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||
    "C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:480,height:180},deviceScaleFactor:1});
 const errors=[], reports=[];
 page.on("pageerror",error=>errors.push(error.message));
 for(const style of ["nova","vega"]) for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4367/label-portal.html?style="+style+"&mode="+mode);
  await page.getByTestId("Remote").waitFor(); await page.evaluate(()=>document.fonts.ready);
  const phases=[];
  for(const [phase,target,activated] of expected) {
   await page.evaluate(next=>window.setLabelPortalPhase(next),phase);
   await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
   const targets=await page.getByTestId("label").evaluate(label=>{
    const control=label.control;
    return control&&control.getClientRects().length?[control.dataset.testid]:[];
   });
   const click=page.getByTestId(phase==="direct"?"Remote":"caption");
   const box=await click.boundingBox(); assert.ok(box,phase+" click bounds");
   await page.mouse.click(box.x+box.width/2,box.y+box.height/2);
   const clicks=await page.evaluate(()=>(window.labelPortalClicks??=[]).splice(0));
   assert.deepEqual(targets,target?[target]:[],phase+" visible relationship");
   assert.deepEqual(clicks,activated?[activated]:[],phase+" pointer activation");
   phases.push({phase,targets,activated:clicks});
   if(phase==="explicit") await page.screenshot({path:path.join(artifacts,"browser-label-portal-"+style+"-"+mode+".png")});
  }
  reports.push({style,mode,phases});
 }
 assert.deepEqual(errors,[]);
 const files=["upstream/base/label.tsx","upstream/base/button.tsx","reference/label-portal.tsx"];
 const sources=Object.fromEntries(await Promise.all(files.map(async file=>
  [file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
 const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
 await fs.writeFile(path.join(repo,"tests/fixtures/label-portal-browser.json"),
   JSON.stringify({commit,browser:browser.version(),sources,reports},null,2)+"\n");
 console.log("36 official Portal label relationships and pointer activations verified.");
} finally {await browser?.close();await server.close();}
