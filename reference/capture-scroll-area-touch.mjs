import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root=import.meta.dirname;
const repo=path.resolve(root,'..');
const casesFile='tests/fixtures/scroll-area-touch-cases.json';
const cases=JSON.parse(await fs.readFile(path.join(repo,casesFile),'utf8'));
const server=await createServer({
  root,configFile:path.join(root,'vite.config.mjs'),cacheDir:path.join(repo,'artifacts/.vite-scroll-area-touch'),
  server:{watch:null,ws:false},
  optimizeDeps:{entries:['scroll-area-focus.html'],include:['@base-ui/react/scroll-area','@base-ui/react/direction-provider']},
});

let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
  const reports=[];
  for(const style of ['nova','vega'])for(const mode of ['light','dark']){
    const page=await browser.newPage({viewport:{width:540,height:320},hasTouch:true});
    const cdp=await page.context().newCDPSession(page);
    for(const scenario of cases){
      const url=new URL(`scroll-area-focus.html?style=${style}&mode=${mode}&case=${scenario.fixture}`,server.resolvedUrls.local[0]);
      await page.goto(url.href);
      await page.getByTestId('outer').waitFor();
      const origin=await page.evaluate(async scenario=>{
        const viewport=name=>document.querySelector(`[data-testid=${name}] > [data-slot=scroll-area-viewport]`);
        const outer=viewport('outer'),inner=viewport('inner');
        outer.scrollTo(scenario.fixture.endsWith('rtl')?-scenario.outer[0]:scenario.outer[0],scenario.outer[1]);
        if(scenario.inner)inner.scrollTo(...scenario.inner);
        await document.fonts.ready;
        await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
        const offset=view=>view?[view.scrollLeft,view.scrollTop]:null;
        let activations=0;
        document.querySelector('[data-testid=target]').addEventListener('click',()=>activations++);
        const events=[];
        for(const type of ['pointerdown','pointercancel','pointerup']){
          (inner??outer).addEventListener(type,event=>events.push([type,event.target.dataset.testid??event.target.dataset.slot??event.target.tagName]),{passive:true});
        }
        window.touchCapture=()=>({outer:offset(outer),inner:offset(inner),activations,events});
        const bounds=(inner??outer).getBoundingClientRect();
        return [bounds.x+scenario.origin[0],bounds.y+scenario.origin[1]];
      },scenario);
      const initial=await page.evaluate(()=>window.touchCapture());
      for(const [index,[x,y]] of scenario.path.entries()){
        await cdp.send('Input.dispatchTouchEvent',{
          type:index===0?'touchStart':'touchMove',touchPoints:[{id:7,x:origin[0]+x,y:origin[1]+y}],
        });
        await page.waitForTimeout(scenario.path.length===1?45:55);
      }
      if(scenario.path.length>1)await page.waitForTimeout(165);
      const held=await page.evaluate(()=>window.touchCapture());
      await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
      await page.waitForTimeout(300);
      const settled=await page.evaluate(()=>window.touchCapture());
      const frame=`artifacts/browser-scroll-area-${style}-${mode}-touch-${scenario.id}.png`;
      await page.screenshot({path:path.join(repo,frame)});
      reports.push({style,mode,id:scenario.id,initial,held,settled,frame});
    }
    await page.close();
  }
  const focus=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/scroll-area-focus-browser.json'),'utf8'));
  const inputs=[...Object.keys(focus.sources),casesFile,'reference/capture-scroll-area-touch.mjs'];
  const sources=Object.fromEntries(await Promise.all(inputs.map(async file=>[
    file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex'),
  ])));
  await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-touch-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
  console.log(`${reports.length} official Scroll Area touch paths`);
} finally {
  await browser?.close();
  await server.close();
}
