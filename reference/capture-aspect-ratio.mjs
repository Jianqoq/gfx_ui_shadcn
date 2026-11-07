// Constraint contract of the pinned official component, using ordinary per-property overrides.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const cases=JSON.parse(await fs.readFile(path.join(root,"aspect-ratio-cases.json"),"utf8"));
const artifacts = path.resolve(root, "../artifacts");
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-aspect-ratio"),
  optimizeDeps: { entries: ["index.html"] },
  server: { port: 4222, strictPort: true },
});
let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
  const page=await browser.newPage({viewport:{width:920,height:640},deviceScaleFactor:1});
  await page.goto("http://127.0.0.1:4222/?scene=layout");
  await page.locator('[data-slot="aspect-ratio"]').first().waitFor();
  assert.equal(await page.evaluate(()=>document.compatMode),"CSS1Compat",
    "the official component reference must run in HTML standards mode");
  await page.evaluate(()=>document.fonts.ready);
  await fs.mkdir(artifacts, { recursive: true });
  await page.screenshot({ path: path.join(artifacts, "browser-layout-parts.png") });
  await page.setViewportSize({ width: 960, height: 800 });
  const rows=await page.evaluate(cases=>{
    const node=document.querySelector('[data-slot="aspect-ratio"]');
    // Isolate ordinary block formatting from the layout demo's fixed-height flex column.
    // Otherwise the demo shrinks the parent and makes percentage heights definite.
    const parent=document.createElement("div");parent.className="style-nova";
    document.body.appendChild(parent);parent.appendChild(node);
    const apply=(node,style)=>Object.entries(style).forEach(([key,value])=>{
      node.style[key]=typeof value==="number"?`${value}px`:value;
    });
    return cases.map(c=>{
      // This is property-level CSS configuration, corresponding to native StyleExt. Passing a
      // replacement React style object would intentionally replace the component's --ratio too.
      parent.style.cssText="display:block";apply(parent,c.parent);
      node.style.cssText="";node.style.setProperty("--ratio",String(c.ratio));apply(node,c.root);
      node.replaceChildren(...c.children.map(style=>{const child=document.createElement("div");apply(child,style);return child;}));
      const box=n=>{const b=n.getBoundingClientRect(),p=parent.getBoundingClientRect();return{x:b.x-p.x,y:b.y-p.y,width:b.width,height:b.height};};
      const style=getComputedStyle(node);
      return{id:c.id,root:box(node),children:[...node.children].map(box),ratio:style.aspectRatio,
        display:style.display,overflow:style.overflow,role:node.getAttribute("role"),tabIndex:node.getAttribute("tabindex")};
    });
  },cases);
  assert.equal(rows.length,cases.length);assert.equal(rows.find(r=>r.id==="zero").root.height,24);
  await fs.writeFile(path.join(artifacts, "browser-aspect-ratio.json"), JSON.stringify(rows, null, 2) + "\n");
  console.log(`${rows.length} official AspectRatio constraint cases captured in standards mode`);
}finally{await browser?.close();await server.close();}
