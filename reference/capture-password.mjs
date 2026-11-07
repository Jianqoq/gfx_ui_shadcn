// Actual official Input behavior; clipboard contents are never read or replaced.
import fs from 'node:fs/promises';
import path from 'node:path';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate.mjs';

const repo=path.resolve(import.meta.dirname,'..');
const opticalNone=process.argv.includes('--optical-none'),suffix=opticalNone?'-optical-none':'';
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/password-cases.json'),'utf8'));
const inputs=[
 'upstream/base/input.tsx','upstream/styles/nova.css','upstream/styles/vega.css',
 'assets/Inter.ttf','upstream/reference-globals.css','upstream/themes.ts',
 'upstream/build/shadcn-tailwind-4.23.0.css','reference/generated/reference.css',
 'reference/generated/nova/input.tsx','reference/generated/vega/input.tsx','reference/generated/components/input.tsx',
 'reference/password.html','reference/password.tsx','reference/capture-password.mjs',
 'tests/fixtures/password-cases.json','reference/generate.mjs','reference/registry-base.mjs',
 'reference/package.json','reference/package-lock.json','reference/vite.config.mjs',
 'reference/node_modules/@base-ui/react/input/Input.mjs','reference/node_modules/@base-ui/react/field/control/FieldControl.mjs',
];
const sources=Object.fromEntries(await Promise.all(inputs.map(async name=>[
 name,createHash('sha256').update(await fs.readFile(path.join(repo,name))).digest('hex')
])));
const server=await createServer({root:import.meta.dirname,configFile:path.join(import.meta.dirname,'vite.config.mjs'),
 cacheDir:path.join(repo,'artifacts/.vite-password'),server:{port:4257,strictPort:true},
 optimizeDeps:{entries:[path.join(import.meta.dirname,'password.html')]}});
