import { assertTrigger } from "./popup-trigger.mjs";
import assert from "node:assert/strict";import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,out=path.join(root,"../artifacts"),server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
const settle=page=>page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<4;i++){await Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await new Promise(r=>requestAnimationFrame(r));}});
async function metrics(page){return page.evaluate(()=>[...document.querySelectorAll('[data-testid]')].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},role:n.getAttribute("role"),ariaModal:n.getAttribute("aria-modal"),fontSize:s.fontSize,lineHeight:s.lineHeight,weight:s.fontWeight,display:s.display,columns:s.gridTemplateColumns,rows:s.gridTemplateRows,row:s.gridRow,column:s.gridColumn,gap:s.gap,padding:s.padding,margin:s.margin,textAlign:s.textAlign,alignItems:s.alignItems,justifyItems:s.justifyItems,animation:s.animationName,duration:s.animationDuration}}));}
async function checkDescription(page) {
  const text = "The alert description has enough text to wrap and needs to avoid a short ending.";
  const expected = {
    balance: ["The alert description", "has enough text to", "wrap and needs to", "avoid a short ending."],
    pretty: ["The alert description", "has enough text to wrap", "and needs to avoid a", "short ending."],
  };
  let checks = 0;
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.setViewportSize({width: 960, height: 720});
    await page.goto(`http://127.0.0.1:4185/?scene=alert-dialogs&style=${style}&mode=${mode}`);
    await page.getByTestId("trigger").click();
    const description = page.getByTestId("description");
    await description.waitFor();
    await settle(page);
    const identity = await description.elementHandle();
    for (const [width, column] of [[960, style === "nova" ? 352 : 464], [480, style === "nova" ? 288 : 272]]) {
      await page.setViewportSize({width, height: 720});
      await settle(page);
      const [long, short] = await description.evaluate(node => {
        const source = node.textContent;
        const long = node.getBoundingClientRect().width;
        node.textContent = "Short confirmation.";
        const short = node.getBoundingClientRect().width;
        node.textContent = source;
        return [long, short];
      });
      assert.equal(long, column, `${style}/${mode} column at ${width}`);
      assert.ok(short > 0 && short < column, `${style}/${mode} short description at ${width}`);
      checks += 2;
    }
    await description.evaluate((node, text) => {
      node.style.width = "168px";
      node.textContent = text;
    }, text);
    for (const [width, recipe] of [[768, "pretty"], [767, "balance"], [768, "pretty"]]) {
      await page.setViewportSize({width, height: 720});
      await settle(page);
      const actual = await description.evaluate((node, previous) => {
        const source = node.firstChild;
        const range = document.createRange(), lines = new Map();
        for (let i = 0; i < source.length; i += 1) {
          range.setStart(source, i);
          range.setEnd(source, i + 1);
          const y = range.getBoundingClientRect().top;
          lines.set(y, (lines.get(y) ?? "") + source.data[i]);
        }
        return {
          sameNode: node === previous,
          width: node.getBoundingClientRect().width,
          recipe: getComputedStyle(node).textWrapStyle,
          rows: [...lines.values()].map(line => line.trim()),
        };
      }, identity);
      assert.deepEqual(actual, {sameNode: true, width: 168, recipe, rows: expected[recipe]});
      checks += 1;
    }
    await identity.dispose();
  }
  console.log(`Alert Dialog descriptions: ${checks} installed Chromium width and wrap checks`);
}
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:960,height:720},deviceScaleFactor:1}),errors=[],scenes=[];page.on("pageerror",e=>errors.push(e.message));await fs.mkdir(out,{recursive:true});
 for(const style of ["nova","vega"])for(const mode of ["light","dark"])for(const size of ["default","sm"])for(const media of [false,true]) {
  await page.setViewportSize({width:960,height:720});await page.goto(`http://127.0.0.1:4185/?scene=alert-dialogs&style=${style}&mode=${mode}&size=${size}&media=${media?1:0}`);await settle(page);
  await assertTrigger(page, "trigger");
  await page.getByTestId("trigger").click();await page.getByRole("alertdialog").waitFor();await settle(page);
  await assertTrigger(page, "trigger", "content");
  assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"cancel");assert.equal(await page.evaluate(()=>document.body.style.overflow),"hidden");
  const nodes=await metrics(page),prefix=`browser-alert-dialogs-${style}-${mode}-${size}-${media?"media":"plain"}`;
  assert.equal(nodes.find(n=>n.id==="content").duration,"0.1s");
  await page.mouse.move(950,700);await page.screenshot({path:path.join(out,prefix+".png"),animations:"disabled"});
  await page.mouse.click(10,700);assert.equal(await page.getByTestId("content").isVisible(),true);assert.equal((await page.evaluate(()=>window.alertState.events)).length,1);
  await page.getByTestId("action").click();assert.equal((await page.evaluate(()=>window.alertState)).actions,1);assert.equal(await page.getByTestId("content").isVisible(),true);
  await page.setViewportSize({width:480,height:720});await settle(page);const narrow=await metrics(page);
  await page.mouse.move(470,700);await page.screenshot({path:path.join(out,prefix+"-narrow.png"),animations:"disabled"});
  await page.keyboard.press("Escape");await page.getByTestId("content").waitFor({state:"hidden"});assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"trigger");
  await page.getByTestId("trigger").click();await settle(page);await page.getByTestId("cancel").click();await page.getByTestId("content").waitFor({state:"hidden"});
  await assertTrigger(page, "trigger");
  const state=await page.evaluate(()=>window.alertState);assert.deepEqual(state.events.map(e=>e.reason),["trigger-press","escape-key","trigger-press","close-press"]);
  scenes.push({style,mode,size,media,nodes,narrow,state});
 }
 await checkDescription(page);
 for(const kind of ["controlled","veto","false-policy"]) {
  await page.goto(`http://127.0.0.1:4185/?scene=alert-dialogs&kind=${kind}`);await settle(page);await page.getByTestId("trigger").click();await settle(page);
  if(kind==="controlled")assert.equal(await page.getByTestId("content").count(),0);
  else {await page.mouse.click(10,700);assert.equal(await page.getByTestId("content").isVisible(),true);await page.keyboard.press("Escape");await settle(page);assert.equal(await page.getByTestId("content").isVisible(),kind==="veto");}
  scenes.push({kind,state:await page.evaluate(()=>window.alertState)});
 }
 const rich=[];
 for(const style of ["nova","vega"]) for(const mode of ["light","dark"]) for(const width of [480,960]) {
  await page.setViewportSize({width,height:720});
  await page.goto(`http://127.0.0.1:4185/?scene=alert-dialogs&style=${style}&mode=${mode}&kind=rich`);
  await settle(page);
  await page.getByTestId("trigger").click();
  const dialog=page.getByRole("alertdialog");
  const policy=page.getByRole("link",{name:"removal policy"});
  await policy.waitFor();
  await settle(page);
  assert.equal(await policy.evaluate(node=>node===document.activeElement),true);
  const description=page.getByTestId("description");
  assert.equal(await dialog.getAttribute("aria-describedby"),await description.getAttribute("id"));
  assert.equal(await description.textContent(),"Read the removal policy before you continue.");
  await page.keyboard.press("Space");
  assert.equal(await page.evaluate(()=>window.alertState.links),0);
  await page.keyboard.press("Enter");
  assert.equal(await page.evaluate(()=>window.alertState.links),1);
  await page.keyboard.press("Tab");
  assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"cancel");
  await policy.hover();
  const link=await policy.evaluate(node=>{
   const style=getComputedStyle(node);
   const {x,y,width,height}=node.getBoundingClientRect();
   return {x,y,width,height,decoration:style.textDecorationLine,offset:style.textUnderlineOffset,
     color:style.color,foreground:getComputedStyle(document.querySelector("main")).color};
  });
  assert.equal(link.decoration,"underline");
  assert.equal(link.offset,"3px");
  assert.equal(link.color,link.foreground);
  const key=`${style}-${mode}-default-plain${width<640?"-narrow":""}-case-rich`;
  await page.screenshot({path:path.join(out,`browser-alert-dialogs-${key}.png`),animations:"disabled"});
  const original=await policy.elementHandle();
  await page.keyboard.press("Escape");
  await dialog.waitFor({state:"detached"});
  assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"trigger");
  await page.getByTestId("trigger").click();
  await policy.waitFor();
  await settle(page);
  assert.equal(await policy.evaluate((node, prior)=>node===document.activeElement&&node!==prior,original),true);
  await original.dispose();
  await page.getByTestId("cancel").click();
  await dialog.waitFor({state:"detached"});
  assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"trigger");
  rich.push({key,style,mode,width,link,state:await page.evaluate(()=>window.alertState)});
 }
 assert.deepEqual(errors,[]);
 await fs.writeFile(path.join(out,"browser-alert-dialogs.json"),JSON.stringify(scenes,null,2)+"\n");
 await fs.writeFile(path.join(out,"browser-alert-dialogs-rich.json"),JSON.stringify(rich,null,2)+"\n");
 console.log("Official Alert Dialog: 32 layout captures, three policy cases and eight rich link cases passed");
}finally{await browser?.close();await server.close();}
