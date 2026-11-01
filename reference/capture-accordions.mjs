import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
  const page=await browser.newPage({viewport:{width:920,height:640},deviceScaleFactor:1});
  const artifacts=path.join(root,"../artifacts");await fs.mkdir(artifacts,{recursive:true});
  const all=[];const errors=[];
  page.on("pageerror",error=>errors.push(error.message));
  for (const style of ["nova","vega"]) {
    await page.goto(`http://127.0.0.1:4185/?scene=accordions&style=${style}`,{waitUntil:"networkidle"});
    assert.equal(await page.evaluate(()=>document.compatMode),"CSS1Compat");await page.evaluate(()=>document.fonts.ready);
    const snapshot=()=>page.evaluate(()=>[...document.querySelectorAll('[data-slot="accordion-trigger"]')].map(n=>{
      const s=getComputedStyle(n),b=n.getBoundingClientRect(),h=n.parentElement,icon=[...n.querySelectorAll("svg")].find(i=>getComputedStyle(i).display!=="none");
      const r=icon.getBoundingClientRect(),panel=n.getAttribute("aria-controls")?document.getElementById(n.getAttribute("aria-controls")):null;
      const pb=panel?.getBoundingClientRect();
      const paragraph=n.getAttribute("aria-expanded")==="true"?panel?.querySelector("p"):null;
      const input=paragraph?panel?.querySelector("input"):null;
      const bounds=element=>{if(!element)return null;const b=element.getBoundingClientRect();return {id:element.dataset.testid,x:b.x,y:b.y,width:b.width,height:b.height};};
      return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},
        header:h.tagName,font:s.fontFamily,fontSize:s.fontSize,fontWeight:s.fontWeight,lineHeight:s.lineHeight,
        paddingTop:s.paddingTop,paddingBottom:s.paddingBottom,border:s.borderTopWidth,radius:s.borderTopLeftRadius,
        tabIndex:n.tabIndex,nativeDisabled:n.disabled,ariaDisabled:n.getAttribute("aria-disabled"),expanded:n.getAttribute("aria-expanded"),controls:n.getAttribute("aria-controls"),
        icon:{x:r.x,y:r.y,width:r.width,height:r.height},panel:panel?.getAttribute("role")??null,
        paragraphBox:bounds(paragraph),paragraphMargin:paragraph?parseFloat(getComputedStyle(paragraph).marginBottom):null,inputBox:bounds(input),
        panelBox:pb?{id:panel.dataset.testid,x:pb.x,y:pb.y,width:pb.width,height:pb.height}:null};
    }));
    const initial=await snapshot();assert.equal(initial[0].header,"H3");assert.equal(initial[2].tabIndex,0);
    assert.equal(initial[2].nativeDisabled,false);assert.equal(initial[2].ariaDisabled,"true");
    assert.equal(initial[0].panel,"region");assert.equal(initial[1].controls,null);
    const margins=await page.getByTestId("light-paragraph-first").evaluate(p=>{
      const read=()=>parseFloat(getComputedStyle(p).marginBottom);const result=[read()];
      const sibling=document.createElement("span");sibling.hidden=true;p.parentElement.append(sibling);result.push(read());
      sibling.remove();result.push(read());return result;
    });
    assert.deepEqual(margins,[0,16,0],"source paragraph selector must count hidden element siblings");
    await page.screenshot({path:path.join(artifacts,`browser-accordions-${style}.png`)});
    const first=page.getByTestId("light-trigger-first");await first.focus();await page.keyboard.press("ArrowDown");
    assert.equal(await first.evaluate(n=>n===document.activeElement),true);
    await page.keyboard.press("Tab");assert.equal(await page.getByTestId("light-trigger-second").evaluate(n=>n===document.activeElement),true);
    await page.keyboard.press("Tab");const disabled=page.getByTestId("light-trigger-disabled");assert.equal(await disabled.evaluate(n=>n===document.activeElement),true);
    await page.keyboard.press("Space");assert.equal(await disabled.getAttribute("aria-expanded"),"false");
    await first.focus();await page.waitForTimeout(180);await page.screenshot({path:path.join(artifacts,`browser-accordions-${style}-focus.png`)});
    // Match the native scenario's explicit first close before opening the second Item.
    await page.keyboard.press("Space");assert.equal(await first.getAttribute("aria-expanded"),"false");
    const second=page.getByTestId("light-trigger-second");await second.click();
    const motion=await page.getByTestId("light-content-second").evaluate(n=>{
      const s=getComputedStyle(n);const a=n.getAnimations()[0];if(a){a.pause();a.currentTime=Number(a.effect.getTiming().duration)/2;}
      return {duration:s.animationDuration,easing:s.animationTimingFunction,height:n.getBoundingClientRect().height,scrollHeight:n.scrollHeight};
    });
    await page.getByTestId("light-content-second").evaluate(n=>n.getAnimations().forEach(a=>a.finish()));
    await page.getByTestId("light-body-input").fill("Changed body");await second.click();await page.waitForTimeout(260);
    assert.equal(await page.getByTestId("light-body-input").count(),0);
    await second.click();await page.waitForTimeout(260);assert.equal(await page.getByTestId("light-body-input").inputValue(),"Fresh body");
    await page.getByTestId("light-keep").click();await page.getByTestId("light-body-input").fill("Retained body");
    await second.click();await page.waitForTimeout(260);await second.click();await page.waitForTimeout(260);
    assert.equal(await page.getByTestId("light-body-input").inputValue(),"Retained body");
    const retained=await snapshot();
    await page.screenshot({path:path.join(artifacts,`browser-accordions-${style}-retained.png`)});
    await page.getByTestId("light-veto").click();await first.click();assert.equal(await first.getAttribute("aria-expanded"),"false");
    const events=await page.getByTestId("light-events").textContent();
    await page.goto(`http://127.0.0.1:4185/?scene=accordions&style=${style}&parts=triggers`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
    await page.mouse.move(910,630);
    const triggers=await snapshot();await page.screenshot({path:path.join(artifacts,`browser-accordion-triggers-${style}.png`)});
    await page.getByTestId("light-trigger-first").focus();await page.waitForTimeout(180);await page.screenshot({path:path.join(artifacts,`browser-accordion-triggers-${style}-focus.png`)});
    all.push({style,initial,motion,events,triggers,retained});
  }
  assert.deepEqual(errors,[],"official reference raised a browser error");
  await fs.writeFile(path.join(artifacts,"browser-accordions.json"),JSON.stringify(all,null,2)+"\n");
  console.log("Official Accordion metrics, keyboard, disabled, cancellation and body-lifetime acceptance passed for Nova and Vega");
} finally {await browser?.close();await server.close();}
