// The installed SliderThumb renders an HTML range input; capture its actual sanitization.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
let seed=0x734af19d;
const random=()=>{seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;return (seed>>>0)/4294967296;};
const cases=[
 {min:0,max:1,step:0.1,value:0.05},{min:0,max:1,step:0.3,value:1},
 {min:-0.27,max:0.23,step:0.1,value:0.04},{min:0,max:1,step:1e-17,value:0.12345678901234567},
 ...[-324,-320,-100,-20,-7,-6,-1,0,1,15,16,17,18,19,20,21,100,300].flatMap(e=>{
  const step=10**e;if(!step)return [];
  return [1,1.2345678901234567,3.5,8.2].map(c=>({min:0,max:step*10,step,value:step*c}));
 }),
];
for(const exponent of [-300,-100,-20,-8,-3,0,3,8,20,100,300])for(let i=0;i<180;++i){
 const factor=10**exponent,min=(random()*20-10)*factor,max=min+(random()*30+1)*factor;
 cases.push({min,max,step:(random()*8+0.01)*factor,value:min+(random()*2-0.5)*(max-min)});
}
const browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
try{
 const page=await browser.newPage();
 const records=await page.evaluate(cases=>cases.map(c=>{
  const input=document.createElement('input');input.type='range';input.min=String(c.min);input.max=String(c.max);input.step=String(c.step);input.value=String(c.value);
  return {...c,result:input.value,number:input.valueAsNumber,valid:input.validity.valid,underflow:input.validity.rangeUnderflow,overflow:input.validity.rangeOverflow,mismatch:input.validity.stepMismatch};
 }),cases);
 const paths=['reference/capture-slider-range.mjs','reference/package-lock.json','reference/node_modules/@base-ui/react/slider/thumb/SliderThumb.mjs','reference/node_modules/@base-ui/react/slider/root/SliderRoot.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-range-browser.json'),JSON.stringify({browser:await browser.version(),seed:'0x734af19d',sources,cases:records},null,2)+'\n');
 console.log(`${records.length} native browser range projections`);
}finally{await browser.close();}
