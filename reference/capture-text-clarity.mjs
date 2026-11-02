// Same primitive text samples; this page deliberately uses no component implementation.
import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:640,height:220},deviceScaleFactor:1});
 await page.goto("http://127.0.0.1:4185/");
 const samples=[['cancel','Cancel',14,20,500,24,24],['title','Are you absolutely sure?',16,24,500,24,64],['description','This action cannot be undone.',14,20,400,24,104],['fractional','Cancel',14,20,500,24.5,144.5]];
 let html=`<style>@font-face{font-family:Inter;src:url('/@fs/${path.join(root,'../assets/Inter.ttf').replaceAll('\\','/')}');font-weight:100 900;font-display:block}body{margin:0}div{position:absolute;font-family:Inter;box-sizing:border-box}</style>`;
 for(const mode of ['light','dark']) {
  html+=`<div style="left:${mode==='light'?0:320}px;top:0;width:320px;height:220px;background:${mode==='light'?'white':'rgb(10,10,10)'}">`;
  for(const [id,text,size,line,weight,x,y] of samples) {
   const color=mode==='light'?(id==='description'?115:23):(id==='description'?163:250);
   html+=`<div data-testid="${mode}-${id}" style="left:${x}px;top:${y}px;font-size:${size}px;line-height:${line}px;font-weight:${weight};color:rgb(${color},${color},${color})">${text}</div>`;
  }html+='</div>';
 }
 await page.setContent(html);await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(r));});
 const metrics=await page.evaluate(()=>[...document.querySelectorAll('[data-testid]')].map(n=>{const b=n.getBoundingClientRect();return{id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height}}}));
 await page.screenshot({path:path.join(root,'../artifacts/browser-text-clarity.png')});
 await fs.writeFile(path.join(root,'../artifacts/browser-text-clarity.json'),JSON.stringify(metrics,null,2)+'\n');
 console.log('Isolated browser text: exact Inter file, 14/16px, 400/500, both colors and fractional positions');
} finally {await browser?.close();await server.close();}
