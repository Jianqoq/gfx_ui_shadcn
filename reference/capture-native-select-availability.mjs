// Native browser actions after live disabled/hidden/group changes, without waiting for a frame.
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});
let browser;
const read=page=>page.evaluate(()=>{
 const s=document.querySelector('select');
 return {value:s.value,index:s.selectedIndex,values:Array.from(s.selectedOptions,o=>o.value),entries:Array.from(new FormData(s.form).entries()),events:JSON.parse(document.querySelector('[data-testid="events"]').textContent)};
});
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const attribute of ['disabled','hidden','group'])for(const initial of [false,true])for(const key of ['ArrowDown','b','Shift+End','b-multiple'])for(const settled of [false,true]) {
  const multiple=key==='Shift+End'||key==='b-multiple',spec={attribute,initial,next:!initial,key,multiple,settled};
  const page=await browser.newPage();
  const errors=[];
  page.on('pageerror',error=>errors.push(error.message));
  page.on('console',message=>{if(message.type()==='error')errors.push(message.text());});
  await page.goto('http://127.0.0.1:4185/?scene=native-selects&style=nova&mode=light&case=single-default');
  try {await page.locator('select').waitFor();} catch(error) {
   console.error(JSON.stringify({spec,url:page.url(),errors,body:(await page.locator('body').innerText()).slice(0,1500)}));
   await page.screenshot({path:path.join(root,'../artifacts/native-select-availability-load-failure.png')});
   throw error;
  }
  await page.locator('select').evaluate((s,spec)=>{
   const b=s.options[1],group=document.createElement('optgroup');group.label='Berries';s.insertBefore(group,b);group.append(b);
   if(spec.multiple){s.multiple=true;s.options[0].defaultSelected=true;}
   (spec.attribute==='group'?group:b)[spec.attribute==='group'?'disabled':spec.attribute]=spec.initial;
  },spec);
  await page.keyboard.press('Tab');
  if(multiple)await page.keyboard.press('Home');
  const before=await read(page);
  await page.locator('select').evaluate((s,spec)=>{const b=s.options[1];(spec.attribute==='group'?b.parentElement:b)[spec.attribute==='group'?'disabled':spec.attribute]=spec.next;},spec);
  if(settled)await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
  await page.keyboard.press(key==='b-multiple'?'b':key);
  reports.push({...spec,before,after:await read(page)});
  await page.close();
 }
 const hash=async file=>createHash('sha256').update(await fs.readFile(path.join(root,file))).digest('hex');
 await fs.writeFile(path.join(root,'../tests/fixtures/native-select-availability-browser.json'),JSON.stringify({browser:browser.version(),source_sha256:await hash('../upstream/base/native-select.tsx'),host_sha256:await hash('native-selects.tsx'),capture_sha256:await hash('capture-native-select-availability.mjs'),reports},null,2)+'\n');
 console.log(`${reports.length} real native browser actions / ${reports.length*2} states after live availability changes`);
} finally {await browser?.close();await server.close();}
