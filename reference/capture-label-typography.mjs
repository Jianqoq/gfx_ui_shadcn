import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root=import.meta.dirname,repo=path.resolve(root,".."),artifacts=path.join(repo,"artifacts");
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),
  cacheDir:path.join(artifacts,".vite-label-typography"),
  optimizeDeps:{entries:["label-typography.html"]},server:{port:4227,strictPort:true}});
let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||
    "C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
  const page=await browser.newPage({viewport:{width:440,height:250},deviceScaleFactor:1});
  const errors=[];
  page.on("pageerror",error=>errors.push(error.message));
  const reports=[];
  for(const style of ["nova","vega"]) for(const mode of ["light","dark"])
    for(const optical of ["auto","none"]) {
    await page.goto("http://127.0.0.1:4227/label-typography.html?style="+style+"&mode="+mode);
    await page.getByTestId("scalar-text").waitFor();
    await page.evaluate(()=>document.fonts.ready);
    // Preserve the unmodified default. This second, explicitly named control isolates the
    // font's optical axis; it is not a replacement source fixture or a native spacing tweak.
    if(optical==="none") await page.locator("main").evaluate(node=>node.style.fontOpticalSizing="none");
    const suffix=optical==="none"?"-no-optical":"";
    const phases=[];
    for(const phase of ["initial","recolor","append","resize"]) {
      if(phase!=="initial") {
        await page.evaluate(op=>window.applyLabelTypography(op),phase);
        await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
      }
      assert.equal(await page.locator("main").evaluate(node=>getComputedStyle(node).fontOpticalSizing),optical);
      const nodes=await page.locator("[data-testid]").evaluateAll(nodes=>nodes.map(node=>{
        const b=node.getBoundingClientRect(),c=getComputedStyle(node);
        const canvas=document.createElement("canvas"),ctx=canvas.getContext("2d");
        canvas.width=canvas.height=1;ctx.fillStyle=c.color;ctx.fillRect(0,0,1,1);
        return {id:node.dataset.testid,x:b.x,y:b.y,width:b.width,height:b.height,
          fontSize:c.fontSize,lineHeight:c.lineHeight,weight:c.fontWeight,
          family:c.fontFamily,optical:c.fontOpticalSizing,tracking:c.letterSpacing,
          rgb:Array.from(ctx.getImageData(0,0,1,1).data).slice(0,3)};
      }));
      await page.screenshot({path:path.join(artifacts,`browser-label-typography-${style}-${mode}-${phase}${suffix}.png`)});
      phases.push({phase,nodes});
    }
    const report={style,mode,optical,phases};
    reports.push(report);
    await fs.writeFile(path.join(artifacts,`browser-label-typography-${style}-${mode}${suffix}.json`),JSON.stringify(report,null,2)+"\n");
  }
  assert.deepEqual(errors,[]);
  const sources=Object.fromEntries(await Promise.all(["upstream/base/label.tsx","upstream/base/field.tsx",
    "upstream/styles/nova.css","upstream/styles/vega.css"].map(async file=>[
      file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")
    ])));
  const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
  await fs.writeFile(path.join(repo,"tests/fixtures/label-typography-browser.json"),
    JSON.stringify({commit,browser:browser.version(),sources,reports},null,2)+"\n");
  console.log("Captured 16 untouched and 16 explicitly controlled optical-axis Label states.");
} finally {await browser?.close();await server.close();}
