import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});
let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
  const page=await browser.newPage({viewport:{width:760,height:640},deviceScaleFactor:1});
  const errors=[];
  page.on('pageerror', e=>errors.push(e.message));
  const evidence=[];
  const specs=[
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
      await page.goto(`http://127.0.0.1:4185/?scene=selects&style=${style}&mode=light&case=${spec.long?'scroll':'selected'}&value=${spec.value}`,{waitUntil:'networkidle'});
      await page.evaluate(()=>document.fonts.ready);
      await page.evaluate(({id,top,left})=>{
        document.documentElement.style.overflow='hidden';
        document.body.style.overflow='hidden';
        document.querySelector('main').style.minHeight='100vh';
        const section=document.querySelector(`[data-testid="${id}-case"]`);
        Object.assign(section.style,{position:'absolute',top:`${top-24}px`,left:`${left}px`});
        document.querySelector(`[data-testid="${id}-trigger"]`).focus({preventScroll:true});
      },{id,...spec});
      await page.waitForTimeout(30);
      // Home/End must not open a closed Select.
      for(const key of ['Home','End']) {
        await page.keyboard.press(key);
        assert.equal(await page.getByTestId(`${id}-trigger`).getAttribute('aria-expanded'),'false');
      }
      await page.evaluate(()=>window.scrollTo(0,0));
      await page.keyboard.press('ArrowDown');
      await page.waitForTimeout(160);
      const result=await page.evaluate(({id,value})=>{
        const box=n=>{const b=n.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
        const trigger=document.querySelector(`[data-testid="${id}-trigger"]`);
        const v=document.querySelector(`[data-testid="${id}-value"]`);
        const popup=document.querySelector(`[data-testid="${id}-content"]`);
        const list=popup.querySelector('[role="listbox"]');
        const item=(value&&document.querySelector(`[data-testid="${id}-${value}"]`))||popup.querySelector('[role="option"]');
        const text=item.firstElementChild;
        const p=box(popup), t=box(text);
        return {trigger:box(trigger),value:box(v),text:{...t,x:t.x-p.x,y:t.y-p.y+list.scrollTop},naturalHeight:list.scrollHeight,maxHeight:parseFloat(getComputedStyle(popup).maxHeight),
          viewport:[document.documentElement.clientWidth,document.documentElement.clientHeight],
          popup:p,scroll:list.scrollTop,aligned:popup.dataset.side==='none',side:popup.dataset.side,
          positioner:box(popup.parentElement),focused:document.activeElement.dataset.testid};
      },{id,value:spec.value});
      evidence.push({style,name:spec.name,selection:spec.value,longList:!!spec.long,...result});
    }
  }
  assert.deepEqual(errors,[]);
  await fs.writeFile(path.join(root,'../tests/fixtures/select-positioning-browser.json'),JSON.stringify(evidence,null,2)+'\n');
  console.log(`${evidence.length} actual official Select placement cases; closed Home/End verified`);
} finally {
  await browser?.close();
  await server.close();
}
