import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root=import.meta.dirname;
const repo=path.resolve(root,'..');
const server=await createServer({
  root,configFile:path.join(root,'vite.config.mjs'),
  cacheDir:path.join(repo,'artifacts/.vite-scroll-area-keyboard'),
  server:{watch:null,ws:false},
  optimizeDeps:{entries:['scroll-area-focus.html'],include:['@base-ui/react/scroll-area','@base-ui/react/direction-provider']},
});
const cases=[
  ['arrow','ArrowDown'],['page','PageDown'],['home','Control+Home'],['end','End'],
  ['space','Shift+Space'],['horizontal','ArrowLeft'],['same','ArrowDown','ArrowDown'],
  ['reverse','ArrowDown','ArrowUp'],['axis','ArrowDown','ArrowRight'],
  ['shift-arrow','Shift+ArrowDown'],['ctrl-arrow','Control+ArrowDown'],
  ['child','ArrowDown'],['child-space','Space'],['child-shift-space','Shift+Space'],
  ['child-enter','Enter'],['child-shift-arrow','Shift+ArrowDown'],
  ['child-shift-left','Shift+ArrowLeft'],['child-ctrl-arrow','Control+ArrowDown'],
  ['child-ctrl-home','Control+Home'],['child-ctrl-end','Control+End'],
  ['child-ctrl-shift-home','Control+Shift+Home'],['child-page','PageDown'],
  ['child-shift-page','Shift+PageDown'],
];

let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
  const reports=[];
  for(const style of ['nova','vega'])for(const mode of ['light','dark']){
    const page=await browser.newPage({viewport:{width:540,height:320}});
    for(const [operation,key,following] of cases){
      const rtl=operation==='horizontal'||operation==='child-shift-left';
      const fixture=operation==='child-shift-left'?'partial-rtl':rtl?'fractional-center-rtl':'covers-viewport';
      const url=new URL(`scroll-area-focus.html?style=${style}&mode=${mode}&case=${fixture}`,server.resolvedUrls.local[0]);
      await page.goto(url.href);
      const viewport=page.getByTestId('outer').locator('[data-slot=scroll-area-viewport]');
      const child=operation.startsWith('child');
      await (child?page.getByTestId('target'):viewport).focus();
      await viewport.evaluate(async (view,{rtl,child})=>{
        view.scrollTo(rtl?-50:50,100);
        await document.fonts.ready;
        await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
        const target=view.querySelector('[data-testid=target]');
        let activations=0;
        target.addEventListener('click',()=>activations++);
        const log={samples:[[0,[view.scrollLeft,view.scrollTop]]],retarget:null};
        window.keyCapture=new Promise(resolve=>{
          view.ownerDocument.addEventListener('keydown',function start(event){
            if(['Shift','Control'].includes(event.key))return;
            view.ownerDocument.removeEventListener('keydown',start,true);
            const begin=performance.now();
            view.ownerDocument.addEventListener('keydown',()=>{
              log.retarget=[Math.round(performance.now()-begin),[view.scrollLeft,view.scrollTop]];
            },{once:true,capture:true});
            function frame(){
              const elapsed=Math.round(performance.now()-begin);
              const [x,y]=log.samples.at(-1)[1];
              if(x!==view.scrollLeft||y!==view.scrollTop)log.samples.push([elapsed,[view.scrollLeft,view.scrollTop]]);
              if(elapsed<315)requestAnimationFrame(frame);
              else resolve({...log,initial:log.samples[0][1],settled:[view.scrollLeft,view.scrollTop],
                focus_held:view.ownerDocument.activeElement===(child?target:view),activations});
            }
            requestAnimationFrame(frame);
          },true);
        });
      },{rtl,child});
      await page.keyboard.press(key);
      if(following){
        await page.waitForTimeout(55);
        await page.keyboard.press(following);
      }
      const receipt=await page.evaluate(()=>window.keyCapture);
      const frame=`artifacts/browser-scroll-area-${style}-${mode}-keyboard-${operation}.png`;
      await page.screenshot({path:path.join(repo,frame)});
      reports.push({style,mode,operation,...receipt,frame});
    }
    await page.close();
  }
  const focusFixture=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/scroll-area-focus-browser.json'),'utf8'));
  const inputs=[...Object.keys(focusFixture.sources),'reference/capture-scroll-area-keyboard.mjs'];
  const sources=Object.fromEntries(await Promise.all(inputs.map(async file=>[
    file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex'),
  ])));
  await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-keyboard-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
  console.log(`${reports.length} official Scroll Area keyboard timelines`);
}finally{
  await browser?.close();
  await server.close();
}
