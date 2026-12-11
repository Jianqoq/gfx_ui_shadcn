import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname;
const server=await createServer({
  root,configFile:path.join(root,'vite.config.mjs'),configLoader:'native',
  cacheDir:path.join(root,'../artifacts/vite-select-geometry'),optimizeDeps:{noDiscovery:true},
});
const hidden=process.argv.includes('--hidden');
let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
  const page=await browser.newPage({viewport:{width:760,height:640},deviceScaleFactor:1});
  const errors=[];
  page.on('pageerror', e=>errors.push(e.message));
  const evidence=[];
  const specs=hidden ? [
    {name:'selected-display-none',value:'banana',top:180,left:24,hide:['banana','display']},
    {name:'selected-visibility-hidden',value:'banana',top:180,left:24,hide:['banana','visibility']},
    {name:'group-display-none',value:'banana',top:180,left:24,hide:['group','display']},
    {name:'group-visibility-hidden',value:'banana',top:180,left:24,hide:['group','visibility']},
    {name:'unselected-first-display-none',value:'',top:180,left:24,hide:['apple','display']},
    {name:'hidden-top-fallback',value:'banana',top:8,left:24,hide:['banana','display']},
    {name:'offset-owned-portal',value:'banana',top:180,left:24,hide:['banana','display'],portal:'owner'},
    {name:'default-document-portal',value:'banana',top:180,left:24,hide:['banana','display'],portal:'document'},
  ] : [
    {name:'short-selected',value:'banana',top:180,left:24},
    {name:'empty',value:'',top:180,left:24},
    {name:'top-fallback',value:'banana',top:8,left:24},
    {name:'bottom-fallback',value:'banana',top:580,left:24},
    {name:'left-collision',value:'long',top:180,left:0},
    {name:'right-collision',value:'long',top:180,left:680},
    {name:'long-middle',value:'option-30',top:280,left:24,long:true},
    {name:'long-first',value:'option-0',top:280,left:24,long:true},
    {name:'long-last',value:'option-59',top:280,left:24,long:true}
  ];
  for(const style of ['nova','vega']) {
    for(const spec of specs) {
      const id=`light-${spec.long?'scroll':'selected'}`;
      const portal=spec.portal??(spec.hide?'viewport':undefined);
      await page.goto(`http://127.0.0.1:4185/?scene=selects&style=${style}&mode=light&case=${spec.long?'scroll':'selected'}&value=${spec.value}${portal==='document'?'&focus=true':''}`,{waitUntil:'networkidle'});
      await page.evaluate(()=>document.fonts.ready);
      await page.evaluate(({id,top,left,portal})=>{
        document.documentElement.style.overflow='hidden';
        document.body.style.overflow='hidden';
        document.querySelector('main').style.minHeight='100vh';
        const section=document.querySelector(`[data-testid="${id}-case"]`);
        Object.assign(section.style,{position:'absolute',top:`${top-24}px`,left:`${left}px`});
        if(portal==='viewport'){
          // Match the native window layout root's static origin while retaining DOM ownership.
          Object.assign(section.firstElementChild.style,{position:'fixed',top:'0px',left:'0px'});
        }
        document.querySelector(`[data-testid="${id}-trigger"]`).focus({preventScroll:true});
      },{id,...spec,portal});
      await page.waitForTimeout(30);
      if(spec.hide) {
        const [target,property]=spec.hide;
        await page.getByTestId(`${id}-${target}`).evaluate((element,property)=>{
          element.style[property]=property==='display'?'none':'hidden';
        },property);
        // Read the fixed positioner's untouched layout origin during Base's alignment pass.
        await page.evaluate(id=>{
          const read=Element.prototype.getBoundingClientRect;
          Element.prototype.getBoundingClientRect=function(){
            const bounds=read.call(this);
            if(!window.selectPositionerOrigin && !this.style?.left
                && this===document.querySelector(`[data-testid="${id}-content"]`)?.parentElement){
              window.selectPositionerOrigin={x:bounds.x,y:bounds.y};
            }
            return bounds;
          };
        },id);
      }
      // Home/End must not open a closed Select.
      for(const key of ['Home','End']) {
        await page.keyboard.press(key);
        assert.equal(await page.getByTestId(`${id}-trigger`).getAttribute('aria-expanded'),'false');
      }
      await page.evaluate(()=>window.scrollTo(0,0));
      await page.keyboard.press('ArrowDown');
      await page.waitForTimeout(160);
      const result=await page.evaluate(({id,value,hide})=>{
        const box=n=>{const b=n.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
        const trigger=document.querySelector(`[data-testid="${id}-trigger"]`);
        const v=document.querySelector(`[data-testid="${id}-value"]`);
        const popup=document.querySelector(`[data-testid="${id}-content"]`);
        const list=popup.querySelector('[role="listbox"]');
        const item=(value&&document.querySelector(`[data-testid="${id}-${value}"]`))||popup.querySelector('[role="option"]');
        const text=item.firstElementChild;
        const p=box(popup), t=box(text);
        const origin=window.selectPositionerOrigin;
        const textOffset=hide?.[1]==='display'
          ? {...t,x:t.x-origin.x,y:t.y-origin.y}
          : {...t,x:t.x-p.x,y:t.y-p.y+list.scrollTop};
        return {trigger:box(trigger),value:box(v),text:textOffset,naturalHeight:list.scrollHeight,maxHeight:parseFloat(getComputedStyle(popup).maxHeight),
          viewport:[document.documentElement.clientWidth,document.documentElement.clientHeight],
          popup:p,scroll:list.scrollTop,aligned:popup.dataset.side==='none',side:popup.dataset.side,
          positioner:box(popup.parentElement),focused:document.activeElement.dataset.testid,
          ...(hide?{initialPositioner:origin}:{}),
        };
      },{id,value:spec.value,hide:spec.hide});
      if(portal==='viewport') assert.deepEqual(result.initialPositioner,{x:0,y:0});
      evidence.push({style,name:spec.name,selection:spec.value,longList:!!spec.long,hide:spec.hide,portal,...result});
    }
  }
  assert.deepEqual(errors,[]);
  const fixture=hidden?'select-hidden-placement-browser.json':'select-positioning-browser.json';
  await fs.writeFile(path.join(root,'../tests/fixtures',fixture),JSON.stringify(evidence,null,2)+'\n');
  console.log(`${evidence.length} actual official Select placement cases; closed Home/End verified`);
} finally {
  await browser?.close();
  await server.close();
}
