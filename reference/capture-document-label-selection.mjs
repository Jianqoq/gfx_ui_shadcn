// The pinned Label class, including FieldLabel composition, owns select-none.
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root=import.meta.dirname,repo=path.resolve(root,"..");
const specs=[
  {id:"default",allowed:false},
  {id:"ancestor-text",ancestor:"text",allowed:false},
  {id:"host-text",host:"text",allowed:true},
  {id:"child-text",child:"text",allowed:true},
  {id:"host-text-child-none",host:"text",child:"none",allowed:false},
  {id:"host-none-child-text",host:"none",child:"text",allowed:true},
];
const hosts=[
  {id:"label",page:"label-pointer.html",caption:"peer-caption"},
  {id:"field-label",page:"field-label.html",caption:"caption"},
];
const server=await createServer({
  root,configFile:path.join(root,"vite.config.mjs"),
  cacheDir:path.join(repo,"artifacts/.vite-document-label-selection"),
  optimizeDeps:{entries:["label-pointer.html","field-label.html"]},
  server:{port:4226,strictPort:true},
});
let browser;
try {
  await server.listen();
  browser=await chromium.launch({
    executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless:true,
  });
  const page=await browser.newPage({viewport:{width:760,height:680},deviceScaleFactor:1});
  const errors=[],reports=[];
  page.on("pageerror",error=>errors.push(error.message));
  for(const style of ["nova","vega"]) for(const mode of ["light","dark"]) {
    const cases=[];
    for(const host of hosts) for(const spec of specs) {
      await page.goto("http://127.0.0.1:4226/"+host.page+"?style="+style+"&mode="+mode);
      const caption=page.getByTestId(host.caption);
      await caption.waitFor();
      await page.evaluate(()=>document.fonts.ready);
      const before=await caption.evaluate((node,spec)=>{
        const label=node.closest("label");
        if(!label) throw Error("Missing actual Label host");
        if(spec.ancestor) label.parentElement.style.userSelect=spec.ancestor;
        if(spec.host) label.style.userSelect=spec.host;
        if(spec.child) node.style.userSelect=spec.child;
        getSelection().removeAllRanges();
        return {tag:label.tagName,text:node.textContent,
          hostSelect:getComputedStyle(label).userSelect,childSelect:getComputedStyle(node).userSelect};
      },spec);
      const bounds=await caption.boundingBox();
      await page.mouse.move(bounds.x+.1,bounds.y+bounds.height/2);
      await page.mouse.down();
      await page.mouse.move(bounds.x+bounds.width-.1,bounds.y+bounds.height/2,{steps:16});
      await page.mouse.up();
      const selected=await page.evaluate(()=>getSelection().toString());
      const programmatic=await caption.evaluate(node=>{
        const range=document.createRange();
        range.selectNodeContents(node);
        const selection=getSelection();
        selection.removeAllRanges();
        selection.addRange(range);
        return selection.toString();
      });
      assert.ok(selected===""||selected===before.text,host.id+" "+spec.id+" partial drag");
      if(!spec.allowed) assert.equal(selected,"",host.id+" "+spec.id+" pointer exclusion");
      assert.equal(programmatic,spec.allowed?before.text:"",host.id+" "+spec.id+" range");
      cases.push({host:host.id,request:spec,...before,selected,programmatic});
    }
    reports.push({style,mode,cases});
  }
  assert.deepEqual(errors,[]);
  for(const report of reports) assert.deepEqual(report.cases,reports[0].cases);
  console.log(JSON.stringify(reports[0].cases.map(({host,request,selected,programmatic})=>({
    host,id:request.id,selected,programmatic,
  })),null,2));
  const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
  const sources=Object.fromEntries(await Promise.all(["upstream/base/label.tsx","upstream/base/field.tsx"]
    .map(async file=>[file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
  await fs.writeFile(path.join(repo,"tests/fixtures/document-label-selection-browser.json"),
    JSON.stringify({commit,browser:browser.version(),sources,reports},null,2)+"\n");
  console.log("Captured 48 actual Label/FieldLabel pointer and programmatic selection cases.");
} finally {
  await browser?.close();
  await server.close();
}
