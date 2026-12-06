import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4198,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));});}
async function read(page){return page.evaluate(()=>{
 const boxes=[...document.querySelectorAll('[data-testid]')].filter(el=>!['state','details-link','summary-link','release-link'].includes(el.dataset.testid)).map(el=>{const b=el.getBoundingClientRect(),s=getComputedStyle(el);return {name:el.dataset.testid,tag:el.tagName.toLowerCase(),slot:el.dataset.slot??null,variant:el.dataset.variant??null,ariaHidden:el.getAttribute('aria-hidden'),x:b.x,y:b.y,width:b.width,height:b.height,display:s.display,flexGrow:s.flexGrow,flexShrink:s.flexShrink,fontSize:s.fontSize,lineHeight:s.lineHeight,fontWeight:s.fontWeight,color:s.color};});
 const lines=[...document.querySelectorAll('[data-slot=marker]')].map(el=>{const before=getComputedStyle(el,'::before'),after=getComputedStyle(el,'::after');return {name:el.dataset.testid,before:{content:before.content,width:before.width,height:before.height,marginRight:before.marginRight,color:before.backgroundColor},after:{content:after.content,width:after.width,height:after.height,marginLeft:after.marginLeft,color:after.backgroundColor}};});
 return {boxes,lines,state:JSON.parse(document.querySelector('[data-testid=state]').textContent)};
});}
try{
 await fs.mkdir(path.join(repo,'artifacts'),{recursive:true});
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark']){
  const page=await browser.newPage({viewport:{width:900,height:1140}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4198/marker.html?style=${style}&mode=${mode}`);await page.waitForFunction(()=>typeof window.updateMarker==='function');await settle(page);
  const phases=[];
  const liveRoot=await page.getByTestId('live').elementHandle();
  for(const [variant,direction] of [['separator','ltr'],['border','rtl'],['default','rtl'],['separator','rtl'],['separator','ltr']]){
   await page.evaluate(state=>window.updateMarker(state),[variant,direction]);
   await settle(page);
   const snapshot=await read(page);
   const icon=snapshot.boxes.find(box=>box.name==='live-icon');
   const content=snapshot.boxes.find(box=>box.name==='live-content');
   if ((icon.x>content.x)!==(direction==='rtl') || !(await liveRoot.evaluate(el=>el.isConnected))){
    throw Error('Marker direction or retained root changed unexpectedly');
   }
   phases.push({variant,direction,snapshot});
  }
  const anchors={};
  for(const id of ['anchor-root','anchor-placeholder','semantic-link']){
   const root=page.getByTestId(id);
   const read=()=>root.evaluate(el=>{
    const style=getComputedStyle(el);
    return {color:style.color,underline:style.textDecorationLine,offset:style.textUnderlineOffset};
   });
   const resting=await read();
   await root.hover();
   await settle(page);
   const hovered=await read();
   const decorated=id!=='semantic-link';
   if((hovered.underline==='underline')!==decorated || (hovered.color!==resting.color)!==decorated
      || (hovered.offset==='3px')!==decorated)throw Error('Unexpected anchor selector behavior '+id);
   const frame='artifacts/browser-marker-'+style+'-'+mode+'-'+id+'-hover.png';
   const bytes=await root.screenshot({path:path.join(repo,frame)});
   anchors[id]={resting,hovered,frame,sha256:createHash('sha256').update(bytes).digest('hex')};
   await page.mouse.move(880,1120);
  }
  const exposedImages=await page.getByRole('img',{name:'Decorative marker icon'}).count();
  const button=page.getByRole('button',{name:'Interactive marker',exact:true});
  await page.getByTestId('details-link').focus();await page.keyboard.press('Tab');
  if(!(await button.evaluate(el=>document.activeElement===el)))throw Error('Authored Marker root missing from Tab order');
  await page.keyboard.press('Space');
  await button.click();
  const tabLinks=[];
  for(const [role,name] of [['link','Open summary'],['button','Info'],['link','release notes']]){
   await page.keyboard.press('Tab');
   if(!(await page.getByRole(role,{name,exact:true}).evaluate(el=>document.activeElement===el))){
    throw Error('Unexpected inline control order after the authored Marker button');
   }
   if(role==='button')await page.keyboard.press('Space');
   tabLinks.push(name);
  }
  const anchor=page.getByRole('link',{name:'View files',exact:true});
  await page.keyboard.press('Tab');
  if(!(await anchor.evaluate(el=>document.activeElement===el)))throw Error('Tab did not enter the authored anchor');
  await page.keyboard.press('Space');
  await page.keyboard.press('Enter');
  await page.keyboard.press('Tab');
  if(!(await page.getByRole('link',{name:'Role label',exact:true}).evaluate(el=>document.activeElement===el))){
   throw Error('Tab did not skip the anchor placeholder');
  }
  const underlined=await page.evaluate(()=>['summary-link','release-link'].map(id=>
   getComputedStyle(document.querySelector('a[data-testid='+id+']')).textDecorationLine.includes('underline')
  ));
  if(underlined[0]!==true || underlined[1]!==false)throw Error('Unexpected standalone link rule');
  await settle(page);
  const activation=await page.getByTestId('state').evaluate(el=>JSON.parse(el.textContent));
  if(activation.presses!==2||activation.linkPresses!==1||activation.inlinePresses!==1||exposedImages!==0)throw Error(`Bad source semantics ${JSON.stringify({activation,exposedImages})}`);
  const nestedOverride=await page.evaluate(()=>{
   const outer=document.querySelector('[data-testid=outer]'),content=document.querySelector('[data-testid=nested-content]');
   outer.style.width='120px';content.style.width='300px';
   const read=()=>({width:content.getBoundingClientRect().width,shrink:getComputedStyle(content).flexShrink});
   const separator=read();outer.dataset.variant='default';const overridden=read();
   outer.dataset.variant='separator';
   const previousParent=content.parentElement;
   const portal=document.createElement('div');
   Object.assign(portal.style,{display:'flex',width:'120px'});
   outer.closest('main').append(portal);
   portal.append(content);
   const portaled=read();
   previousParent.append(content);
   portal.remove();
   outer.style.width='320px';content.style.removeProperty('width');
   return {separator,overridden,portaled};
  });await settle(page);
  // Color sampling uses the resting recipe. The UA focus overlay intersects the bottom border.
  await page.mouse.click(880,1080);await settle(page);
  if(await button.evaluate(el=>document.activeElement===el))throw Error('Marker still focused in the resting capture');
  const frame=`artifacts/browser-marker-${style}-${mode}-default.png`;await fs.mkdir(path.join(repo,'artifacts'),{recursive:true});await page.screenshot({path:path.join(repo,frame)});
  if(errors.length)throw Error(errors.join('; '));reports.push({style,mode,name:'default',phases,activation,exposedImages,nestedOverride,tabLinks,underlined,anchors,frame,frameSha256:createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex')});await page.close();console.log(`${style}/${mode}: captured`,phases[0].snapshot.boxes.length,'boxes');
 }
 const paths=['upstream/base/marker.tsx','upstream/styles/nova.css','upstream/styles/vega.css','upstream/themes.ts','reference/generate.mjs','reference/marker.html','reference/marker.tsx','reference/capture-marker.mjs','reference/package-lock.json','reference/generated/reference.css','reference/generated/nova/marker.tsx','reference/generated/vega/marker.tsx','upstream/build/create-style-map.ts','upstream/build/transform-style-map.ts','upstream/build/base-registry.ts','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/marker-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official Marker scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} live states`);
}finally{await browser?.close();await server.close();}
