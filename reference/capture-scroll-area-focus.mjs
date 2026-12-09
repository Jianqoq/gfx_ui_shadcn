import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root=import.meta.dirname;
const repo=path.resolve(root,'..');
const casesPath='tests/fixtures/scroll-area-focus-cases.json';
const cases=JSON.parse(await fs.readFile(path.join(repo,casesPath),'utf8'));
const server=await createServer({
 root,configFile:path.join(root,'vite.config.mjs'),
 cacheDir:path.join(repo,'artifacts','.vite-scroll-area-focus'),
 server:{watch:null,ws:false},
 optimizeDeps:{entries:['scroll-area-focus.html'],include:['@base-ui/react/scroll-area','@base-ui/react/direction-provider']},
});

async function state(page){
 return page.evaluate(()=>{
  const target=document.querySelector('[data-testid=target]');
  const box=target.getBoundingClientRect();
  const offset=name=>{
   const area=document.querySelector(`[data-testid=${name}]`);
   const view=area?.querySelector('[data-slot=scroll-area-viewport]');
   return view?[view.scrollLeft,view.scrollTop]:null;
  };
  return {focused:document.activeElement===target,target:[box.x,box.y,box.width,box.height],outer:offset('outer'),inner:offset('inner')};
 });
}

let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const fixture of cases){
  const scene=`focus-${fixture.name}`;
  const page=await browser.newPage({viewport:{width:540,height:320}});
  let navigations=0;
  page.on('framenavigated',frame=>{if(frame===page.mainFrame())navigations++;});
  const url=new URL(`scroll-area-focus.html?style=${style}&mode=${mode}&case=${fixture.name}`,server.resolvedUrls.local[0]);
  await page.goto(url.href);
  const setup=page.getByTestId('setup');
  await setup.waitFor();
  await page.evaluate(async()=>{
   await document.fonts.ready;
   await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
  });
  if(fixture.action!=='resize')await setup.click();
  const phases=[];
  const record=async(op)=>{
   await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
   const frame=`artifacts/browser-scroll-area-${style}-${mode}-${scene}-${op}.png`;
   await page.screenshot({path:path.join(repo,frame)});
   phases.push({op,frame,state:await state(page)});
  };
  await record('initial');
  const [startX,startY]=fixture.start??[0,0];
  const [actualX,actualY]=phases[0].state.outer;
  if(actualX!==(fixture.rtl?-startX:startX)||actualY!==startY){
   throw new Error(`Initial offset changed before focus in ${style} ${mode} ${scene}: ${actualX}, ${actualY}`);
  }
  const target=page.getByTestId('target');
  if(fixture.action==='resize'){
   await setup.click();
  }else if(fixture.action==='tab'){
   await page.getByTestId('outer').locator('[data-slot=scroll-area-viewport]').focus();
   await page.keyboard.press('Tab');
  }else if(fixture.action==='pointer'){
   const box=await target.boundingBox();
   await page.mouse.click(box.x+8,box.y+3);
  }else{
   await target.focus();
  }
  await record('focused');
  if(!phases.at(-1).state.focused)throw new Error(`Focus did not reach ${scene}`);
  await target.focus();
  await record('repeat');
  if(navigations!==1)throw new Error(`Unexpected navigation during ${scene}`);
  reports.push({style,mode,scene,phases});
  await page.close();
 }
 const paths=[casesPath,'upstream/base/scroll-area.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-focus.tsx','reference/scroll-area-focus.html','reference/capture-scroll-area-focus.mjs','reference/generate-scroll-area.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts','reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf',
  ...['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'].map(p=>'reference/node_modules/@base-ui/react/scroll-area/'+p),
  'reference/node_modules/@base-ui/react/direction-provider/DirectionProvider.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async relative=>[relative,createHash('sha256').update(await fs.readFile(path.join(repo,relative))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-focus-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official focus scenes / ${reports.reduce((count,r)=>count+r.phases.length,0)} states`);
}finally{
 await browser?.close();
 await server.close();
}
