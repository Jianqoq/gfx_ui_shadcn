import assert from "node:assert/strict";
import "./generate.mjs";
import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,artifacts=path.join(root,"../artifacts"),cases=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/card-cases.json"),"utf8"));
async function captureSpacing(page, style, initial) {
 const parts = ["card", "header", "title", "description", "content", "sheet", "body", "footer", "accept"];
 const modes = ["light", "dark"];
 const ids = modes.flatMap(mode => parts.map(part => `${mode}-spacing-${part}`));
 await page.evaluate(ids => {
  window.cardSpacingOwners = new Map(ids.map(id => [id, document.querySelector(`[data-testid="${id}"]`)]));
 }, ids);
 const phases = [];
 for (const phase of cases.spacing[0].phases) {
  for (const id of phase.press) {
   await page.getByTestId(id).click();
  }
  const boxes = await page.evaluate(() => [...window.cardSpacingOwners].map(([id, original]) => {
   const node = document.querySelector(`[data-testid="${id}"]`);
   if (node !== original) throw new Error(`Card spacing remounted ${id}`);
   const {x, y, width, height} = node.getBoundingClientRect();
   return {id, box: {x, y, width, height}};
  }));
  for (const [index, mode] of modes.entries()) {
   const get = part => boxes.find(row => row.id === `${mode}-spacing-${part}`).box;
   const [card, header, body, sheet, footer] =
    ["card", "header", "body", "sheet", "footer"].map(get);
   const defaults = style === "nova" ? [16, 12] : [24, 16];
   const expected = phase.spacing[index] ?? defaults[index];
   assert.equal(header.y - card.y, expected);
   assert.equal(body.x - card.x, expected);
   assert.equal(sheet.x, card.x);
   assert.equal(sheet.width, card.width);
   assert.equal(footer.y, sheet.y + sheet.height);
  }
  if (phase.screenshot) {
   await page.mouse.move(1020, 980);
   await page.screenshot({path: path.join(artifacts, `browser-cards-${style}-spacing-32.png`)});
  }
  phases.push({name: phase.name, boxes});
 }
 const restored = phases.at(-1).boxes;
 for (const row of restored) {
  assert.deepEqual(row.box, initial.find(candidate => candidate.id === row.id).box);
 }
 return phases;
}

async function captureContainment(page, style, rows) {
 const expected = style === "nova" ? 36 : 52;
 for (const mode of ["light", "dark"]) {
  const box = name => rows.find(row => row.id === `${mode}-${name}`).box;
  assert.equal(box("intrinsic-card").width, expected);
  assert.equal(box("intrinsic-header").height, 44);
  assert.equal(box("intrinsic-action-item").width, 40);
 }
 await page.evaluate(() => {
  window.queryMarkers = [...document.querySelectorAll(".card-query-marker")];
 });
 const phases = [];
 for (const [name, control] of [["initial", null], ["compact", "compact"], ["restored", "theme"]]) {
  if (control) await page.getByTestId("light-query-" + control).click();
  const boxes = await page.evaluate(() => window.queryMarkers.map(marker => {
   if (marker !== document.querySelector(`[data-testid="${marker.dataset.testid}"]`)) {
    throw new Error("Container query remounted a descendant");
   }
   const header = marker.closest("[data-slot=card-header]");
   const styles = getComputedStyle(header);
   const box = ({x, y, width, height}) => ({x, y, width, height});
   return {
    id: marker.dataset.testid,
    box: box(marker.getBoundingClientRect()),
    outerWidth: header.getBoundingClientRect().width,
    inlineSize: header.clientWidth - parseFloat(styles.paddingLeft) - parseFloat(styles.paddingRight),
    color: getComputedStyle(marker).backgroundColor,
   };
  }));
  for (const row of boxes) {
   const compact = name === "compact" && row.id.startsWith("light");
   const padding = compact ? 32 : style === "nova" ? 16 : 24;
   assert.equal(row.outerWidth, 280);
   assert.equal(row.inlineSize, 280 - 2 * padding);
   assert.equal(row.color, compact ? "rgb(100, 116, 139)" : "rgb(22, 163, 74)");
  }
  if (name === "compact") {
   await page.mouse.move(1020, 980);
   await page.screenshot({path: path.join(artifacts, `browser-cards-${style}-containment-compact.png`)});
  }
  phases.push({name, boxes});
 }
 assert.deepEqual(phases.at(-1).boxes, phases[0].boxes);
 return phases;
}

async function captureAnchors(page) {
 return page.locator("[data-card-anchor]").evaluateAll(nodes => {
  const box = ({x, y, width, height}) => ({x, y, width, height});
  return nodes.map(node => ({
   id: node.dataset.testid,
   name: node.textContent.trim().replace(/\s+/g, " "),
   href: node.getAttribute("href"),
   box: box(node.getBoundingClientRect()),
   fragments: Array.from(node.getClientRects(), box),
  }));
 });
}

