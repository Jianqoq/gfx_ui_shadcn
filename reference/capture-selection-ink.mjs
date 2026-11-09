// Read actual pinned component selection paint; preserve all official source and style files.
import fs from "node:fs/promises"
import path from "node:path"
import assert from "node:assert/strict"
import {createHash} from "node:crypto"
import {createServer} from "vite"
import {chromium} from "playwright-core"
import "./generate.mjs"
const root=import.meta.dirname, artifacts=path.join(root,"../artifacts")
const cases=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/selection-ink-cases.json"),"utf8"))
const server=await createServer({
  root,configFile:path.join(root,"vite.config.mjs"),
  cacheDir:path.join(artifacts,".vite-selection-ink"),
  optimizeDeps:{entries:["selection-ink.html"]},server:{port:4207,strictPort:true}
})
let browser
try {
  await server.listen();await fs.mkdir(artifacts,{recursive:true})
  browser=await chromium.launch({channel:"chrome",headless:true})
  const profiles=[]
  for(const style of ["nova","vega"]) for(const mode of ["light","dark"]) {
    const page=await browser.newPage({viewport:{width:360,height:240},deviceScaleFactor:1})
    try {
      await page.goto("http://127.0.0.1:4207/selection-ink.html?"+new URLSearchParams({style,mode}))
      await page.getByTestId("plain").waitFor();await page.evaluate(()=>document.fonts.ready)
      await page.screenshot({path:path.join(artifacts,`browser-selection-ink-${style}-${mode}-none.png`)})
      const readings=[]
      for(const c of cases) {
        const reading=await page.getByTestId(c.id).evaluate((element,c)=>{
          const node=element.firstChild, selection=getSelection()
          const bytes=new TextEncoder().encode(node.textContent)
          const at=offset=>new TextDecoder("utf-8",{fatal:true}).decode(bytes.slice(0,offset)).length
          selection.setBaseAndExtent(node,at(c.start),node,at(c.end))
          const r=element.getBoundingClientRect(), s=getComputedStyle(element,"::selection")
          return {selected:selection.toString(),box:{x:r.x,y:r.y,width:r.width,height:r.height},
            selection:{color:s.color,background:s.backgroundColor},ink:getComputedStyle(element).color,
            selection_rects:Array.from(selection.getRangeAt(0).getClientRects(),r=>[r.x,r.y,r.width,r.height])}
        },c)
        assert.equal(reading.selected,new TextDecoder("utf-8",{fatal:true}).decode(new TextEncoder().encode(c.text).slice(c.start,c.end)))
        await page.screenshot({path:path.join(artifacts,`browser-selection-ink-${style}-${mode}-${c.id}.png`)})
        readings.push({id:c.id,...reading})
      }
      profiles.push({style,mode,cases:readings})
    } finally {await page.close()}
  }
  const names=["upstream/base/badge.tsx","upstream/styles/nova.css","upstream/styles/vega.css",
    "reference/selection-ink.tsx","reference/capture-selection-ink.mjs",
    "reference/document-theme.ts","reference/package-lock.json","tests/fixtures/selection-ink-cases.json",
    "assets/Inter.ttf","upstream/themes.ts","upstream/build/shadcn-tailwind-4.23.0.css","reference/selection-ink.html","reference/generate.mjs","reference/package.json","reference/vite.config.mjs","reference/cn.ts","reference/generated/reference.css","reference/generated/components/badge.tsx","reference/generated/nova/badge.tsx","reference/generated/vega/badge.tsx"]
  const sources={}
  for(const name of names) sources[name]=createHash("sha256").update(await fs.readFile(path.join(root,"..",name))).digest("hex")
  const result={schema:1,browser:browser.version(),sources,profiles}
  const json=JSON.stringify(result,null,2)+"\n"
  await fs.writeFile(path.join(root,"../tests/fixtures/selection-ink-browser.json"),json)
  await fs.writeFile(path.join(artifacts,"browser-selection-ink.json"),json)
  console.log("Captured "+profiles.reduce((sum,p)=>sum+p.cases.length,0)+" actual source selections")
} finally {await browser?.close();await server.close()}
