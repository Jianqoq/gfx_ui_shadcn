import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const repo=path.resolve(import.meta.dirname,'..'),root=import.meta.dirname;
const hash=async file=>createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex');
const server=await createServer({root,configFile:path.join(root,'message-scroller.vite.config.mjs'),server:{port:4199,strictPort:true}});let browser;
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 await fs.mkdir(path.join(repo,'artifacts'),{recursive:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark']){
  const page=await browser.newPage({viewport:{width:900,height:650},reducedMotion:'reduce'}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4199/message-scroller.html?style=${style}&mode=${mode}`);await page.waitForFunction(()=>typeof window.scrollerCommand==='function');
  const phases=[];
  const settle=async()=>{await page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<8;i++)await new Promise(r=>requestAnimationFrame(r));});await page.waitForTimeout(450);};
  async function record(name){
   await settle();
   const snapshot=await page.evaluate(()=>{
    const viewport=document.querySelector('[data-testid=viewport]'),spacer=document.querySelector('[data-message-scroller-spacer]');
    const box=e=>{const b=e.getBoundingClientRect(),s=getComputedStyle(e);return {name:e.dataset.testid??'spacer',x:b.x,y:b.y,width:b.width,height:b.height,display:s.display,visibility:s.visibility,opacity:s.opacity,inert:e.inert,tabIndex:e.tabIndex,role:e.getAttribute('role'),active:e.getAttribute('data-active')};};
    return {...window.scrollerState,result:window.scrollerResult??null,scrollTop:viewport.scrollTop,scrollHeight:viewport.scrollHeight,clientHeight:viewport.clientHeight,clientWidth:viewport.clientWidth,gutter:viewport.offsetWidth-viewport.clientWidth,boxes:[...document.querySelectorAll('[data-testid]')].map(box),spacer:{hidden:spacer.hidden,styleHeight:spacer.style.height,marginTop:spacer.style.marginTop,...box(spacer)}};
   });
   const frame=`artifacts/browser-message-scroller-${style}-${mode}-${name}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({name,snapshot,frame,sha256:await hash(frame)});
  }
  await record('default');
  for(const [name,command] of [['start','start'],['middle','middle'],['nearest','nearest'],['prepend','prepend'],['end','end'],['append-no-follow','append'],['reset-follow','reset-follow'],['grow-follow','grow'],['append-anchor','append-anchor']]){await page.evaluate(c=>window.scrollerCommand(c),command);await record(name);}
  await page.locator('[data-testid=viewport]').hover();await page.mouse.wheel(0,-120);await record('wheel-away');
  for(const [name,command] of [['append-away','append'],['resize','resize'],['to-start','start'],['unknown','unknown'],['last-anchor','reset-anchor'],['empty','reset-empty'],['append-first','append']]){await page.evaluate(c=>window.scrollerCommand(c),command);await record(name);}
  const session=await page.context().newCDPSession(page);
  const ax=await session.send('Accessibility.getFullAXTree');
  const log=ax.nodes.find(n=>String(n.role?.value).toLowerCase()==='log');
  if(!log)throw Error('The actual Source did not expose its message log');
  const semantics={role:log.role.value,name:log.name?.value??'',properties:Object.fromEntries((log.properties??[]).map(p=>[p.name,p.value.value]))};
  await session.detach();
  if(errors.length)throw Error(errors.join('; '));reports.push({style,mode,phases,semantics});await page.close();console.log(`${style}/${mode}: ${phases.length} states`);
 }
 const inputs=['reference/message-scroller.vite.config.mjs','reference/vite.config.mjs','reference/message-scroller.html','reference/message-scroller.tsx','reference/capture-message-scroller.mjs','reference/generated/reference.css','assets/Inter.ttf','upstream/base/message-scroller.tsx','upstream/styles/nova.css','upstream/styles/vega.css','upstream/shadcn-react-0.3.1/manifest.json'];
 const sources=Object.fromEntries(await Promise.all(inputs.map(async p=>[p,await hash(p)])));
 const result={browser:await browser.version(),sources,reports};
 const format=(v,depth=0)=>{const pad='  '.repeat(depth),scalar=x=>x===null||typeof x!=='object';if(scalar(v))return JSON.stringify(v);if(Array.isArray(v))return v.length?'[\n'+v.map(x=>pad+'  '+format(x,depth+1)).join(',\n')+'\n'+pad+']':'[]';const es=Object.entries(v);if(es.every(([,x])=>scalar(x)))return JSON.stringify(v);return '{\n'+es.map(([k,x])=>pad+'  '+JSON.stringify(k)+': '+format(x,depth+1)).join(',\n')+'\n'+pad+'}';};
 await fs.writeFile(path.join(repo,'tests/fixtures/message-scroller-browser.json'),format(result)+'\n');
}finally{await browser?.close();await server.close();}
