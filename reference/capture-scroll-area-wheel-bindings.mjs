import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root=import.meta.dirname;
const repo=path.resolve(root,'..');
const casesPath='tests/fixtures/scroll-area-wheel-binding-cases.json';
const cases=JSON.parse(await fs.readFile(path.join(repo,casesPath),'utf8'));
const server=await createServer({
 root,configFile:path.join(root,'vite.config.mjs'),
 cacheDir:path.join(repo,'artifacts','.vite-scroll-area-wheel-bindings'),
 server:{watch:null,ws:false},
 optimizeDeps:{entries:['scroll-area-wheel-bindings.html'],include:['@base-ui/react/scroll-area']},
});

async function settle(page){
 await page.evaluate(async()=>{
  await document.fonts.ready;
  await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
 });
 await page.waitForTimeout(120);
}

async function capture(browser,style,mode,axis,mount){
 const horizontal=axis==='horizontal';
 const scene='wheel-bindings-'+axis+'-'+mount;
 const page=await browser.newPage({viewport:{width:540,height:320}});
 try {
  const url=new URL('scroll-area-wheel-bindings.html',server.resolvedUrls.local[0]);
  url.search=new URLSearchParams({style,mode,axis,mount});
  await page.goto(url.href);
  const region=page.getByTestId('area');
  const base=horizontal?page.getByTestId('base'):region.locator('[data-slot=scroll-area-scrollbar][data-orientation=vertical]:not([data-testid])');
  const extra=page.getByTestId('extra');
  const viewport=region.locator('[data-slot=scroll-area-viewport]');
  await base.waitFor({state:'visible'});
  await settle(page);
  const phases=[];
  for(const {op,rail,kind} of cases[mount]){
   if(!rail){
    await page.getByTestId('toggle').click();
   }else{
    await page.getByTestId(kind==='near-end'||kind==='at-end'?kind:'reset').click();
    await settle(page);
    const rect=await (rail==='base'?base:extra).boundingBox();
    if(!rect)throw new Error('Missing mounted track '+rail+' in '+scene);
    await page.mouse.move(
     Math.floor(rect.x+rect.width*(horizontal?.72:.5)),
     Math.floor(rect.y+rect.height*(horizontal?.5:.72)),
    );
    if(kind==='control')await page.keyboard.down('Control');
    const wheelHorizontal=kind==='cross'?!horizontal:horizontal;
    await page.mouse.wheel(wheelHorizontal?40:0,wheelHorizontal?0:40);
    if(kind==='control')await page.keyboard.up('Control');
   }
   await settle(page);
   const offset=await viewport.evaluate(v=>[v.scrollLeft,v.scrollTop]);
   const frame='artifacts/browser-scroll-area-'+style+'-'+mode+'-'+scene+'-'+op+'.png';
   await page.screenshot({path:path.join(repo,frame)});
   phases.push({op,frame,state:{offset,extraMounted:await extra.count()===1}});
  }
  return {style,mode,scene,phases};
 }finally{await page.close();}
}

let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const axis of ['vertical','horizontal'])for(const mount of Object.keys(cases)){
  const report=await capture(browser,style,mode,axis,mount);
  reports.push(report);
  console.log(style,mode,report.scene,JSON.stringify(report.phases.map(({op,state})=>[op,state.offset])));
 }
 const inputs=[casesPath,'upstream/base/scroll-area.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-wheel-bindings.tsx','reference/scroll-area-wheel-bindings.html','reference/capture-scroll-area-wheel-bindings.mjs','reference/generate-scroll-area.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts','reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf'];
 const parts=['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'];
 inputs.push(...parts.map(part=>'reference/node_modules/@base-ui/react/scroll-area/'+part),'reference/node_modules/@base-ui/utils/addEventListener.mjs');
 const sources=Object.fromEntries(await Promise.all(inputs.map(async input=>[input,createHash('sha256').update(await fs.readFile(path.join(repo,input))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-wheel-bindings-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
}finally{
 await browser?.close();
 await server.close();
}
