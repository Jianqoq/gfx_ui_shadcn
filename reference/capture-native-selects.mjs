// Untouched installed NativeSelect exports: native HTML semantics and actual recipe paint.
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const source=await fs.readFile(path.join(root,"../tests/fixtures/native-select-cases.json"));
const cases=JSON.parse(source),server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
const read=(page,paint=true)=>page.evaluate(paint=>{
 const s=document.querySelector('[data-testid="select"]'),form=s.form,wrapper=s.parentElement,icon=wrapper.querySelector('svg');
 const box=e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height}},css=e=>{const c=getComputedStyle(e);return {font:c.font,fontSize:c.fontSize,lineHeight:c.lineHeight,color:c.color,background:c.backgroundColor,border:c.borderColor,radius:c.borderRadius,padding:c.padding,shadow:c.boxShadow,opacity:c.opacity,appearance:c.appearance,colorScheme:c.colorScheme}};
 return {value:s.value,index:s.selectedIndex,type:s.type,size:s.size,multiple:s.multiple,disabled:s.disabled,required:s.required,willValidate:s.willValidate,valueMissing:s.validity.valueMissing,valid:s.validity.valid,
  focused:document.activeElement===s,focusVisible:s.matches(':focus-visible'),open:s.matches(':open'),
  entries:Array.from(new FormData(form).entries()),events:JSON.parse(document.querySelector('[data-testid="events"]').textContent),
  wrapper:paint?{box:box(wrapper),css:css(wrapper)}:undefined,control:paint?{box:box(s),css:css(s)}:undefined,icon:paint&&icon?{box:box(icon),css:css(icon)}:undefined,
  options:Array.from(s.options).map(o=>({id:o.dataset.testid??o.id,value:o.value,text:o.text,label:o.label,selected:o.selected,defaultSelected:o.defaultSelected,disabled:o.disabled,groupDisabled:o.parentElement.tagName==='OPTGROUP'&&o.parentElement.disabled,group:o.parentElement.tagName==='OPTGROUP'?o.parentElement.dataset.testid:null,hidden:o.hidden,css:paint?css(o):undefined}))};
},paint);
const load=async(style,mode,name,virtual=true)=>{
 const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:1});if(virtual)await page.clock.install();
 await page.goto(`http://127.0.0.1:4185/?scene=native-selects&style=${style}&mode=${mode}&case=${name}`,{waitUntil:'load'});await page.locator('[data-testid="select"]').waitFor();await page.evaluate(()=>document.fonts.ready);await page.mouse.move(740,520);if(virtual)await page.clock.runFor(200);return page;
};
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const appearances=[],semantics=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await load(style,mode,spec.name,false),phases=[];
  const record=async op=>{
   // Playwright's JS clock does not advance the native CSS/document animation timeline.
   // Flush style, then await the real transitions instead of capturing their first frame.
   await page.evaluate(async()=>{getComputedStyle(document.querySelector('select')).boxShadow;await Promise.all(document.getAnimations().map(a=>a.finished));});
   const unsettled=await page.evaluate(()=>document.getAnimations().some(a=>a.playState==='running'||a.pending));
   if(unsettled)throw new Error(`Unsettled native CSS animation: ${style}/${mode}/${spec.name}/${op}`);
const frame=`artifacts/browser-native-select-${style}-${mode}-${spec.name}-${op}.png`;await page.screenshot({path:path.join(root,'..',frame)});phases.push({op,frame,state:await read(page)});};
  await record('initial');const hit=await page.locator('[data-testid="select"]').boundingBox();await page.mouse.move(hit.x+hit.width/2,hit.y+hit.height/2);await record('hover');await page.mouse.move(740,520);await page.keyboard.press('Tab');await record('focus');
  appearances.push({style,mode,name:spec.name,phases});await page.close();
 }
 const operations=[
  {op:'value-last',kind:'last-value'}, {op:'selected-off',kind:'selected-current',value:false}, {op:'index-none',kind:'index',value:-1},
  {op:'first-off',kind:'selected-first',value:false},{op:'reset',kind:'reset'},
  {op:'default-first-on',kind:'default-first',value:true},{op:'first-on',kind:'selected-first',value:true},{op:'default-first-off-dirty',kind:'default-first',value:false},
  {op:'insert-selected',kind:'insert'},{op:'reset-inserted',kind:'reset'},
  {op:'remove-selected',kind:'remove-selected'},{op:'toggle-multiple',kind:'toggle-multiple'},
  {op:'missing-value',kind:'value',value:'not-an-option'},{op:'reset-final',kind:'reset'},
 ];
 for(const spec of cases){
  const page=await load('nova','light',spec.name),phases=[{op:'initial',state:await read(page,false)}];
  for(const operation of operations){
   await page.locator('[data-testid="select"]').evaluate((s,a)=>{
    switch(a.kind){
     case 'last-value':s.value=s.options[s.options.length-1]?.value??'missing';break;
     case 'index':s.selectedIndex=a.value;break;
     case 'value':s.value=a.value;break;
     case 'selected-first':if(s.options.length)s.options[0].selected=a.value;break;
     case 'selected-current':if(s.selectedOptions.length)s.selectedOptions[0].selected=a.value;break;
     case 'default-first':if(s.options.length)s.options[0].defaultSelected=a.value;break;
     case 'reset':s.form.reset();break;
     case 'insert':{const o=document.createElement('option');o.id='inserted';o.text='Inserted option';o.value='inserted';o.defaultSelected=true;s.insertBefore(o,s.firstChild);break;}
     case 'remove-selected':s.selectedOptions[0]?.remove();break;
     case 'toggle-multiple':s.multiple=!s.multiple;break;
    }
   },operation);
   await page.clock.runFor(20);phases.push({...operation,state:await read(page,false)});
  }
  await page.close();
  const keys=await load('nova','light',spec.name),keyboard=[{op:'initial',state:await read(keys,false)}];
  for(const key of ['Tab','ArrowDown','ArrowUp','Home','End','PageUp','PageDown','b','b','a','Shift+ArrowDown','Control+ArrowDown','Control+Space','ArrowUp']){
   await keys.keyboard.press(key);await keys.clock.runFor(200);keyboard.push({op:key,state:await read(keys,false)});
  }
  await keys.close();semantics.push({name:spec.name,phases,keyboard});
 }
 const header={browser:browser.version(),appearance_clock:'native-render-timeline',semantics_clock:'playwright-js-clock',capture_sha256:createHash('sha256').update(await fs.readFile(path.join(root,'capture-native-selects.mjs'))).digest('hex'),case_sha256:createHash('sha256').update(source).digest('hex'),host_sha256:createHash('sha256').update(await fs.readFile(path.join(root,'native-selects.tsx'))).digest('hex')};
 await fs.writeFile(path.join(root,'../tests/fixtures/native-select-browser.json'),JSON.stringify({...header,reports:appearances},null,2)+'\n');
 await fs.writeFile(path.join(root,'../tests/fixtures/native-select-semantics-browser.json'),JSON.stringify({...header,reports:semantics},null,2)+'\n');
 console.log(`${appearances.length} actual appearance scenes / ${semantics.length} native HTML API and keyboard traces`);

}finally{await browser?.close();await server.close()}
