import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate.mjs';
const root=import.meta.dirname;
const entry='select-source-parts.html';
const server=await createServer({
 root,configLoader:'runner',cacheDir:path.join(root,'../artifacts/.vite-select-focus'),
 optimizeDeps:{entries:[entry]},
 server:{host:'127.0.0.1',port:0,strictPort:false,watch:null,ws:false},
});
const focus=target=>({type:'focus',target});
const key=key=>({type:'key',key});
const resize=(width,height)=>({type:'resize',width,height});
const specs=[
 {name:'closed-blur-reset',actions:[focus('trigger'),key('b'),focus('after'),focus('trigger'),key('a')],value:'long',open:false,focused:'trigger'},
 {name:'closed-timeout',actions:[focus('trigger'),key('b'),{type:'wait',ms:800},key('a')],value:'long',open:false,focused:'trigger'},
 {name:'opening-clears-session',actions:[focus('trigger'),key('b'),key('ArrowDown'),key('a')],value:'blueberry',open:true,focused:'long'},
 {name:'open-blur-reset',actions:[focus('trigger'),key('ArrowDown'),key('b'),focus('after'),focus('trigger'),key('a')],value:'long',open:false,focused:'trigger'},
 {name:'tab-forward',actions:[focus('before'),key('Tab'),key('ArrowDown'),key('Tab')],value:'banana',open:false,focused:'after'},
 {name:'tab-backward',actions:[focus('trigger'),key('ArrowDown'),key('Shift+Tab')],value:'banana',open:false,focused:'trigger'},
 {name:'aligned-focus-trigger',actions:[focus('trigger'),key('ArrowDown'),key('b'),focus('trigger')],value:'banana',open:false,focused:'trigger'},
 {name:'normal-focus-trigger-retains-session',align:false,actions:[focus('trigger'),key('ArrowDown'),key('b'),focus('trigger'),key('a')],value:'banana',open:true,focused:'banana'},
 {name:'escape-resets-session',actions:[focus('trigger'),key('ArrowDown'),key('b'),key('Escape'),key('a')],value:'long',open:false,focused:'trigger'},
 {name:'space-on-fresh-open',actions:[focus('trigger'),key('b'),key('ArrowDown'),key('Space')],value:'blueberry',open:false,focused:'trigger'},
 {name:'aligned-trigger-continues-session',actions:[focus('trigger'),key('ArrowDown'),key('b'),focus('trigger'),key('a')],value:'banana',open:false,focused:'trigger'},
 {name:'retained-trigger-click',actions:[focus('trigger'),focus('after'),{type:'click',target:'trigger'}],value:'banana',open:true,focused:'banana'},
 {name:'normal-tab-backward',align:false,actions:[focus('trigger'),key('ArrowDown'),key('Shift+Tab')],value:'banana',open:false,focused:'trigger'},
 {name:'closed-repeated-letter',actions:[focus('trigger'),key('b'),key('b')],value:'banana',open:false,focused:'trigger'},
];
const boundaries=[
 {name:'disabled-option-navigation',actions:[focus('trigger'),key('ArrowDown'),key('ArrowUp'),key('Enter'),key('Space'),key('ArrowUp'),key('ArrowUp'),key('End'),key('ArrowDown'),key('Shift+Tab')],value:'banana',open:false,focused:'trigger'},
 {name:'aligned-resize',actions:[focus('trigger'),key('ArrowDown'),resize(1000,1050)],opens:[false,true,false],value:'banana',open:false,focused:'trigger'},
 {name:'anchored-resize',align:false,actions:[focus('trigger'),key('ArrowDown'),resize(1000,1050),key('Escape')],opens:[false,true,true,false],value:'banana',open:false,focused:'trigger'},
 {name:'fallback-resize-and-reopen',actions:[resize(1040,165),focus('trigger'),key('ArrowDown'),resize(1040,1100),focus('trigger'),key('Escape'),key('ArrowDown'),resize(1000,1050)],opens:[false,false,true,true,true,false,true,false],value:'banana',open:false,focused:'trigger'},
];
const finalFocus=[
 {name:'preserve-final-focus',finalFocus:'preserve',actions:[focus('trigger'),key('ArrowDown'),key('Escape')],value:'banana',open:false,focused:null,calls:[]},
 {name:'target-final-focus',finalFocus:'before',actions:[focus('trigger'),key('ArrowDown'),key('Escape')],value:'banana',open:false,focused:'before',calls:[]},
 {name:'target-preserves-forward-tab',finalFocus:'before',actions:[focus('trigger'),key('ArrowDown'),key('Tab')],value:'banana',open:false,focused:'after',calls:[]},
 {name:'resolve-keyboard-close',finalFocus:'resolve',actions:[focus('trigger'),key('ArrowDown'),key('Escape')],value:'banana',open:false,focused:'before',calls:['keyboard']},
 {name:'resolve-item-press-without-interaction',finalFocus:'resolve',actions:[focus('trigger'),key('ArrowDown'),{type:'click',target:'blueberry'}],value:'blueberry',open:false,focused:'after',calls:['']},
 {name:'resolve-outside-pointer-close',finalFocus:'resolve',actions:[focus('trigger'),key('ArrowDown'),{type:'outside'}],value:'banana',open:false,focused:'after',calls:['mouse']},
 {name:'resolve-default-after-tab',finalFocus:'resolve-auto',actions:[focus('trigger'),key('ArrowDown'),key('Tab')],value:'banana',open:false,focused:'after',calls:['keyboard']},
];
const testId=name=>['before','after'].includes(name)?`focus-${name}`:`light-selected-${name}`;
async function snapshot(page,recordFinalFocus){
 const trigger=page.getByTestId('light-selected-trigger');
 const state=JSON.parse(await page.getByTestId('light-selected-state').textContent());
 return {open:await trigger.getAttribute('aria-expanded')==='true',value:state.value,events:state.events,
  display:(await trigger.innerText()).trim(),focused:await page.evaluate(()=>document.activeElement?.getAttribute('data-testid')??null),
  tabStops:await page.locator('[role=option]').evaluateAll(items=>items.map(el=>({id:el.getAttribute('data-testid'),tabIndex:el.tabIndex}))),
  ...(recordFinalFocus ? {focusCalls:state.focusCalls} : {}) };
}
let browser;
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const results=[];
 for(const group of [specs,boundaries,finalFocus])for(const style of ['nova','vega'])for(const spec of group){
  const page=await browser.newPage({viewport:{width:1040,height:1100},deviceScaleFactor:1});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.clock.install();await page.clock.pauseAt(new Date(Date.now()+60000));
  const url=new URL(`${entry}?case=selected&mode=light&focus=true&style=${style}&align=${spec.align!==false}`,server.resolvedUrls.local[0]);
  if(spec.finalFocus)url.searchParams.set('final-focus',spec.finalFocus);
  await page.goto(url.href);
  await page.getByTestId('light-selected-trigger').waitFor();
  await page.evaluate(async style=>{
   await document.fonts.ready;
   const column=document.querySelector(`.style-${style}`),computed=getComputedStyle(column);
   document.body.classList.add(`style-${style}`);
   for(const property of computed)if(property.startsWith('--'))document.body.style.setProperty(property,computed.getPropertyValue(property));
   document.body.style.fontFamily=computed.fontFamily;
  },style);
  const checkpoints=[];
  for(const [index,action] of spec.actions.entries()){
   if(action.type==='focus')await page.getByTestId(testId(action.target)).focus();
   if(action.type==='click')await page.getByTestId(testId(action.target)).click();
   if(action.type==='outside')await page.mouse.click(700,450);
   if(action.type==='key')await page.keyboard.press(action.key);
   if(action.type==='resize'){
    await page.setViewportSize({width:action.width,height:action.height});
    await page.evaluate(()=>document.body.offsetHeight);
   }
   if(action.type==='wait')await page.clock.runFor(action.ms);
   // React can commit between rAF tasks. Advance distinct turns so queued initial
   // focus also runs; one large fake-clock batch can leave the post-render rAF pending.
   for(let frame=0;frame<8;frame++){
    await page.clock.runFor(16);
    await page.evaluate(()=>document.body.offsetHeight);
   }
   if((spec.finalFocus || action.type==='resize' || action.key==='Escape') && await page.getByTestId('light-selected-trigger').getAttribute('aria-expanded')==='false'){
    await page.getByTestId('light-selected-content').evaluateAll(popups=>{
     for(const popup of popups)for(const animation of popup.getAnimations({subtree:true}))animation.finish();
    });
    await page.clock.runFor(64);
   }
   const checkpoint=await snapshot(page,Boolean(spec.finalFocus));
   if(spec.name==='normal-focus-trigger-retains-session' && [2,3].includes(index)){
    // Playwright's fake JS clock does not own the compositor's CSS animation time.
    // Finish paint animations before geometry/raster capture; semantic checkpoints above
    // still exercise the untouched official component and its actual focus behavior.
    await page.getByTestId('light-selected-content').evaluate(el=>{
     for(const animation of el.getAnimations({subtree:true}))animation.finish();
    });
    const prefix=path.join(root,`../artifacts/browser-select-focus-${style}-step-${index}`);
    const boxes=await page.locator('[role=option], [data-slot=select-group], [data-slot=select-label]').evaluateAll(items=>items.map(el=>({id:el.getAttribute('data-testid'),box:el.getBoundingClientRect().toJSON()})));
    await page.screenshot({path:`${prefix}.png`});
    await fs.writeFile(`${prefix}.json`,JSON.stringify(boxes,null,2)+'\n');
   }
   checkpoints.push(checkpoint);
  }
  const result=checkpoints.at(-1);
  assert.equal(result.value,spec.value,`${style} ${spec.name}: ${JSON.stringify(result)}`);
  assert.equal(result.open,spec.open,`${style} ${spec.name}: ${JSON.stringify(result)}`);
  assert.equal(result.focused,spec.focused===null ? null : testId(spec.focused),`${style} ${spec.name}: ${JSON.stringify(result)}`);
  if(spec.finalFocus)assert.deepEqual(result.focusCalls,spec.calls,`${style} ${spec.name}`);
  if(spec.opens)assert.deepEqual(checkpoints.map(checkpoint=>checkpoint.open),spec.opens,`${style} ${spec.name}`);
  assert.deepEqual(errors,[]);
  results.push({style,name:spec.name,align:spec.align!==false,actions:spec.actions,checkpoints,...(spec.finalFocus ? {finalFocus:spec.finalFocus} : {})});
  await page.close();
 }
 await fs.writeFile(path.join(root,'../tests/fixtures/select-focus-browser.json'),JSON.stringify(results,null,2)+'\n');
 console.log(`${results.length} actual official focus/typeahead/Tab sequences`);
}finally{await browser?.close();await server.close();}
