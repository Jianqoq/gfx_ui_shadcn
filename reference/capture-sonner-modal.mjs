import fs from "node:fs/promises"
import path from "node:path"
import crypto from "node:crypto"
import "./generate.mjs"
import {createServer} from "vite"
import {chromium} from "playwright-core"

const root=import.meta.dirname
const repo=path.resolve(root,"..")
const server=await createServer({
  root,configFile:path.join(root,"vite.config.mjs"),cacheDir:path.join(repo,"artifacts/.vite-sonner-modal"),
  resolve:{alias:Object.fromEntries(["sonner","next-themes"].map(name=>[
    name,path.join(root,"sonner-deps/node_modules",name,"dist/index.mjs")
  ]))},
  server:{port:4298,strictPort:true,hmr:{overlay:false}},
  optimizeDeps:{entries:["sonner-modal.html"]},
})
const check=(value,message)=>{if(!value)throw Error(message)}
const cases=[]
let browser
try {
  await fs.mkdir(path.join(repo,"artifacts"),{recursive:true})
  await server.listen()
  browser=await chromium.launch({
    executablePath:process.env.CHROME_PATH??"C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless:true,
  })
  for(const mode of ["light","dark"]) {
    const page=await browser.newPage({viewport:{width:820,height:560},reducedMotion:"reduce"})
    const errors=[]
    page.on("pageerror",error=>errors.push(error.message))
    await page.goto("http://127.0.0.1:4298/sonner-modal.html?mode="+mode)
    await page.getByRole("button",{name:"Save chart settings",exact:true}).click()
    const copy=page.getByRole("button",{name:"Copy",exact:true})
    const close=page.getByRole("button",{name:"Close toast",exact:true})
    await copy.waitFor()
    check(await close.count()===1,mode+": close must remain accessible")
    check(await page.getByRole("button",{name:"Background action",exact:true}).count()===0,
      mode+": modal background must remain inaccessible")
    const before=await page.locator("body").ariaSnapshot()
    await page.screenshot({path:path.join(repo,"artifacts/browser-sonner-modal-"+mode+"-before.png")})
    await copy.click()
    check(await page.evaluate(()=>window.copied)===1,mode+": Copy action")
    check(await page.getByRole("dialog").isVisible(),mode+": Copy must not dismiss modal")
    await close.click()
    await page.locator("[data-sonner-toast]").waitFor({state:"detached"})
    check(await page.getByRole("dialog").isVisible(),mode+": toast Close must not dismiss modal")
    const after=await page.locator("body").ariaSnapshot()
    await page.screenshot({path:path.join(repo,"artifacts/browser-sonner-modal-"+mode+"-after.png")})
    await page.getByRole("dialog").getByRole("button",{name:"Close",exact:true}).click()
    await page.getByRole("button",{name:"Background action",exact:true}).waitFor()
    check(errors.length===0,JSON.stringify(errors))
    cases.push({mode,before,after,copies:1,toastClosed:true,dialogPreserved:true,backgroundRestored:true,errors})
    await page.close()
  }
} finally {
  await browser?.close()
  await server.close()
}
const inputs=[
  "reference/capture-sonner-modal.mjs","reference/sonner-modal.tsx","reference/sonner-modal.html",
  "reference/package-lock.json","reference/sonner-deps/package-lock.json","reference/generate.mjs",
  "reference/vite.config.mjs","reference/registry-base.mjs","reference/cn.ts","reference/icons.tsx",
  "upstream/base/dialog.tsx","upstream/base/sonner.tsx","upstream/base/button.tsx",
  "upstream/styles/nova.css","upstream/build/create-style-map.ts","upstream/build/transform-style-map.ts",
  "upstream/reference-globals.css","upstream/build/base-registry.ts","upstream/build/shadcn-tailwind-4.23.0.css",
  "upstream/themes.ts","assets/Inter.ttf","reference/sonner-deps/node_modules/sonner/dist/index.mjs",
  "reference/sonner-deps/node_modules/sonner/dist/styles.css","reference/node_modules/@base-ui/react/package.json",
]
const sources={}
for(const name of inputs) sources[name]=crypto.createHash("sha256").update(await fs.readFile(path.join(repo,name))).digest("hex")
const report={scope:"Official modal isolation with independently accessible global Sonner actions; not pixel parity.",sources,cases}
await fs.writeFile(path.join(repo,"tests/fixtures/sonner-modal-browser.json"),JSON.stringify(report,null,2)+"\n")
console.log(JSON.stringify({profiles:cases.length,copyAndClosePassed:true,modalPreserved:true,backgroundIsolationPreserved:true}))