async function settle(page){
 await page.evaluate(async()=>{await document.fonts.ready;await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));});
}
async function read(page,cdp){
 const data=await page.evaluate(()=>{
  const input=document.querySelector('[data-testid=password]'),rect=input.getBoundingClientRect(),css=getComputedStyle(input);
  return {...window.__passwordState(),type:input.type,dom_value:input.value,selection:[input.selectionStart,input.selectionEnd,input.selectionDirection],
   disabled:input.disabled,read_only:input.readOnly,focused:document.activeElement===input,
   entries:[...new FormData(document.querySelector('form'))],
   copy_enabled:document.queryCommandEnabled('copy'),cut_enabled:document.queryCommandEnabled('cut'),
   scroll_left:input.scrollLeft,scroll_width:input.scrollWidth,
   box:{x:rect.x,y:rect.y,width:rect.width,height:rect.height},
   font:{family:css.fontFamily,size:css.fontSize,weight:css.fontWeight,line_height:css.lineHeight,text_security:css.webkitTextSecurity,optical_sizing:css.fontOpticalSizing},
   retained:input===window.__passwordOriginal};
 });
 const root=await cdp.send('DOM.getDocument');
 const {nodeId}=await cdp.send('DOM.querySelector',{nodeId:root.root.nodeId,selector:'[data-testid=password]'});
 const {nodes}=await cdp.send('Accessibility.getPartialAXTree',{nodeId,fetchRelatives:false});
 data.ax=nodes.map(node=>({role:node.role?.value,name:node.name?.value,value:node.value?.value,properties:node.properties,ignored:node.ignored}));
 return data;
}
let browser;
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:600,height:240},deviceScaleFactor:1,locale:'en-US'});
 const cdp=await page.context().newCDPSession(page),reports=[];
 await fs.mkdir(path.join(repo,'docs/screenshots/password-browser'+suffix),{recursive:true});
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  await page.goto(`http://127.0.0.1:4257/password.html?style=${style}&mode=${mode}&case=${spec.name}`);
  await page.waitForFunction(()=>typeof window.__passwordAction==='function');
  // This is a separately labelled authored host condition, never a change to official Input.
  if(opticalNone)await page.locator('main').evaluate(node=>node.style.fontOpticalSizing='none');
  await settle(page);
  const picture=`docs/screenshots/password-browser${suffix}/${style}-${mode}-${spec.name}.png`;
  await page.screenshot({path:path.join(repo,picture)});
  await page.evaluate(()=>{
   const input=document.querySelector('[data-testid=password]');window.__passwordOriginal=input;
   if(!input.disabled){input.focus();input.setSelectionRange(0,0);}
  });
  const phases=[{op:'initial',state:await read(page,cdp)}],arrows=[];
  if(!spec.disabled){
   for(let index=0;index<Math.min(spec.value.length+2,20);index++){
    await page.keyboard.press('ArrowRight');arrows.push((await read(page,cdp)).selection);
   }
   await page.keyboard.press('Home');await page.keyboard.press('Control+ArrowRight');
   phases.push({op:'word-right',state:await read(page,cdp)});
  }
  await page.evaluate(()=>window.__passwordAction('toggle'));await settle(page);
  phases.push({op:'revealed',state:await read(page,cdp)});
  if(spec.readOnly){
   await page.keyboard.press('Home');await page.keyboard.press('ArrowRight');
   phases.push({op:'revealed-navigation',state:await read(page,cdp)});
  }
  await page.evaluate(()=>window.__passwordAction('toggle'));await settle(page);
  phases.push({op:'concealed',state:await read(page,cdp)});
  if(!spec.disabled){
   await page.keyboard.press('Control+a');
   phases.push({op:'select-all',state:await read(page,cdp)});
   await page.keyboard.press('End');await page.keyboard.press('Backspace');
   phases.push({op:'backspace',state:await read(page,cdp)});
   await page.keyboard.press('Backspace');
   phases.push({op:'backspace-again',state:await read(page,cdp)});
   await page.keyboard.press('Control+z');
   phases.push({op:'undo',state:await read(page,cdp)});
   await page.keyboard.press('Control+z');
   phases.push({op:'undo-again',state:await read(page,cdp)});
  }
  for(const phase of phases)assert.ok(phase.state.retained,'type change remounted Input');
  const hits=[];
  if(style==='nova'&&mode==='light'&&['ascii','astral','combining','family','flag','hebrew','arabic'].includes(spec.name)){
   const area=await page.evaluate(()=>{const input=document.querySelector('[data-testid=password]'),rect=input.getBoundingClientRect(),css=getComputedStyle(input);
    return {x:rect.left+parseFloat(css.borderLeftWidth)+parseFloat(css.paddingLeft),y:rect.top+rect.height/2};});
   for(let offset=0;offset<=Math.min(16,spec.value.length+2)*6;offset+=2){
    await page.keyboard.press('Home');await page.mouse.click(area.x+offset,area.y,{clickCount:1});
    hits.push({x:area.x+offset,y:area.y,selection:(await read(page,cdp)).selection});
   }
  }
  reports.push({style,mode,name:spec.name,arrows,phases,hits,picture,picture_sha256:createHash('sha256').update(await fs.readFile(path.join(repo,picture))).digest('hex')});
  if(style==='nova'&&mode==='light')console.log(spec.name+': '+JSON.stringify({arrows,ax:phases[0].state.ax,word:phases.find(x=>x.op==='word-right')?.state.selection}));
 }
 await fs.writeFile(path.join(repo,`tests/fixtures/password-browser${suffix}.json`),JSON.stringify({
  browser:await browser.version(),condition:opticalNone?'optical-none':'default-auto',source_only:true,scope:'Unmodified official password/text Input, native keyboard selection/editing, type switches, form entries and AX. No clipboard mutation or native implementation parity claimed.',sources,reports
 },null,2)+'\n');
 console.log(reports.length+' official password Input scenes');
}finally{await browser?.close();await server.close();}
