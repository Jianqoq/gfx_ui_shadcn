import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});
let browser;
async function settle(page){
 for(let i=0;i<8;i++){await page.clock.runFor(16);await page.evaluate(()=>document.body.offsetHeight);}
 await page.getByTestId('light-scroll-content').evaluate(el=>{
  for(const animation of el.getAnimations({subtree:true}))animation.finish();
 });
}
async function reading(page,includeRows=false){
 return page.evaluate(includeRows=>{
  const popup=document.querySelector('[data-testid="light-scroll-content"]');
  const list=popup.querySelector('[role=listbox]');
  const group=document.querySelector('[data-testid="light-scroll-group"]');
  const p=popup.getBoundingClientRect(),g=group.getBoundingClientRect();
  const scroller=list.clientHeight<list.scrollHeight?list:popup;
  const arrow=side=>{
   const el=popup.querySelector('[data-slot="select-scroll-'+side+'-button"]');
   if(!el)return null;
   const b=el.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};
  };
  return {scroll:scroller.scrollTop,height:p.height,popupY:p.y,x:p.x,width:p.width,groupHeight:g.height,listHeight:list.clientHeight,listContent:list.scrollHeight,popupScroll:popup.scrollTop,popupContent:popup.scrollHeight,
   up:arrow('up'),down:arrow('down'),focused:document.activeElement?.getAttribute('data-testid'),
   rows:includeRows?Array.from(list.querySelectorAll('[role=option]'),el=>({top:el.offsetTop,height:el.offsetHeight})):undefined};
 },includeRows);
}
async function close(page){
 await page.keyboard.press('Escape');
 for(let i=0;i<8;i++){await page.clock.runFor(16);await page.evaluate(()=>document.body.offsetHeight);}
 await page.getByTestId('light-scroll-content').evaluateAll(elements=>{
  for(const el of elements)for(const animation of el.getAnimations({subtree:true}))animation.finish();
 });
 for(let i=0;i<8;i++){await page.clock.runFor(16);await page.evaluate(()=>document.body.offsetHeight);}
 assert.equal(await page.getByTestId('light-scroll-trigger').getAttribute('aria-expanded'),'false');
 // Trigger focus force-mounts the closed collection for typeahead. A completed exit
 // can therefore retain DOM; verify the completed state rather than demanding removal.
 await page.getByTestId('light-scroll-content').evaluateAll(elements=>{
  for(const el of elements){
   assertClosed(el);
  }
  function assertClosed(el){
   if(!el.hasAttribute('data-closed') || el.hasAttribute('data-ending-style') ||
      el.getAnimations().some(a=>a.playState!=='finished'))throw new Error('popup exit is not complete');
  }
 });

}
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const evidence=[];
 for(const style of ['nova','vega'])for(const aligned of [false,true])for(const selection of [0,30]){
  const page=await browser.newPage({viewport:{width:1040,height:360},deviceScaleFactor:1});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.clock.install();await page.clock.pauseAt(new Date(Date.now()+60000));
  await page.goto('http://127.0.0.1:4185/?scene=selects&mode=light&case=scroll&style='+style+'&align='+aligned+'&value=option-'+selection,{waitUntil:'networkidle'});
  await page.evaluate(()=>document.fonts.ready);
  await page.mouse.move(1000,350);
  await page.getByTestId('light-scroll-trigger').focus();
  await page.keyboard.press('ArrowDown');await settle(page);
  const initial=await reading(page,true),steps=[],upSteps=[];
  let entered=initial;
  if(initial.down){
   await page.mouse.move(initial.down.x+initial.down.width/2,initial.down.y+initial.down.height/2);
   entered=await reading(page);
   assert.equal(entered.scroll,initial.scroll,'entering must retain the initial delay');
   await page.clock.runFor(39);await page.evaluate(()=>document.body.offsetHeight);
   assert.equal((await reading(page)).scroll,initial.scroll,'no step before 40ms');
   await page.clock.runFor(1);await page.evaluate(()=>document.body.offsetHeight);
   steps.push(await reading(page));
   for(let i=1;i<8;i++){await page.clock.runFor(40);await page.evaluate(()=>document.body.offsetHeight);steps.push(await reading(page));}
   assert(steps[0].scroll>initial.scroll,'first actual mousemove must start scrolling');
   await page.mouse.move(1000,350);await page.evaluate(()=>document.body.offsetHeight);
   const stopped=await reading(page);
   await page.clock.runFor(160);await page.evaluate(()=>document.body.offsetHeight);
   assert.equal((await reading(page)).scroll,stopped.scroll,'leave must cancel the timer');
   const up=(await reading(page)).up;
   assert(up,'a scrolled list must expose its up arrow');
   await page.mouse.move(up.x+up.width/2,up.y+up.height/2);
   for(let i=0;i<8;i++){await page.clock.runFor(40);await page.evaluate(()=>document.body.offsetHeight);upSteps.push(await reading(page));}
   assert(upSteps[0].scroll<stopped.scroll,'up hover must step toward the beginning');
   await page.mouse.move(1000,350);
   const upStopped=await reading(page);
   await page.clock.runFor(160);await page.evaluate(()=>document.body.offsetHeight);
   assert.equal((await reading(page)).scroll,upStopped.scroll,'up leave must cancel the timer');
  }else{
   assert.equal(aligned,false,'aligned long lists expose their down arrow');
   assert.equal(initial.up,null);
  }

  await close(page);
  await page.getByTestId('light-scroll-trigger').focus();await page.keyboard.press('ArrowDown');await settle(page);
  // Native wheel steps use 40px per line; the browser's real wheel uses pixels.
  const wheels=[];
  for(const delta of [100000,100000,-100000,5]){
   const b=await page.getByTestId('light-scroll-content').boundingBox();
   await page.mouse.move(b.x+b.width/2,b.y+b.height/2);
   await page.mouse.wheel(0,delta);
   await page.clock.runFor(32);await page.evaluate(()=>document.body.offsetHeight);
   await page.waitForTimeout(30);
   await page.mouse.move(1000,350);
   wheels.push(await reading(page));
  }
  assert(wheels[0].scroll>initial.scroll);
  assert.equal(wheels[1].scroll,wheels[0].scroll);
  assert.equal(wheels[2].scroll,0);
  assert.equal(wheels[3].scroll,5);
  await page.mouse.move(1000,350);
  await close(page);
  await page.getByTestId('light-scroll-trigger').focus();await page.keyboard.press('ArrowDown');await settle(page);
  const reopened=await reading(page);
  const selectedRow=initial.rows[selection];
  assert(selectedRow.top>=reopened.scroll && selectedRow.top+selectedRow.height<=reopened.scroll+reopened.height,
    'reopening must expose the selected row, while a force-mounted normal popup can retain scroll');
  const navigation=[];
  for(const key of ['End','Home']){
   await page.keyboard.press(key);await settle(page);navigation.push(await reading(page));
  }
  assert.deepEqual(errors,[]);
  const stem='browser-select-scroll-'+style+'-'+aligned+'-'+selection;
  await page.screenshot({path:path.join(root,'../artifacts/'+stem+'.png')});
  evidence.push({style,aligned,selection,initial,entered,steps,upSteps,wheels,reopened,navigation});
  await page.close();
 }
 await fs.writeFile(path.join(root,'../tests/fixtures/select-scroll-browser.json'),JSON.stringify(evidence,null,2)+'\n');
 console.log(evidence.length+' actual official arrow/wheel sequences');
}finally{await browser?.close();await server.close();}
