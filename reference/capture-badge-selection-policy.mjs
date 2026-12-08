// Capture pinned Badge selection policy from actual source hosts and trusted pointer input.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root=import.meta.dirname;
const artifacts=path.resolve(root,"../artifacts");
const cases=[
  {id:"span",label:"plain-label"},
  {id:"span-role-button",label:"plain-label",role:"button"},
  {id:"span-none",label:"plain-label",select:"none"},
  {id:"span-none-child-text",label:"plain-label",select:"none",childSelect:"text"},
  {id:"span-all",label:"plain-label",select:"all",partial:true},
  {id:"placeholder",label:"placeholder-label"},
  {id:"link",label:"link-default-label"},
  {id:"link-alt",label:"link-default-label",alt:true},
  {id:"link-not-draggable",label:"link-default-label",draggable:false},
  {id:"link-text",label:"link-default-label",select:"text"},
  {id:"link-none-alt",label:"link-default-label",select:"none",alt:true},
  {id:"button",label:"custom-label"},
  {id:"button-text",label:"custom-label",select:"text"},
  {id:"button-child-text",label:"custom-label",childSelect:"text"},
  {id:"button-none",label:"custom-label",select:"none"},
  {id:"button-ancestor-text",label:"custom-label",ancestorSelect:"text"},
  {id:"button-ancestor-none",label:"custom-label",ancestorSelect:"none"},
  {id:"button-ancestor-none-child-text",label:"custom-label",ancestorSelect:"none",childSelect:"text"},
  {id:"button-ancestor-text-host-none",label:"custom-label",ancestorSelect:"text",select:"none"},
  {id:"link-ancestor-text",label:"link-default-label",ancestorSelect:"text"},
  {id:"span-ancestor-none",label:"plain-label",ancestorSelect:"none"},
  {id:"span-ancestor-none-child-text",label:"plain-label",ancestorSelect:"none",childSelect:"text"},
  {id:"span-ancestor-text-host-none",label:"plain-label",ancestorSelect:"text",select:"none"},
  {id:"draggable-span",label:"plain-label",draggable:true},
  {id:"draggable-span-alt",label:"plain-label",draggable:true,alt:true},
  {id:"non-draggable-span",label:"plain-label",draggable:false},
];
const server=await createServer({
  root,configFile:path.join(root,"vite.config.mjs"),
  cacheDir:path.join(artifacts,".vite-badge-selection-policy"),
  optimizeDeps:{entries:["badges.html"]},server:{port:4225,strictPort:true},
});
let browser;
try {
  await server.listen();
  browser=await chromium.launch({
    executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless:true,
  });
  const page=await browser.newPage({viewport:{width:860,height:600},deviceScaleFactor:1});
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  const reports=[];
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    const results=[];
    for(const spec of cases) {
      await page.goto("http://127.0.0.1:4225/badges.html?style="+style+"&mode="+mode);
      await page.getByTestId(spec.label).waitFor();
      await page.evaluate(()=>document.fonts.ready);
      const before=await page.evaluate(spec=>{
        const label=document.querySelector('[data-testid="'+spec.label+'"]');
        const host=label.closest('[data-slot="badge"]');
        if(spec.ancestorSelect) host.parentElement.style.userSelect=spec.ancestorSelect;
        if(spec.select) host.style.userSelect=spec.select;
        if(spec.childSelect) label.style.userSelect=spec.childSelect;
        if(spec.role) host.setAttribute("role",spec.role);
        if(spec.draggable!==undefined) host.draggable=spec.draggable;
        getSelection().removeAllRanges();
        return {tag:host.tagName,role:host.getAttribute("role"),href:host.getAttribute("href"),
          draggable:host.draggable,hostSelect:getComputedStyle(host).userSelect,
          childSelect:getComputedStyle(label).userSelect,text:label.textContent};
      },spec);
      const b=await page.getByTestId(spec.label).boundingBox();
      const start=spec.partial ? b.x+b.width*.31 : b.x+.1;
      const end=spec.partial ? b.x+b.width*.67 : b.x+b.width-.1;
      const middle=b.y+b.height/2;
      if(spec.alt) await page.keyboard.down("Alt");
      try {
        await page.mouse.move(start,middle);
        await page.mouse.down();
        await page.mouse.move(end,middle,{steps:16});
        await page.mouse.up();
      } finally {
        if(spec.alt) await page.keyboard.up("Alt");
      }
      const selected=await page.evaluate(()=>getSelection().toString());
      let clicked;
      let reverseSelected;
      if(spec.partial) {
        await page.evaluate(()=>getSelection().removeAllRanges());
        await page.mouse.click(start,middle);
        clicked=await page.evaluate(()=>getSelection().toString());
        await page.evaluate(()=>getSelection().removeAllRanges());
        await page.mouse.move(end,middle);
        await page.mouse.down();
        await page.mouse.move(start,middle,{steps:16});
        await page.mouse.up();
        reverseSelected=await page.evaluate(()=>getSelection().toString());
      }
      const programmatic=await page.evaluate(id=>{
        const label=document.querySelector('[data-testid="'+id+'"]');
        const s=getSelection();
        s.setBaseAndExtent(label.firstChild,0,label.firstChild,label.firstChild.length);
        return s.toString();
      },spec.label);
      results.push({request:spec,...before,selected,programmatic,clicked,reverseSelected});
    }
    reports.push({style,mode,cases:results});
  }
  assert.deepEqual(errors,[]);
  for(const report of reports) assert.deepEqual(report.cases,reports[0].cases);
  const expected={
    span:[true,true],"span-role-button":[true,true],"span-none":[false,false],
    "span-none-child-text":[true,true],"span-all":[true,true],placeholder:[true,true],
    link:[false,true],"link-alt":[true,true],"link-not-draggable":[false,true],
    "link-text":[false,true],"link-none-alt":[false,false],button:[false,true],
    "button-text":[true,true],"button-child-text":[true,true],"button-none":[false,false],
    "button-ancestor-text":[true,true],"button-ancestor-none":[false,false],
    "button-ancestor-none-child-text":[true,true],"button-ancestor-text-host-none":[false,false],
    "link-ancestor-text":[false,true],"span-ancestor-none":[false,false],
    "span-ancestor-none-child-text":[true,true],"span-ancestor-text-host-none":[false,false],
    "draggable-span":[false,false],"draggable-span-alt":[false,false],"non-draggable-span":[true,true],
  };
  for(const report of reports) for(const c of report.cases) {
    const [pointer,programmatic]=expected[c.request.id];
    assert.equal(c.selected,pointer?c.text:"",c.request.id+" pointer selection");
    assert.equal(c.programmatic,programmatic?c.text:"",c.request.id+" programmatic selection");
    if(c.request.partial) {
      assert.equal(c.clicked,c.text,c.request.id+" partial click selection");
      assert.equal(c.reverseSelected,c.text,c.request.id+" partial reverse selection");
    }
  }
  const {commit}=JSON.parse(await fs.readFile(path.resolve(root,"../upstream/manifest.json"),"utf8"));
  await fs.writeFile(path.resolve(root,"../tests/fixtures/badge-selection-policy-browser.json"),
    JSON.stringify({commit,browser:browser.version(),platform:process.platform,reports},null,2)+"\n");
  console.log(JSON.stringify(reports[0].cases.map(c=>({
    id:c.request.id,tag:c.tag,draggable:c.draggable,select:c.hostSelect,
    childSelect:c.childSelect,selected:c.selected,programmatic:c.programmatic,
  })),null,2));
  console.log("Four pinned Badge selection-policy profiles matched.");
} finally {
  await browser?.close();
  await server.close();
}
