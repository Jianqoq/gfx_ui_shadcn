// Source-generated Bubble references, with no native implementation driving expectations.
import fs from 'node:fs/promises';import path from 'node:path';import {createServer} from 'vite';import {chromium} from 'playwright-core';import assert from 'node:assert/strict';
const root=import.meta.dirname, out=path.join(root,'../artifacts');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
try {
 await server.listen(); browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:640,height:840},deviceScaleFactor:1}),scenes=[],errors=[];
 page.on('pageerror',e=>errors.push(e.message));
 for(const style of ['nova','vega'])for(const mode of ['light','dark']) {
  await page.goto(`http://127.0.0.1:4185/?scene=bubbles&style=${style}&mode=${mode}`);
  await page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<3;i++)await new Promise(r=>requestAnimationFrame(r));});
  const nodes=await page.evaluate(()=>{const canvas=document.createElement('canvas');canvas.width=canvas.height=1;const ctx=canvas.getContext('2d');const rgba=value=>{ctx.clearRect(0,0,1,1);ctx.fillStyle=value;ctx.fillRect(0,0,1,1);return [...ctx.getImageData(0,0,1,1).data];};return [...document.querySelectorAll('[data-testid]')].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},color:s.color,colorRgba:rgba(s.color),background:s.backgroundColor,backgroundRgba:rgba(s.backgroundColor),radius:s.borderTopLeftRadius,padding:s.padding,lineHeight:s.lineHeight,ring:s.boxShadow};});});
  await page.screenshot({path:path.join(out,`browser-bubbles-${style}-${mode}.png`)});scenes.push({style,mode,nodes});
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(root,'../tests/fixtures/bubbles-browser.json'),JSON.stringify(scenes,null,2)+'\n');console.log(`${scenes.length} source Bubble scenes / ${scenes.reduce((s,c)=>s+c.nodes.length,0)} part readings`);
}finally{await browser?.close();await server.close();}
