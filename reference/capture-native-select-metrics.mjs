// Measure real native option formatting in the untouched official NativeSelect parts.
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage();
 await page.goto('http://127.0.0.1:4185/?scene=native-selects&style=nova&mode=light&case=single-default');
 await page.locator('select').waitFor();await page.evaluate(()=>document.fonts.ready);
 const specs=[];
 for(const family of ['Inter','Arial','Segoe UI'])for(const size of [11,14,14.5,17,22])for(const weight of [400,700])specs.push({family,size,weight,text:'Apple',label:'Berries'});
 for(const [name,text,label] of [['empty-option','','Berries'],['empty-group','Apple',''],['whitespace',' \t ',' \t '],['normalized-group','Apple','  Long    group\tlabel  ']])specs.push({name,text,label,family:'Inter',size:14,weight:400,check_width:name==='normalized-group'});
 const reports=[];
 for(const spec of specs) {
  reports.push(await page.locator('select').evaluate((select,spec)=>{
   select.multiple=true;
   Object.assign(select.style,{fontFamily:spec.family,fontSize:spec.size+'px'});
   for(const option of select.options)option.style.fontWeight=spec.weight;
   select.options[0].text=spec.text;
   const option=select.options[0],css=getComputedStyle(option),box=option.getBoundingClientRect();
   const group=document.createElement('optgroup');group.label=spec.label;select.append(group);group.append(select.options[2]);
   const gcss=getComputedStyle(group),gbox=group.getBoundingClientRect(),child=group.children[0].getBoundingClientRect();
   const result={...spec,controlWidth:select.getBoundingClientRect().width,option:{height:box.height,lineHeight:css.lineHeight,font:css.font,fontSize:css.fontSize,padding:css.padding,minHeight:css.minHeight},group:{height:gbox.height-child.height,labelHeight:child.y-gbox.y,font:gcss.font,lineHeight:gcss.lineHeight,padding:gcss.padding,minHeight:gcss.minHeight}};
   select.append(group.children[0]);group.remove();return result;
  },spec));
 }
 const hash=async file=>createHash('sha256').update(await fs.readFile(path.join(root,file))).digest('hex');
 await fs.writeFile(path.join(root,'../tests/fixtures/native-select-metrics-browser.json'),JSON.stringify({browser:browser.version(),source_sha256:await hash('../upstream/base/native-select.tsx'),host_sha256:await hash('native-selects.tsx'),capture_sha256:await hash('capture-native-select-metrics.mjs'),reports},null,2)+'\n');
 console.log(`${reports.length} browser font/empty/whitespace formatting states`);
}finally{await browser?.close();await server.close();}
