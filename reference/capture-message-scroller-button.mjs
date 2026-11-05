import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';

const root=import.meta.dirname;
const repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'message-scroller.vite.config.mjs'),server:{port:4199,strictPort:true}});
let browser;
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
  const reports=[];
  for (const style of ['nova','vega']) for (const mode of ['light','dark']) {
    const page=await browser.newPage({viewport:{width:900,height:650}});
    await page.goto(`http://127.0.0.1:4199/message-scroller.html?style=${style}&mode=${mode}`);
    await page.waitForFunction(()=>window.scrollerState?.scrollable.start === true);
    await page.evaluate(()=>document.fonts.ready);
    const read=()=>page.evaluate(()=>{
      const sample=selector=>{
        const element=document.querySelector(selector), computed=getComputedStyle(element), box=element.getBoundingClientRect();
        const icon=element.querySelector('svg'), glyph=icon.getBoundingClientRect();
        return {
          box:[box.x,box.y,box.width,box.height], glyph:[glyph.x,glyph.y,glyph.width,glyph.height],
          active:element.dataset.active, inert:element.inert, tabIndex:element.tabIndex,
          focus:document.activeElement===element, opacity:computed.opacity, scale:computed.scale,
          translate:computed.translate, pointerEvents:computed.pointerEvents,
          background:computed.backgroundColor, foreground:computed.color, border:computed.borderTopColor,
          radius:computed.borderTopLeftRadius, boxShadow:computed.boxShadow,
          transition:computed.transitionProperty, duration:computed.transitionDuration, easing:computed.transitionTimingFunction
        };
      };
      return {position:document.querySelector('[data-testid=viewport]').scrollTop,
        start:sample('[data-testid=button-start]'),end:sample('[data-testid=button-end]')};
    });
    const settled=async()=>{
      await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
      await page.waitForFunction(()=>['button-start','button-end'].every(id=>
        document.querySelector(`[data-testid=${id}]`).getAnimations().every(animation=>animation.playState!=='running')
      ),null,{timeout:3000});
    };
    await settled();
    const initial=await read();
    await page.locator('[data-testid=button-start]').hover();
    await settled();
    const hover=await read();
    await page.mouse.down();
    await settled();
    const pressed=await read();
    await page.mouse.up();
    await settled();
    const clicked=await read();
    await page.mouse.move(890,640);
    await page.locator('[data-testid=viewport]').focus();
    await page.keyboard.press('Tab');
    const keyboard=await read();
    await page.keyboard.press('Space');
    await settled();
    const afterSpace=await read();
    if (initial.position!==352 || clicked.position!==0 || !keyboard.end.focus || afterSpace.position!==352) {
      throw Error(`Unexpected browser button behavior in ${style}/${mode}: ${JSON.stringify({initial,clicked,keyboard,afterSpace})}`);
    }
    reports.push({style,mode,initial,hover,pressed,clicked,keyboard,afterSpace});
    await page.close();
  }
  const sourceInputs=['reference/message-scroller.tsx','reference/generated/reference.css','upstream/base/message-scroller.tsx','upstream/shadcn-react-0.3.1/manifest.json'];
  const sources=Object.fromEntries(await Promise.all(sourceInputs.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
  await fs.writeFile(path.join(repo,'tests/fixtures/message-scroller-button-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
  for (const {style,mode,initial,hover,pressed} of reports) console.log(JSON.stringify({style,mode,button:initial.start,hidden:initial.end,hover: hover.start.background,pressed: pressed.start.translate}));
} finally {
  await browser?.close();
  await server.close();
}
