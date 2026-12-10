import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root=import.meta.dirname;
const repo=path.resolve(root,'..');
const casesPath='tests/fixtures/scroll-area-hover-cases.json';
const cases=JSON.parse(await fs.readFile(path.join(repo,casesPath),'utf8'));
const server=await createServer({
 root,configFile:path.join(root,'vite.config.mjs'),
 cacheDir:path.join(repo,'artifacts','.vite-scroll-area-hover'),
 server:{watch:null,ws:false},
 optimizeDeps:{entries:['scroll-area-hover.html'],include:['@base-ui/react/scroll-area']},
});

let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const fixture of cases){
  const scene=`hover-${fixture.name}`;
  const page=await browser.newPage({viewport:{width:540,height:320}});
  let navigations=0;
  page.on('framenavigated',frame=>{if(frame===page.mainFrame())navigations++;});
  const url=new URL(`scroll-area-hover.html?style=${style}&mode=${mode}&case=${fixture.name}`,server.resolvedUrls.local[0]);
  await page.goto(url.href);
  await page.getByTestId('driver').evaluate(async driver=>{
   await document.fonts.ready;
   await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
   driver.focus({preventScroll:true});
   window.probeMoves=0;
   document.addEventListener('pointermove',()=>window.probeMoves++);
  });
  await page.mouse.move(...fixture.pointer);
  const initialMoves=await page.evaluate(()=>window.probeMoves);
  if(initialMoves!==1)throw new Error(`Expected one initial pointer move in ${scene}`);
  const phases=[];
  for(let step=0;step<fixture.steps.length;step++){
   if(step!==0)await page.keyboard.press('Enter');
   await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
   if(fixture.steps[step].press){
    await page.mouse.down();
    await page.mouse.up();
   }
   // Chromium delivers layout-driven boundary events on the updated hit test.
   await page.waitForTimeout(120);
   const state=await page.evaluate(initial=>{
    const rail=name=>document.querySelector(`[data-testid=${name}] > [data-slot=scroll-area-scrollbar]`);
    const inner=rail('inner');
    return {
     outerHover:rail('outer').hasAttribute('data-hovering'),
     innerHover:inner?.hasAttribute('data-hovering')??null,
     moves:window.probeMoves-initial,
    };
   },initialMoves);
   if(state.moves!==0)throw new Error(`The pointer moved unexpectedly in ${scene}`);
   const op=`step-${step}`;
   const frame=`artifacts/browser-scroll-area-${style}-${mode}-${scene}-${op}.png`;
   await page.screenshot({path:path.join(repo,frame)});
   phases.push({op,frame,state});
  }
  if(navigations!==1)throw new Error(`Unexpected navigation during ${scene}`);
  reports.push({style,mode,scene,phases});
  await page.close();
 }
 const paths=[casesPath,'upstream/base/scroll-area.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-hover.tsx','reference/scroll-area-hover.html','reference/capture-scroll-area-hover.mjs','reference/generate-scroll-area.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts','reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf',
  ...['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'].map(p=>'reference/node_modules/@base-ui/react/scroll-area/'+p)];
 const sources=Object.fromEntries(await Promise.all(paths.map(async relative=>[relative,createHash('sha256').update(await fs.readFile(path.join(repo,relative))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-hover-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official hover scenes / ${reports.reduce((count,r)=>count+r.phases.length,0)} states`);
}finally{
 await browser?.close();
 await server.close();
}
