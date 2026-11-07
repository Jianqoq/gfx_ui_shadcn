import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {chromium} from "playwright-core";
import {createServer} from "vite";

const root=import.meta.dirname;
const artifacts=path.resolve(root,"../artifacts");
const parts=["group","ctrl","command","composed","literal","nested","authored","context","tooltip","controls","toggle","join-first","join-second"];
const server=await createServer({
  root,configFile:path.join(root,"vite.config.mjs"),
  cacheDir:path.join(artifacts,".vite-kbd-composition"),
  optimizeDeps:{entries:["index.html"]},server:{port:4223,strictPort:true},
});
let browser;
try {
  await server.listen();
  await fs.mkdir(artifacts,{recursive:true});
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
  const page=await browser.newPage({viewport:{width:480,height:360},deviceScaleFactor:1});
  const cdp=await page.context().newCDPSession(page);await cdp.send("DOM.enable");await cdp.send("CSS.enable");
  const errors=[];
  page.on("pageerror",error=>errors.push(error.message));
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    const scene=`kbd-composition-${style}-${mode}`;
    await page.goto(`http://127.0.0.1:4223/?scene=kbd-composition&style=${style}&mode=${mode}`);
    await page.getByTestId("nested").waitFor();
    await page.evaluate(()=>document.fonts.ready);
    const frames=[];
    for (const phase of ["tooltip","plain"]) {
      const frame=await page.evaluate(({phase,parts})=>{
        const read=id=>document.querySelector(`[data-testid="${id}"]`);
        return {phase,boxes:Object.fromEntries(parts.map(id=>{
          const {x,y,width,height}=read(id).getBoundingClientRect();
          return [id,[x,y,width,height]];
        })),styles:Object.fromEntries(["composed","literal","nested","tooltip"].map(id=>{
          const s=getComputedStyle(read(id));
          return [id,{font:s.fontFamily,size:s.fontSize,line:s.lineHeight,weight:s.fontWeight,color:s.color,background:s.backgroundColor,pointer:s.pointerEvents,select:s.userSelect}];
        }))};
      },{phase,parts});
      assert.deepEqual(frame.boxes.nested.slice(2),[12,12]);
      assert.deepEqual(frame.boxes.authored.slice(2),[20,10]);
      assert.equal(frame.styles.literal.size,"12px");
      assert.equal(frame.styles.literal.weight,"500");
      assert.equal(frame.styles.composed.pointer,"none");
      assert.equal(frame.styles.composed.select,"none");
      const {root}=await cdp.send("DOM.getDocument");
      const {nodeId}=await cdp.send("DOM.querySelector",{nodeId:root.nodeId,selector:'[data-testid="join-first"]'});
      const {fonts}=await cdp.send("CSS.getPlatformFontsForNode",{nodeId});
      frame.raw_text={font_family:await page.getByTestId("join-first").evaluate(node=>getComputedStyle(node).fontFamily),fonts:fonts.map(font=>({family:font.familyName,post_script:font.postScriptName}))};
      frames.push(frame);
      await page.screenshot({path:path.join(artifacts,`browser-${scene}-${phase}.png`)});
      await page.getByTestId("toggle").click();
      await page.mouse.move(475,355);
    }
    const inert=await page.getByTestId("inert").boundingBox();
    await page.mouse.click(inert.x+inert.width/2,inert.y+inert.height/2);
    assert.equal(await page.getByTestId("actions").textContent(),"0");
    await page.getByTestId("active").click();
    await page.keyboard.press("Shift+Tab");
    assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"inert");
    await page.keyboard.press("Space");
    assert.equal(await page.getByTestId("actions").textContent(),"2");
    await fs.writeFile(path.join(artifacts,`browser-${scene}.json`),JSON.stringify(frames,null,2)+"\n");
  }
  assert.deepEqual(errors,[]);
  console.log("Four pinned Kbd composition scenes passed layout, pointer and keyboard checks");
} finally {
  await browser?.close();
  await server.close();
}