async function captureDirection(page, rows) {
 const anchors = await captureAnchors(page);
 const keyboard = [];
 for (const mode of ["light", "dark"]) {
  const box = id => rows.find(row => row.id === `${mode}-${id}`).box;
  const anchor = id => anchors.find(row => row.id === `${mode}-${id}`).box;
  assert.ok(box("rtl-action").x < box("rtl-title").x);
  assert.ok(box("ltr-action").x > box("ltr-title").x);
  assert.ok(box("rtl-cancel").x < box("rtl-save").x);
  assert.ok(box("ltr-cancel").x > box("ltr-save").x);
  const rtl = anchor("rtl-policy"), description = box("rtl-description");
  assert.ok(Math.abs(rtl.x + rtl.width - description.x - description.width) < 0.03);
  assert.equal(anchor("ltr-policy").x, box("ltr-description").x);
  for (const name of cases.direction[0].focus) {
   const id = `${mode}-${name}`;
   await page.keyboard.press("Tab");
   assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), id);
   keyboard.push(id);
  }
 }
 return {anchors, keyboard};
}

await fs.mkdir(artifacts,{recursive:true});
const server=await createServer({
 root,
 configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(artifacts,".vite-cards"),
 // Other HTML entries own isolated dependencies such as Sonner and Recharts.
 optimizeDeps:{entries:["index.html"]},
});let browser;
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:1040,height:1000},deviceScaleFactor:1});const errors=[];page.on("pageerror",e=>errors.push(e.message));const all=[];
 for(const style of ["nova","vega"])for(const group of Object.keys(cases)) {
  await page.goto(`http://127.0.0.1:4185/?scene=cards&style=${style}&group=${group}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
  const rows=await page.evaluate(()=>[...document.querySelectorAll("[data-testid]:not([data-card-anchor])")].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},display:s.display,padding:[s.paddingTop,s.paddingRight,s.paddingBottom,s.paddingLeft],gap:s.gap,font:s.fontSize,line:s.lineHeight,weight:s.fontWeight,color:s.color,radius:[s.borderTopLeftRadius,s.borderTopRightRadius,s.borderBottomLeftRadius,s.borderBottomRightRadius],columns:s.gridTemplateColumns,rows:s.gridTemplateRows,border:[s.borderTopWidth,s.borderBottomWidth],shadow:s.boxShadow}}));
  const get=id=>rows.find(r=>r.id===`light-${id}`);
  if(group==="composition") {assert.equal(get("small-title").font,"14px");assert.equal(get("small-title").line,style==="nova"?"19.25px":"21px");assert.equal(get("default").padding[2],style==="nova"?"0px":"24px");}
  if(group==="selectors") {assert.equal(get("hidden-footer").padding[2],style==="nova"?"0px":"24px");}
  if(group==="standalone") {assert.equal(get("alone-header").padding[3],"0px");assert.equal(get("alone-footer").padding[0],"0px");}
  if(group==="nested")assert.equal(get("inner-default-title").font,"14px");
  if(group==="attributes"){
   const normal=style==="nova"?"16px":"24px", small=style==="nova"?"12px":"16px";
   assert.equal(get("effective-small").padding[0],small);
   assert.equal(get("effective-small").padding[2],style==="nova"?"0px":small);
   assert.equal(get("effective-small-header").padding[3],small);
   assert.match(get("effective-small-header").columns,/ 42px$/);
   assert.equal(get("effective-small-header").rows.split(" ").length,2);
   assert.equal(get("nested-size-override").padding[0],normal);
   assert.equal(get("nested-size-override").padding[2],normal);
   assert.equal(get("nested-size-title").font,"14px");
   assert.equal(get("empty-size").padding[0],normal);
   assert.equal(get("empty-size-title").font,"16px");
   assert.equal(get("raw-card-title").font,"16px");
   assert.equal(get("raw-card-footer").padding[3],"0px");
  }
  if(group==="media") {assert.equal(get("leading").padding[0],"0px");assert.notEqual(get("second").padding[0],"0px");}
  await page.screenshot({path:path.join(artifacts,`browser-cards-${style}-${group}.png`)});
  if (group === "inline") {
   assert.equal(get("literal-card").padding[0], "0px");
   assert.deepEqual(get("literal-image").radius, ["14px", "14px", "14px", "14px"]);
   const anchors = await captureAnchors(page);
   assert.ok(anchors.find(anchor => anchor.id === "light-inline-link").fragments.length > 1,
    "narrow Card must wrap its inline link");
   const panel = page.getByTestId("light-inline-panel");
   await page.keyboard.press("Tab");
   assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), "light-inline-link");
   await page.keyboard.press("Space");
   assert.equal(await panel.getAttribute("data-activations"), "0");
   await page.keyboard.press("Enter");
   assert.equal(await panel.getAttribute("data-activations"), "1");
   await page.keyboard.press("Tab");
   assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), "dark-inline-link");
   all.push({ style, group, rows, inline: { anchors, keyboard: true } });
  } else if (group === "spacing") {
   all.push({ style, group, rows, spacing: await captureSpacing(page, style, rows) });
  } else if (group === "direction") {
   all.push({ style, group, rows, direction: await captureDirection(page, rows) });
  } else if (group === "containment") {
   all.push({ style, group, rows, containment: await captureContainment(page, style, rows) });
  } else {
   all.push({style,group,rows});
  }
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(artifacts,"browser-cards.json"),JSON.stringify(all,null,2)+"\n");console.log("Official Card: seven composable parts, small/standalone/nested/hidden selectors, authored attributes, inline content, borders, live spacing, RTL, inline containment and direct edge images passed");
}finally{await browser?.close();await server.close()}
