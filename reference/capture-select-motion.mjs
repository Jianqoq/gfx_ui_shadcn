import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});
let browser;
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:1040,height:1100},deviceScaleFactor:1});const errors=[];page.on('pageerror',e=>errors.push(e.message));const cases=[];
 for(const style of ['nova','vega']) {
  await page.goto(`http://127.0.0.1:4185/?scene=selects&style=${style}&case=selected&mode=light&align=false`,{waitUntil:'networkidle'});
  await page.evaluate(()=>document.fonts.ready);
  await page.getByTestId('light-selected-trigger').focus();await page.keyboard.press('ArrowDown');
  for(const phase of ['enter','exit']) {
   if(phase==='exit')await page.keyboard.press('Escape');
   const result=await page.evaluate(async phase=>{
    const popup=document.querySelector('[data-testid="light-selected-content"]');
    const animation=popup.getAnimations().find(a=>a.animationName===phase);
    if(!animation)throw Error(`missing source ${phase} animation`);
    animation.pause();const css=getComputedStyle(popup),duration=animation.effect.getTiming().duration;
    const origin=css.transformOrigin.split(' ').map(parseFloat);
    const positioner=popup.parentElement.getBoundingClientRect();
    const samples=[];
    for(const time of [0,0.25,0.5,0.75]) {
     animation.currentTime=duration*time;await new Promise(requestAnimationFrame);
     const s=getComputedStyle(popup),b=popup.getBoundingClientRect();
     samples.push({time,opacity:parseFloat(s.opacity),matrix:Array.from(new DOMMatrix(s.transform).toFloat64Array()),box:{x:b.x,y:b.y,width:b.width,height:b.height}});
    }
    animation.finish();await new Promise(requestAnimationFrame);
    return {phase,duration,easing:css.animationTimingFunction,origin,positioner:{x:positioner.x,y:positioner.y,width:positioner.width,height:positioner.height},samples};
   },phase);
   assert.equal(result.duration,100);cases.push({style,...result});
  }
 }
 assert.deepEqual(errors,[]);
 await fs.writeFile(path.join(root,'../tests/fixtures/select-motion-browser.json'),JSON.stringify(cases,null,2)+'\n');
 console.log('Official Select enter/exit: '+cases.map(c=>`${c.style} ${c.phase} ${c.duration}ms ${c.easing}`).join('; '));
}finally{await browser?.close();await server.close();}
