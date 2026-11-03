import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { createServer } from "vite";
import { chromium } from "playwright-core";
const root = import.meta.dirname;
const cases = JSON.parse(await fs.readFile(path.join(root, "../tests/fixtures/select-removal-cases.json"), "utf8"));
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs") });
let browser;
async function settle(page) {
  for (let frame=0; frame<8; frame++) {
    await page.clock.runFor(16);
    await page.evaluate(() => document.body.offsetHeight);
  }
  await page.evaluate(() => {
    // Include Trigger's color transition, not only Popup's entry/exit animation.
    for (const animation of document.getAnimations()) animation.finish();
  });
}
async function state(page) {
  return page.evaluate(() => {
    const trigger=document.querySelector('[data-testid="removal-trigger"]');
    const state=JSON.parse(document.querySelector('[data-testid="removal-state"]').textContent);
    const popup=state.open?document.querySelector('[data-testid="removal-popup"]'):null;
    const rect=popup?.getBoundingClientRect();
    const visual={valueColor:getComputedStyle(trigger.querySelector('[data-slot="select-value"]')).color,
      popupOutline:popup?{style:getComputedStyle(popup).outlineStyle,width:getComputedStyle(popup).outlineWidth,color:getComputedStyle(popup).outlineColor}:null};
    return {visual,value:state.value, open:state.open, display:trigger.querySelector('[data-slot="select-value"]').textContent.trim(), events:state.events,
      focused:document.activeElement?.getAttribute('data-testid') ?? (document.activeElement?.getAttribute('role')==='listbox'?'listbox':null),
      popup:rect?{x:rect.x,y:rect.y,width:rect.width,height:rect.height}:null,
      options:popup?Array.from(popup.querySelectorAll('[role="option"]'), item=>({id:item.getAttribute('data-testid'),selected:item.getAttribute('aria-selected')==='true',disabled:item.getAttribute('aria-disabled')==='true',tabIndex:item.tabIndex})):[]};
  });
}
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
  const reports=[];
  for (const style of ['nova','vega']) for (const aligned of [false,true]) for (const spec of cases) {
    const page=await browser.newPage({viewport:{width:1040,height:360},deviceScaleFactor:1});
    const errors=[];
    page.on('pageerror',error=>errors.push(error.message));
    await page.clock.install();await page.clock.pauseAt(new Date(Date.now()+60000));
    await page.goto(`http://127.0.0.1:4185/?scene=selects&removal=${spec.name}&style=${style}&align=${aligned}`,{waitUntil:'networkidle'});
    await page.evaluate(async style => {
      await document.fonts.ready;
      // The official Portal mounts under body, outside this fixture's light palette column.
      // Give it the same application-level theme, as in the existing focus acceptance fixture.
      const computed=getComputedStyle(document.querySelector(`.style-${style}`));
      document.body.classList.add(`style-${style}`);
      for (const property of computed) if (property.startsWith('--')) document.body.style.setProperty(property,computed.getPropertyValue(property));
      document.body.style.fontFamily=computed.fontFamily;
    },style);
    await page.mouse.move(1000,350);
    await page.getByTestId('removal-trigger').focus();await settle(page);
    const phases=[{op:'initial',state:await state(page)}];
    if (spec.reorder) {
      await page.evaluate(()=>window.dispatchEvent(new CustomEvent('select-removal-change',{detail:'open'})));await settle(page);
      phases.push({op:'open',state:await state(page)});
      await page.keyboard.press('ArrowUp');await settle(page);
      phases.push({op:'focus-first',state:await state(page)});
      await page.evaluate(()=>window.dispatchEvent(new CustomEvent('select-removal-change',{detail:'swap'})));await settle(page);
      phases.push({op:'swap',state:await state(page)});
      assert.deepEqual(errors,[]);
      await page.screenshot({path:path.join(root,`../artifacts/browser-select-removal-${style}-${aligned}-${spec.name}.png`)});
      reports.push({style,aligned,name:spec.name,phases});
      await page.close();
      continue;
    }
    if (!spec.empty) {
      await page.keyboard.press('ArrowDown');await settle(page);
      await page.keyboard.press(spec.multiple?'g':'b');await settle(page);
      await page.keyboard.press('Enter');await settle(page);
    } else {
      await page.evaluate(()=>window.dispatchEvent(new CustomEvent('select-removal-change',{detail:'open'})));await settle(page);
    }
    phases.push({op:'chosen',state:await state(page)});
    for(const op of ['condition','remove-b','open','remove-a','clear','refill','restore-b']) {
      if(op!=='condition'||spec.condition) {
        await page.evaluate(detail=>window.dispatchEvent(new CustomEvent('select-removal-change',{detail})),op==='condition'?spec.condition:op);
        await settle(page);
      }
      phases.push({op,state:await state(page)});
    }
    assert.deepEqual(errors,[]);
    const stem=`browser-select-removal-${style}-${aligned}-${spec.name}`;
    await page.screenshot({path:path.join(root,`../artifacts/${stem}.png`)});
    reports.push({style,aligned,name:spec.name,phases});
    await page.close();
  }
  await fs.writeFile(path.join(root,'../tests/fixtures/select-removals-browser.json'),JSON.stringify(reports,null,2)+'\n');
  console.log(`${reports.length} official selection removal/empty-list sequences`);
} finally { await browser?.close();await server.close(); }
