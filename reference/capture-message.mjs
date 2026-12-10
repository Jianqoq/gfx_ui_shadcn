import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const repo=path.resolve(import.meta.dirname,'..'),root=import.meta.dirname;
const inputs=JSON.parse(await fs.readFile(path.join(root,'message-cases.json'),'utf8'));
const hash=async file=>createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex');
const server=await createServer({
 root,configFile:path.join(root,'vite.config.mjs'),
 cacheDir:path.join(repo,'artifacts','.vite-message'),
 optimizeDeps:{entries:['message.html'],include:['@base-ui/react/merge-props','@base-ui/react/use-render']},
 server:{port:4199,strictPort:true}
});
let browser;
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 await fs.mkdir(path.join(repo,'artifacts'),{recursive:true});let reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark']){
  const page=await browser.newPage({viewport:{width:900,height:560},reducedMotion:'reduce'});const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4199/message.html?style=${style}&mode=${mode}`);await page.waitForFunction(()=>typeof window.messageCommand==='function');
  const phases=[];
  for(const input of inputs){
   await page.evaluate(name=>window.messageCommand(name),input.name);
   await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});
   const snapshot=await page.evaluate(()=>({state:document.querySelector('[data-testid=state]').textContent,boxes:[...document.querySelectorAll('[data-testid]')].filter(e=>e.dataset.testid!=='state'&&e.getClientRects().length>0).map(e=>{const b=e.getBoundingClientRect(),s=getComputedStyle(e);return {name:e.dataset.testid,x:b.x,y:b.y,width:b.width,height:b.height,padding:[s.paddingTop,s.paddingRight,s.paddingBottom,s.paddingLeft],gap:s.gap,fontSize:s.fontSize,lineHeight:s.lineHeight,fontWeight:s.fontWeight,alignSelf:s.alignSelf,justifyContent:s.justifyContent,transform:s.transform,color:s.color};})}));
   const frame=`artifacts/browser-message-${style}-${mode}-${input.name}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({name:input.name,snapshot,frame,sha256:await hash(frame)});
  }
  if(errors.length)throw Error(errors.join('; '));reports.push({style,mode,phases});await page.close();console.log(`${style}/${mode}: ${phases.length} phases`);
 }
 const paths=['upstream/base/message.tsx','upstream/base/bubble.tsx','upstream/styles/nova.css','upstream/styles/vega.css','upstream/themes.ts','reference/generate.mjs','reference/message.html','reference/message.tsx','reference/message-cases.json','reference/capture-message.mjs','reference/document-theme.ts','reference/vite.config.mjs','reference/package-lock.json','reference/generated/reference.css','reference/generated/nova/message.tsx','reference/generated/vega/message.tsx','assets/Inter.ttf'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,await hash(p)])));
 const result={browser:await browser.version(),sources,reports};
 const evidence=(value,depth=0)=>{
  const pad='  '.repeat(depth),scalar=v=>v===null||typeof v!=='object';
  if(scalar(value))return JSON.stringify(value);
  if(Array.isArray(value))return value.length?'[\n'+value.map(v=>pad+'  '+evidence(v,depth+1)).join(',\n')+'\n'+pad+']':'[]';
  const entries=Object.entries(value);
  if(entries.every(([,v])=>scalar(v)||(Array.isArray(v)&&v.every(scalar))))return JSON.stringify(value);
  return '{\n'+entries.map(([k,v])=>pad+'  '+JSON.stringify(k)+': '+evidence(v,depth+1)).join(',\n')+'\n'+pad+'}';
 };
 const json=evidence(result);
 await fs.writeFile(path.join(repo,'tests/fixtures/message-browser.json'),json+'\n');console.log('4 actual Source windows captured');
}finally{await browser?.close();await server.close();}
