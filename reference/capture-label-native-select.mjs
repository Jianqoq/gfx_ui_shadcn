import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root=import.meta.dirname, repo=path.resolve(root,".."), artifacts=path.join(repo,"artifacts");
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),
  cacheDir:path.join(artifacts,".vite-label-native-select"),
  optimizeDeps:{entries:["label-native-select.html"]},server:{port:4368,strictPort:true}});
const cases=[
  ["implicit",true,true,1,"Choose fruit"],
  ["explicit",true,true,1,"Choose fruit"],
  ["hidden",false,false,1,null],
  ["disabled",false,false,0,"Choose fruit"],
  ["multiple",true,false,1,"Choose fruit"],
  ["authored_name",true,true,1,"Favorite fruit"],
  ["restored_name",true,true,1,"Choose fruit"]
];
let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||
    "C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
  const page=await browser.newPage({viewport:{width:480,height:240},deviceScaleFactor:1});
  const session=await page.context().newCDPSession(page);
  const errors=[], reports=[];
  page.on("pageerror",error=>errors.push(error.message));
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    await page.goto("http://127.0.0.1:4368/label-native-select.html?style="+style+"&mode="+mode);
    await page.locator("select").waitFor();
    await page.evaluate(()=>document.fonts.ready);
    const phases=[];
    for (const [phase,focused,open,clicks,name] of cases) {
      await page.evaluate(phase=>window.setSelectLabelPhase(phase),phase);
      await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
      const previous=await page.evaluate(()=>window.selectLabelClicks);
      const {root:document}=await session.send("DOM.getDocument");
      const {nodeId}=await session.send("DOM.querySelector",{nodeId:document.nodeId,selector:"#fruit"});
      const association=await page.getByTestId("label").evaluate(label=>label.control?.id);
      assert.equal(association,"fruit",phase+" DOM control");
      const caption=await page.getByTestId("caption").boundingBox();
      assert.ok(caption,phase+" caption");
      await page.mouse.click(caption.x+caption.width/2,caption.y+caption.height/2);
      const state=await page.locator("select").evaluate(el=>({
        focused:el===document.activeElement,open:el.matches(":open"),
        clicks:window.selectLabelClicks,value:el.value
      }));
      const {nodes}=await session.send("Accessibility.getPartialAXTree",{nodeId,fetchRelatives:false});
      const owner=nodes.find(node=>!node.ignored&&["combobox","listbox"].includes(node.role?.value));
      const result={phase,...state,clicks:state.clicks-previous,name:owner?.name?.value??null};
      assert.deepEqual(result,{phase,focused,open,clicks,value:"apple",name},phase);
      phases.push(result);
      await page.keyboard.press("Escape");
      await page.getByTestId("blank").click();
      if (phase==="explicit") {
        await page.locator("select").evaluate(select=>Promise.allSettled(
          select.getAnimations().map(animation=>animation.finished)));
        await page.screenshot({path:path.join(artifacts,"browser-label-native-select-"+style+"-"+mode+".png")});
      }
    }
    reports.push({style,mode,phases});
  }
  assert.deepEqual(errors,[]);
  const files=["upstream/base/label.tsx","upstream/base/native-select.tsx","reference/label-native-select.tsx",
    "reference/capture-label-native-select.mjs"];
  const sources=Object.fromEntries(await Promise.all(files.map(async file=>
    [file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
  const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
  await fs.writeFile(path.join(repo,"tests/fixtures/label-native-select-browser.json"),
    JSON.stringify({commit,browser:browser.version(),sources,reports},null,2)+"\n");
  console.log("28 official NativeSelect Label pointer, focus, popup and naming states verified.");
} finally {
  await browser?.close();
  await server.close();
}
