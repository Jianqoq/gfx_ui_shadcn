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
 cacheDir:path.join(repo,'artifacts','.vite-scroll-area-duplicate'),
 server:{watch:null,ws:false},
 optimizeDeps:{entries:['scroll-area-duplicate.html'],include:['@base-ui/react/scroll-area']},
});

function positioned(box,horizontal,fraction){
 return horizontal
  ?[Math.floor(box.x+box.width*fraction),Math.floor(box.y+box.height/2)]
  :[Math.floor(box.x+box.width/2),Math.floor(box.y+box.height*fraction)];
}

async function settle(page){
 await page.evaluate(async()=>{
  await document.fonts.ready;
  await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
 });
 await page.waitForTimeout(110);
}

async function capture(browser,style,mode,axis){
 const horizontal=axis==='horizontal';
 const scene='duplicate-'+axis;
 const page=await browser.newPage({viewport:{width:540,height:320}});
 try {
  const url=new URL('scroll-area-duplicate.html',server.resolvedUrls.local[0]);
  url.search=new URLSearchParams({style,mode,axis});
  await page.goto(url.href);
  const region=page.getByTestId('area');
  const bars={
   base:horizontal?page.getByTestId('base'):region.locator('[data-slot=scroll-area-scrollbar][data-orientation=vertical]:not([data-testid])'),
   extra:page.getByTestId('extra'),
  };
  const viewport=region.locator('[data-slot=scroll-area-viewport]');
  await bars.base.waitFor({state:'visible'});
  await bars.extra.waitFor({state:'visible'});
  await settle(page);
  const phases=[];
  const snapshot=async op=>{
   await settle(page);
   const offset=await viewport.evaluate(v=>[v.scrollLeft,v.scrollTop]);
   const thumbs=await Promise.all(Object.values(bars).map(bar=>bar.locator('[data-slot=scroll-area-thumb]').evaluate((el,horizontal)=>{
    const rect=el.getBoundingClientRect();
    return horizontal?[rect.width,rect.x]:[rect.height,rect.y];
   },horizontal)));
   const frame='artifacts/browser-scroll-area-'+style+'-'+mode+'-'+scene+'-'+op+'.png';
   await page.screenshot({path:path.join(repo,frame)});
   phases.push({op,frame,state:{offset,lengths:thumbs.map(([length])=>length),starts:thumbs.map(([,start])=>start)}});
  };
  await snapshot('initial');
  for(const [name,bar] of Object.entries(bars)){
   for(const op of ['wheel','track','track-drag','thumb']){
    await page.getByTestId('reset').click();
    await settle(page);
    const reset=await viewport.evaluate(v=>[v.scrollLeft,v.scrollTop]);
    if(reset.some(Boolean))throw new Error('Scroll reset did not settle in '+scene);
    const origin=op==='thumb'?await bar.locator('[data-slot=scroll-area-thumb]').boundingBox():await bar.boundingBox();
    if(!origin)throw new Error('Missing active scroll surface '+name);
    const point=positioned(origin,horizontal,op==='thumb'?.5:.72);
    await page.mouse.move(...point);
    if(op==='wheel')await page.mouse.wheel(horizontal?40:0,horizontal?0:40);
    else{
     await page.mouse.down();
     if(op==='track-drag'||op==='thumb')await page.mouse.move(point[0]+(horizontal?18:0),point[1]+(horizontal?0:18));
     await page.mouse.up();
    }
    await snapshot(name+'-'+op);
   }
  }
  return {style,mode,scene,phases};
 } finally { await page.close(); }
}

let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for (const style of ['nova','vega']) for (const mode of ['light','dark']) for (const axis of ['vertical','horizontal']){
  const report=await capture(browser,style,mode,axis);
  console.log(style,mode,report.scene,JSON.stringify(report.phases.map(({op,state})=>[op,state])));
  reports.push(report);
 }
 const inputs=['upstream/base/scroll-area.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-duplicate.tsx','reference/scroll-area-duplicate.html','reference/capture-scroll-area-duplicate.mjs','reference/generate-scroll-area.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts','reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf'];
 const parts=['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'];
 inputs.push(...parts.map(part=>'reference/node_modules/@base-ui/react/scroll-area/'+part));
 const sources=Object.fromEntries(await Promise.all(inputs.map(async input=>[input,createHash('sha256').update(await fs.readFile(path.join(repo,input))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-duplicate-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
}finally{
 await browser?.close();
 await server.close();
}
