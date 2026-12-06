import { assertTrigger } from "./popup-trigger.mjs";
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
const settle = page => page.evaluate(async () => {
  await document.fonts.ready;
  await Promise.all(document.getAnimations().map(a => a.finished.catch(() => {})));
});
const state = async page => JSON.parse(await page.getByTestId("state").textContent());
const focus = page => page.evaluate(() => ({ id: document.activeElement?.getAttribute("data-testid"),
  text: document.activeElement?.textContent?.slice(0,80), tag: document.activeElement?.tagName }));
const read = page => page.locator('[data-slot^="dialog-"], [data-testid="name"], [data-testid="save"]').evaluateAll(nodes => nodes.map(n => {
  const b=n.getBoundingClientRect(),c=getComputedStyle(n);
  return { slot:n.dataset.slot, id:n.dataset.testid, x:b.x,y:b.y,width:b.width,height:b.height,
    role:n.getAttribute("role"),modal:n.getAttribute("aria-modal"),name:n.getAttribute("aria-labelledby"),
    description:n.getAttribute("aria-describedby"),display:c.display,direction:c.flexDirection,
    background:c.backgroundColor,color:c.color,shadow:c.boxShadow,padding:c.padding,margin:c.margin,
    radius:c.borderRadius,gap:c.gap,fontSize:c.fontSize,fontWeight:c.fontWeight,lineHeight:c.lineHeight,
    blur:c.backdropFilter,animation:c.animationName,duration:c.animationDuration,easing:c.animationTimingFunction };
}));
export async function captureDialogs(page,artifacts) {
  const evidence=[];
  async function start(style="nova",mode="light",kind="modal",width=960) {
    await page.setViewportSize({width,height:720});
    await page.goto(`http://127.0.0.1:4185/?scene=dialogs&style=${style}&mode=${mode}&kind=${kind}`,{waitUntil:"networkidle"});
    await page.evaluate(()=>document.fonts.ready);
    await assertTrigger(page, "trigger");
    await page.getByTestId("trigger").focus();await page.keyboard.press("Enter");
  }
  for(const style of ["nova","vega"])for(const mode of ["light","dark"]){
    await start(style,mode);
    const content=page.getByTestId("content");await content.waitFor({state:"visible"});
    // The official source imports tw-animate-css and shadcn/tailwind.css. A missing import made
    // this acceptance scene silently drop the source's enter/exit lifecycle.
    assert.equal(await content.evaluate(n=>getComputedStyle(n).animationName),"enter");
    await settle(page);assert.equal((await focus(page)).id,"name");
    await assertTrigger(page, "trigger", "content");
    await assertTrigger(page, "nested-trigger");
    const nodes=await read(page);
    const popup=nodes.find(n=>n.id==="content");
    assert.equal(popup.width,style==="nova"?384:448);
    assert.equal(popup.duration,"0.1s"); assert.equal(popup.easing,"ease");
    assert.equal(popup.modal,null);
    assert.equal(nodes.find(n=>n.slot==="dialog-overlay").blur,"blur(4px)");
    await page.mouse.move(950,710);
    await page.screenshot({path:path.join(artifacts,`browser-dialogs-${style}-${mode}.png`),animations:"disabled"});
    const tabs=[];
    for(let i=0;i<6;i++){await page.keyboard.press("Tab");await page.evaluate(()=>new Promise(r=>requestAnimationFrame(r)));tabs.push(await focus(page));}
    assert.equal(tabs[4].id,"name");
    await page.getByTestId("nested-trigger").click();await page.getByTestId("nested-content").waitFor({state:"visible"});
    await settle(page);assert.equal((await focus(page)).id,"nested-close");
    await assertTrigger(page, "nested-trigger", "nested-content");
    await page.keyboard.press("Escape");await page.getByTestId("nested-content").waitFor({state:"hidden"});
    assert.equal((await focus(page)).id,"nested-trigger");assert.equal((await state(page)).open,true);
    await assertTrigger(page, "nested-trigger");
    await assertTrigger(page, "trigger", "content");
    await page.keyboard.press("Escape");await content.waitFor({state:"hidden"});
    await assertTrigger(page, "trigger");
    assert.equal((await focus(page)).id,"trigger");
    assert.equal((await state(page)).events.at(-1).reason,"escape-key");
    await page.getByTestId("trigger").click();await content.waitFor({state:"visible"});await settle(page);
    await page.getByTestId("name").fill("Grace Hopper");
    await page.getByTestId("cancel").click();await content.waitFor({state:"hidden"});
    assert.equal((await state(page)).events.at(-1).reason,"close-press");
    assert.equal((await state(page)).complete.at(-1),false);
    await page.getByTestId("trigger").click();await content.waitFor({state:"visible"});await settle(page);
    assert.equal(await page.getByTestId("name").inputValue(),"Ada Lovelace");
    // Exercise the real imperative action without manufacturing a pointer through a modal scrim.
    await page.getByTestId("imperative-close").evaluate(n=>n.click());await content.waitFor({state:"hidden"});
    assert.equal((await state(page)).events.at(-1).reason,"imperative-action");
    await page.getByTestId("trigger").click();await content.waitFor({state:"visible"});await settle(page);
    await page.setViewportSize({width:480,height:720});await settle(page);
    const narrow=await read(page);assert.equal(narrow.find(n=>n.id==="content").width,448);
    await page.screenshot({path:path.join(artifacts,`browser-dialogs-${style}-${mode}-narrow.png`),animations:"disabled"});
    evidence.push({style,mode,nodes,narrow,tabs,state:await state(page)});
  }
  for(const kind of ["modal","nonmodal","trap","no-outside","veto","controlled","reentrant","no-close","footer-close"]){
    await start("nova","light",kind);
    if(kind==="controlled"||kind==="reentrant"){
      assert.equal((await state(page)).open,false);assert.equal((await state(page)).events[0].open,true);
      await page.getByTestId("content").waitFor({state:"hidden"});evidence.push({kind,state:await state(page)});continue;
    }
    await page.getByTestId("content").waitFor({state:"visible"});await settle(page);
    const nodes=await read(page);
    const closeCount=await page.getByTestId("content").getByRole("button",{name:"Close",exact:true}).count();
    assert.equal(closeCount,kind==="no-close"?0:kind==="footer-close"?2:1);
    const b=await page.getByTestId("outside").boundingBox();await page.mouse.click(b.x+b.width/2,b.y+b.height/2);
    await settle(page);
    const outside={focus:await focus(page),state:await state(page)};
    if(kind==="no-outside"||kind==="veto")assert.equal(outside.state.open,true);
    else assert.equal(outside.state.open,false);
    if(outside.state.open){await page.keyboard.press("Escape");await settle(page);}
    evidence.push({kind,nodes,outside,afterEscape:await state(page)});
  }
  for(const kind of ["no-initial","initial-target","no-final","final-target"]){
    await start("nova","light",kind);await settle(page);
    const initial=await focus(page);
    await page.keyboard.press("Escape");await page.getByTestId("content").waitFor({state:"hidden"});
    const final=await focus(page);
    assert.equal(initial.id,kind === "no-initial" ? "trigger" : kind === "initial-target" ? "save" : "name");
    assert.equal(final.id,kind === "no-final" ? null : kind === "final-target" ? "outside" : "trigger");
    if(kind === "no-final")assert.equal(final.tag,"BODY");
    evidence.push({kind,initial,final,state:await state(page)});
  }
  for(const kind of ["modal","trap","nonmodal","no-initial"]){
    await start("nova","light",kind);await settle(page);
    const inspect = () => page.evaluate(() => {
      const outside=document.querySelector('[data-testid="outside"]');
      let hidden=false;
      for(let n=outside;n;n=n.parentElement)hidden ||= n.getAttribute("aria-hidden")==="true";
      return {hidden,bodyOverflow:document.body.style.overflow,
        focus:document.activeElement?.getAttribute("data-testid"),
        content:!!document.querySelector('[data-testid="content"]')};
    });
    const opened=await inspect();
    if(kind==="no-initial"){
      await page.keyboard.press("Tab");await page.evaluate(()=>new Promise(r=>requestAnimationFrame(r)));
    }
    const afterTab=await focus(page);
    // initialFocus=false leaves the opener outside the popup. Sequential traversal can still
    // reach the next external control before entering the portal; closing must respect it.
    if(kind==="no-initial")assert.equal(afterTab.id,"imperative-close");
    // Pause the real source exit animation before it finishes so lifecycle assertions cannot
    // accidentally inspect an already-unmounted popup.
    await page.evaluate(()=>{
      document.addEventListener("animationstart",event=>{
        if(event.animationName==="exit"&&event.target.getAttribute("data-testid")==="content")
          event.target.getAnimations().forEach(animation=>animation.pause());
      },{capture:true});
    });
    await page.keyboard.press("Escape");
    await page.waitForFunction(()=>{
      const node=document.querySelector('[data-testid="content"]');
      return node?.getAnimations().some(a=>a.playState==="paused");
    });
    const exiting=await inspect();
    assert.equal(exiting.content,true);
    assert.equal(exiting.focus,kind==="no-initial"?afterTab.id:"name");
    assert.equal(exiting.hidden,false);
    assert.equal(exiting.bodyOverflow,"");
    assert.equal(opened.bodyOverflow,kind==="modal"||kind==="no-initial"?"hidden":"");
    await page.getByTestId("content").evaluate(n=>n.getAnimations().forEach(a=>a.finish()));
    await page.getByTestId("content").waitFor({state:"hidden"});
    const closed=await inspect();
    assert.equal(closed.focus,kind==="no-initial"?afterTab.id:"trigger");
    assert.equal(closed.content,false);
    assert.equal(opened.hidden,kind!=="nonmodal");
    evidence.push({kind,lifecycle:{opened,afterTab,exiting,closed}});
  }
  for(const kind of ["trap-no-outside","nonmodal-no-outside"]){
    await start("nova","light",kind);await settle(page);
    await page.getByTestId("outside").focus();
    await page.evaluate(()=>new Promise(r=>requestAnimationFrame(r)));
    const moved=await focus(page);
    await page.getByTestId("imperative-close").evaluate(n=>n.click());
    await page.getByTestId("content").waitFor({state:"hidden"});
    const final=await focus(page);
    assert.equal(moved.id,"outside");
    assert.equal(final.id,"outside");
    evidence.push({kind,moved,final,state:await state(page)});
  }
  for (const kind of ["nonmodal-focus-out", "nonmodal-focus-out-disabled", "nonmodal-trigger-focus", "nonmodal-veto-focus-out", "nonmodal-live", "trap-focus-out", "modal-focus-out"]) {
    await start("nova", "light", kind); await settle(page);
    await page.getByTestId(kind === "nonmodal-trigger-focus" ? "trigger" : "outside").focus();
    await settle(page);
    const programmed = { state: await state(page), focus: await focus(page) };
    // The pinned Portal preserves programmatic external focus. Its forward Tab guard owns the
    // focus-out close; translating the documentation as every external .focus() would differ.
    assert.equal(programmed.state.open, true); assert.equal(programmed.state.events.length, 1);
    let tabbed = null;
    if (kind === "nonmodal-trigger-focus") {
      await page.keyboard.press("Tab"); assert.equal((await focus(page)).id, "name");
      await page.keyboard.press("Shift+Tab"); assert.equal((await focus(page)).id, "trigger");
      assert.equal((await state(page)).events.length, 1);
      await page.keyboard.press("Escape");
    } else if (kind === "trap-focus-out" || kind === "modal-focus-out") {
      await page.keyboard.press("Escape");
    } else {
      await page.getByTestId("name").focus();
      for (let i=0; i<5; i++) await page.keyboard.press("Tab");
      await settle(page); tabbed = { state: await state(page), focus: await focus(page) };
      assert.equal(tabbed.focus.id, "imperative-close");
      if (kind === "nonmodal-focus-out" || kind === "nonmodal-veto-focus-out") {
        assert.equal(tabbed.state.events.at(-1).reason, "focus-out");
        assert.equal(tabbed.state.open, kind === "nonmodal-veto-focus-out");
      } else {
        assert.equal(tabbed.state.open, true); assert.equal(tabbed.state.events.length, 1);
        if (kind === "nonmodal-live") {
          await page.getByTestId("name").focus();
          await page.getByTestId("enable-dismissal").evaluate(n => n.click());
          await page.evaluate(() => new Promise(r => requestAnimationFrame(r)));
          for (let i=0; i<5; i++) await page.keyboard.press("Tab");
          await settle(page);
          assert.equal((await state(page)).events.at(-1).reason, "focus-out");
          assert.equal((await state(page)).open, false);
        } else await page.keyboard.press("Escape");
      }
    }
    if (kind !== "nonmodal-veto-focus-out") {
      await page.getByTestId("content").waitFor({state:"hidden"});
      assert.equal((await focus(page)).id, kind === "nonmodal-trigger-focus" ? "trigger" : kind === "trap-focus-out" || kind === "modal-focus-out" ? "outside" : "imperative-close");
    }
    evidence.push({ kind, programmed, tabbed, final: await state(page), finalFocus: await focus(page) });
  }
  await start("nova", "light", "held"); await settle(page);
  await page.keyboard.press("Escape"); await settle(page);
  const held = { state: await state(page), focus: await focus(page), mounted: await page.getByTestId("content").count() };
  await page.getByTestId("imperative-close").evaluate(n => n.click());
  await page.getByTestId("content").waitFor({state:"hidden"});
  const unmounted = { state: await state(page), focus: await focus(page) };
  assert.equal(held.mounted, 1); assert.equal(held.focus.id, "name");
  assert.equal(held.state.focusCalls, 0); assert.deepEqual(held.state.complete, [true]);
  assert.equal(unmounted.state.focusCalls, 1); assert.deepEqual(unmounted.state.complete, [true, false]);
  assert.equal(unmounted.focus.id, "trigger");
  evidence.push({ kind: "held", held, unmounted });
  await start("nova", "light", "force-open"); await settle(page);
  await page.getByTestId("name").fill("Grace Hopper");
  await page.evaluate(() => { window.forcedInput = document.querySelector('[data-testid="name"]'); });
  await page.getByTestId("imperative-close").evaluate(n => n.click());
  await page.waitForFunction(() => document.querySelector('[data-testid="name"]') !== window.forcedInput);
  await settle(page);
  const forced = { state: await state(page), expanded: await page.getByTestId("trigger").getAttribute("aria-expanded"), focus: await focus(page), value: await page.getByTestId("name").inputValue() };
  assert.equal(forced.state.open, true); assert.equal(forced.expanded, "false");
  assert.equal(forced.value, "Ada Lovelace"); assert.equal(forced.focus.id, "name");
  assert.deepEqual(forced.state.complete, [true, false]);
  await page.keyboard.press("Escape"); await page.getByTestId("content").waitFor({state:"hidden"});
  const forcedClosed = { state: await state(page), focus: await focus(page) };
  assert.deepEqual(forcedClosed.state.complete, [true, false, false]);
  assert.equal(forcedClosed.state.events.at(-1).trigger, null); assert.equal(forcedClosed.focus.id, "trigger");
  evidence.push({ kind: "force-open", forced, forcedClosed });
  // Keep the inner popup mounted in its real exit animation while testing ownership handoff.
  await start(); await settle(page);
  await page.getByTestId("nested-trigger").click(); await settle(page);
  await page.evaluate(() => {
    document.addEventListener("animationstart", event => {
      if (event.animationName === "exit" && ["content", "nested-content"].includes(event.target.getAttribute("data-testid")))
        event.target.getAnimations().forEach(animation => animation.pause());
    });
  });
  await page.keyboard.press("Escape");
  await page.waitForFunction(() => document.querySelector('[data-testid="nested-content"]')?.getAnimations().some(a => a.playState === "paused"));
  const innerExit = { state: await state(page), focus: await focus(page) };
  await page.keyboard.press("Escape");
  await page.waitForFunction(() => document.querySelector('[data-testid="content"]')?.getAnimations().some(a => a.playState === "paused"));
  const handoff = { state: await state(page), focus: await focus(page),
    innerMounted: await page.getByTestId("nested-content").count() };
  assert.equal(innerExit.state.open, true); assert.equal(innerExit.state.nested, false);
  assert.equal(innerExit.focus.id, "nested-close");
  assert.equal(handoff.state.open, false); assert.equal(handoff.state.nested, false);
  assert.equal(handoff.state.events.at(-1).reason, "escape-key");
  assert.equal(handoff.innerMounted, 1); assert.equal(handoff.focus.id, "nested-close");
  await page.locator('[data-slot="dialog-content"]').evaluateAll(nodes => nodes.forEach(n => n.getAnimations().forEach(a => a.finish())));
  await page.getByTestId("content").waitFor({state:"hidden"});
  evidence.push({ kind: "nested-exit-handoff", innerExit, handoff, final: await state(page), finalFocus: await focus(page) });
  await fs.writeFile(path.join(artifacts,"browser-dialogs.json"),JSON.stringify(evidence,null,2)+"\n");
}
if(process.argv[1]===import.meta.filename){
  await import("./generate.mjs");
  const {createServer}=await import("vite");const {chromium}=await import("playwright-core");
  const artifacts=path.resolve(import.meta.dirname,"../artifacts");await fs.mkdir(artifacts,{recursive:true});
  const server=await createServer({root:import.meta.dirname,configFile:path.join(import.meta.dirname,"vite.config.mjs")});let browser;
  try{await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
    const page=await browser.newPage({deviceScaleFactor:1});const errors=[];page.on("pageerror",e=>errors.push(e.message));
    await captureDialogs(page,artifacts);assert.deepEqual(errors,[]);console.log("Official Dialog styles, focus, nested scopes, dismissal and controlled transactions verified");
  }finally{await browser?.close();await server.close();}
}
