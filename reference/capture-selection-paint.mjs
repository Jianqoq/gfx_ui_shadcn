// Measure actual highlight pixels separately from DOM Range font rectangles.
import fs from "node:fs/promises"
import path from "node:path"
import assert from "node:assert/strict"
import {createHash} from "node:crypto"
import {createServer} from "vite"
import {chromium} from "playwright-core"
import "./generate.mjs"
const root=import.meta.dirname,artifacts=path.join(root,"../artifacts/selection-paint")
const cases=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/selection-paint-cases.json"),"utf8"))
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),cacheDir:path.join(artifacts,".vite"),
 optimizeDeps:{entries:["selection-paint.html"]},server:{port:4208,strictPort:true}})
let browser
try {
 await server.listen();await fs.mkdir(artifacts,{recursive:true})
 browser=await chromium.launch({channel:"chrome",headless:true})
 const profiles=[]
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  const page=await browser.newPage({viewport:{width:480,height:220},deviceScaleFactor:1})
  try {
   const readings=[]
   for(const c of cases) {
    await page.goto("http://127.0.0.1:4208/selection-paint.html?"+new URLSearchParams({style,mode,case:c.id}))
    const target=page.getByTestId("text");await target.waitFor();await page.evaluate(()=>document.fonts.ready)
    await page.screenshot({path:path.join(artifacts,"browser-"+style+"-"+mode+"-"+c.id+"-none.png")})
    const reading=await target.evaluate((element,c)=>{
     const rect=r=>[r.x,r.y,r.width,r.height],computed=getComputedStyle(element)
     let selected,rangeRects=[]
     if(element instanceof HTMLInputElement || element instanceof HTMLTextAreaElement) {
      element.focus();element.setSelectionRange(c.start,c.end);selected=element.value.slice(element.selectionStart,element.selectionEnd)
     } else {
      const nodes=[],walker=document.createTreeWalker(element,NodeFilter.SHOW_TEXT)
      for(let node=walker.nextNode();node;node=walker.nextNode())nodes.push(node)
      const at=offset=>{
       let count=offset
       for(const node of nodes){if(count<=node.textContent.length)return [node,count];count-=node.textContent.length}
       throw Error("selection offset outside source")
      }
      const [start,si]=at(c.start),[end,ei]=at(c.end)
      getSelection().setBaseAndExtent(start,si,end,ei)
      selected=getSelection().toString();rangeRects=Array.from(getSelection().getRangeAt(0).getClientRects(),rect)
     }
     return {box:rect(element.getBoundingClientRect()),rangeRects,selected,
      css:{font:computed.font,fontFamily:computed.fontFamily,fontSize:computed.fontSize,lineHeight:computed.lineHeight,
       padding:[computed.paddingTop,computed.paddingRight,computed.paddingBottom,computed.paddingLeft],
       border:[computed.borderTopWidth,computed.borderRightWidth,computed.borderBottomWidth,computed.borderLeftWidth]}}
    },c)
    assert.equal(reading.selected,c.text.slice(c.start,c.end))
    await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))))
    const screenshot="browser-"+style+"-"+mode+"-"+c.id+".png"
    await page.screenshot({path:path.join(artifacts,screenshot)})
    readings.push({id:c.id,...reading,screenshot})
   }
   profiles.push({style,mode,cases:readings})
  } finally {await page.close()}
 }
 const names=["tests/fixtures/selection-paint-cases.json","reference/selection-paint.html","reference/selection-paint.tsx",
  "reference/capture-selection-paint.mjs","reference/generate.mjs","reference/document-theme.ts","reference/cn.ts",
  "reference/vite.config.mjs","reference/package.json","reference/package-lock.json","assets/Inter.ttf","upstream/themes.ts",
  "upstream/base/card.tsx","upstream/base/input.tsx","upstream/base/textarea.tsx","upstream/styles/nova.css","upstream/styles/vega.css",
  "upstream/build/shadcn-tailwind-4.23.0.css","reference/generated/reference.css",
  ...["card","input","textarea"].flatMap(c=>["components","nova","vega"].map(s=>"reference/generated/"+s+"/"+c+".tsx"))]
 const sources={}
 for(const name of names)sources[name]=createHash("sha256").update(await fs.readFile(path.join(root,"..",name))).digest("hex")
 const result={schema:1,browser:browser.version(),sources,profiles}
 await fs.writeFile(path.join(root,"../tests/fixtures/selection-paint-browser.json"),JSON.stringify(result,null,2)+"\n")
 await fs.writeFile(path.join(artifacts,"browser.json"),JSON.stringify(result,null,2)+"\n")
 console.log("Captured "+profiles.reduce((n,p)=>n+p.cases.length,0)+" actual selection paint cases")
} finally {await browser?.close();await server.close()}
