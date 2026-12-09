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
 cacheDir:path.join(repo,'artifacts','.vite-scroll-area-scales'),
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

async function capture(browser,style,mode,axis,percent){
 const horizontal=axis==='horizontal';
 const scene='dpi-'+percent+'-'+axis;
 const scale=percent/100;
 const page=await browser.newPage({viewport:{width:540,height:320},deviceScaleFactor:scale});
 try {
  const url=new URL('scroll-area-duplicate.html',server.resolvedUrls.local[0]);
  url.search=new URLSearchParams({style,mode,axis});
  await page.goto(url.href);
  if(await page.evaluate(()=>devicePixelRatio)!==scale)throw new Error('Chromium viewport has unexpected device scale');
  const region=page.getByTestId('area');
  const bars={
   base:horizontal?page.getByTestId('base'):region.locator('[data-slot=scroll-area-scrollbar][data-orientation=vertical]:not([data-testid])'),
   extra:page.getByTestId('extra'),
  };
  const viewport=region.locator('[data-slot=scroll-area-viewport]');
  await bars.base.waitFor({state:'visible'});
  await bars.extra.waitFor({state:'visible'});
  await settle(page);
  await page.evaluate(()=>{
   document.addEventListener('wheel',event=>{
    window.scrollAreaWheelInput=[event.deltaX,event.deltaY];
   },{capture:true,passive:true});
  });
  const phases=[];
  const snapshot=async (op,wheelInput)=>{
   await settle(page);
   const offset=await viewport.evaluate(v=>[v.scrollLeft,v.scrollTop]);
   const thumbs=await Promise.all(Object.values(bars).map(bar=>bar.locator('[data-slot=scroll-area-thumb]').evaluate((el,horizontal)=>{
    const rect=el.getBoundingClientRect();
    return horizontal?[rect.width,rect.x]:[rect.height,rect.y];
   },horizontal)));
   const frame='artifacts/browser-scroll-area-'+style+'-'+mode+'-'+scene+'-'+op+'.png';
   const png=await page.screenshot({path:path.join(repo,frame)});
   const physical=[png.readUInt32BE(16),png.readUInt32BE(20)];
   if(physical[0]!==540*scale||physical[1]!==320*scale)throw new Error('Chromium screenshot has unexpected backing extent');
   phases.push({op,frame,state:{scale,physical,offset,lengths:thumbs.map(([length])=>length),starts:thumbs.map(([,start])=>start),...(wheelInput&&{wheelInput})}});
  };
  await snapshot('initial');
  for(const [name,bar] of Object.entries(bars)){
   const actions=name==='extra'?['wheel','wheel-fractional','track','track-drag','thumb']:['wheel','track','track-drag','thumb'];
   for(const op of actions){
    await page.getByTestId('reset').click();
    await settle(page);
    const reset=await viewport.evaluate(v=>[v.scrollLeft,v.scrollTop]);
    if(reset.some(Boolean))throw new Error('Scroll reset did not settle in '+scene);
    const origin=op==='thumb'?await bar.locator('[data-slot=scroll-area-thumb]').boundingBox():await bar.boundingBox();
    if(!origin)throw new Error('Missing active scroll surface '+name);
    const point=positioned(origin,horizontal,op==='thumb'?.5:.72);
    await page.mouse.move(...point);
    let wheelInput;
    if(op.startsWith('wheel')){
     // Chromium divides the injected wheel delta by device scale before dispatch.
     const injected=op==='wheel'?40*scale:40;
     await page.evaluate(()=>{window.scrollAreaWheelInput=null;});
     await page.mouse.wheel(horizontal?injected:0,horizontal?0:injected);
     await page.waitForFunction(()=>window.scrollAreaWheelInput!==null);
     wheelInput=await page.evaluate(()=>window.scrollAreaWheelInput);
     if(Math.abs(wheelInput[horizontal?0:1]-injected/scale)>.01||wheelInput[horizontal?1:0]!==0)throw new Error('Unexpected wheel input '+wheelInput);
    }else{
     await page.mouse.down();
     if(op==='track-drag'||op==='thumb')await page.mouse.move(point[0]+(horizontal?18:0),point[1]+(horizontal?0:18));
     await page.mouse.up();
    }
    await snapshot(name+'-'+op,wheelInput);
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
 for (const style of ['nova','vega']) for (const mode of ['light','dark']) for (const axis of ['vertical','horizontal']) for (const percent of [100,125,150,200]){
  const report=await capture(browser,style,mode,axis,percent);
  console.log(style,mode,report.scene,JSON.stringify(report.phases.map(({op,state})=>[op,state])));
  reports.push(report);
 }
 const inputs=['upstream/base/scroll-area.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-duplicate.tsx','reference/scroll-area-duplicate.html','reference/capture-scroll-area-scales.mjs','reference/generate-scroll-area.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts','reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf'];
 const parts=['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'];
 inputs.push(...parts.map(part=>'reference/node_modules/@base-ui/react/scroll-area/'+part));
 const sources=Object.fromEntries(await Promise.all(inputs.map(async input=>[input,createHash('sha256').update(await fs.readFile(path.join(repo,input))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-scales-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
}finally{
 await browser?.close();
 await server.close();
}
