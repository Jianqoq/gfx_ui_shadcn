// Independent browser color interpolation using the actual pinned Breadcrumb's color endpoints
// and transition duration/easing. No native easing or color math is used to generate expectations.
import assert from "node:assert/strict";import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
const settle=p=>p.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<3;i++){await Promise.all(document.getAnimations().map(a=>a.finished.catch(()=>{})));await new Promise(r=>requestAnimationFrame(r));}});
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:640,height:360},deviceScaleFactor:1}),cases=[],errors=[];page.on('pageerror',e=>errors.push(e.message));
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const custom of [false,true]) {
  await page.mouse.move(635,355);await page.goto(`http://127.0.0.1:4185/?scene=breadcrumbs&style=${style}&mode=${mode}&customColor=${custom?1:0}`);await settle(page);
  const node=page.getByTestId('home');const from=await node.evaluate(n=>{const s=getComputedStyle(n);return{color:s.color,duration:s.transitionDuration,easing:s.transitionTimingFunction,property:s.transitionProperty}});
  assert(from.property.split(',').map(s=>s.trim()).includes('color'));assert.equal(from.duration,'0.15s');assert.equal(from.easing,'cubic-bezier(0.4, 0, 0.2, 1)');
  await node.hover();await settle(page);const end=await node.evaluate(n=>getComputedStyle(n).color);
  const data=await node.evaluate((n,{from,end})=>{
   const canvas=document.createElement('canvas');canvas.width=canvas.height=1;const ctx=canvas.getContext('2d',{willReadFrequently:true});
   const rgba=color=>{ctx.clearRect(0,0,1,1);ctx.fillStyle=color;ctx.fillRect(0,0,1,1);return [...ctx.getImageData(0,0,1,1).data];};
   const duration=parseFloat(from.duration)*1000,animation=n.animate([{color:from.color},{color:end}],{duration,easing:from.easing,fill:'both'});animation.pause();
   try {return {start:rgba(from.color),end:rgba(end),duration,easing:from.easing,samples:[0,.1,.25,.5,.75,.9,1].map(progress=>{animation.currentTime=progress*duration;return {progress,color:rgba(getComputedStyle(n).color)};})};}finally{animation.cancel();}
  },{from,end});cases.push({style,mode,custom,...data});
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(root,'../tests/fixtures/breadcrumb-color-transitions.json'),JSON.stringify(cases,null,2)+'\n');console.log(`${cases.length} pinned Breadcrumb color ramps / ${cases.reduce((n,c)=>n+c.samples.length,0)} browser samples`);
}finally{await browser?.close();await server.close();}
