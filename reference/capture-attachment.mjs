import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const repo=path.resolve(import.meta.dirname,'..'),root=import.meta.dirname;
// Keep each measured box on one line; retain the complete evidence without an 80k-line diff.
function evidenceJson(value,depth=0){
 const pad='  '.repeat(depth),scalar=v=>v===null||typeof v!=='object';
 if(scalar(value))return JSON.stringify(value);
 if(Array.isArray(value))return value.length?'[\n'+value.map(v=>pad+'  '+evidenceJson(v,depth+1)).join(',\n')+'\n'+pad+']':'[]';
 const entries=Object.entries(value);
 if(entries.every(([,v])=>scalar(v)||(Array.isArray(v)&&v.every(scalar))))return JSON.stringify(value);
 return '{\n'+entries.map(([k,v])=>pad+'  '+JSON.stringify(k)+': '+evidenceJson(v,depth+1)).join(',\n')+'\n'+pad+'}';
}

const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4199,strictPort:true}});let browser;
async function settle(p){await p.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});}
async function read(p){return p.evaluate(()=>({boxes:[...document.querySelectorAll('[data-testid]')].filter(e=>e.dataset.testid!=='state').map(e=>{let b=e.getBoundingClientRect(),s=getComputedStyle(e);return {name:e.dataset.testid,x:b.x,y:b.y,width:b.width,height:b.height,padding:[s.paddingTop,s.paddingRight,s.paddingBottom,s.paddingLeft],gap:s.gap,fontSize:s.fontSize,lineHeight:s.lineHeight,fontWeight:s.fontWeight,borderRadius:s.borderRadius,borderStyle:s.borderStyle,borderColor:s.borderColor,color:s.color,background:s.backgroundColor,opacity:s.opacity,position:s.position,zIndex:s.zIndex,overflowX:s.overflowX,scrollSnapType:s.scrollSnapType,mask:s.maskImage,animation:s.animationName};}),state:JSON.parse(document.querySelector('[data-testid=state]').textContent)}));}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});let reports=[];
 await fs.mkdir(path.join(repo,'artifacts'),{recursive:true});
 for(let style of ['nova','vega'])for(let mode of ['light','dark']){
  let page=await browser.newPage({viewport:{width:900,height:900},reducedMotion:'reduce'}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4199/attachment.html?style=${style}&mode=${mode}`);await page.waitForFunction(()=>typeof window.attachmentCommand==='function');await settle(page);
  let phases=[],stateFrames={};for(let state of ['done','idle','uploading','processing','error']){
   await page.evaluate(s=>window.attachmentCommand(`state:${s}`),state);await settle(page);
   if(state==='idle'){
    await page.mouse.move(890,890);await page.waitForTimeout(250);
    const frame=`artifacts/browser-attachment-idle-${style}-${mode}.png`;await page.screenshot({path:path.join(repo,frame)});
    stateFrames.idle={frame,sha256:createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex')};
   }
   phases.push({name:state,snapshot:await read(page)});
  }
  await page.evaluate(()=>window.attachmentCommand('state:done'));await settle(page);
  await page.getByTestId('h-default-action').click();await page.getByTestId('h-default-trigger').click();await page.getByTestId('h-default-trigger').focus();await page.keyboard.press('Space');await settle(page);
  phases.push({name:'activated',snapshot:await read(page)});
  await page.evaluate(()=>window.attachmentCommand('disabled'));await settle(page);for(const id of ['h-default-action','h-default-trigger']){const b=await page.getByTestId(id).boundingBox();await page.mouse.click(b.x+b.width/2,b.y+b.height/2);}await settle(page);phases.push({name:'disabled',snapshot:await read(page)});
  await page.evaluate(()=>window.attachmentCommand('reset'));await page.evaluate(()=>window.attachmentCommand('resize'));await settle(page);phases.push({name:'resize',snapshot:await read(page)});
  await page.mouse.move(890,890);await page.waitForTimeout(250);let frame=`artifacts/browser-attachment-${style}-${mode}.png`;await page.screenshot({path:path.join(repo,frame)});
  if(errors.length)throw Error(errors.join('; '));reports.push({style,mode,phases,stateFrames,frame,frameSha256:createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex')});await page.close();console.log(`${style}/${mode}: ${phases.length} phases`);
 }
 let paths=['upstream/base/attachment.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','upstream/themes.ts','reference/generate.mjs','reference/attachment.html','reference/attachment.tsx','reference/capture-attachment.mjs','reference/document-theme.ts','reference/package-lock.json','reference/generated/reference.css','reference/generated/nova/attachment.tsx','reference/generated/vega/attachment.tsx','upstream/build/create-style-map.ts','upstream/build/transform-style-map.ts','upstream/build/base-registry.ts','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf'];
 let sources=Object.fromEntries(await Promise.all(paths.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/attachment-browser.json'),evidenceJson({browser:await browser.version(),sources,reports})+'\n');console.log(`${reports.length} source windows captured`);
}finally{await browser?.close();await server.close();}
