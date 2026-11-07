// Record the untouched installed Slider's actual input values and spoken value text.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-slider.mjs';

const repo=path.resolve(import.meta.dirname,'..');
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-value-text-cases.json'),'utf8'));
const paths=[
 'upstream/base/slider.tsx','upstream/styles/nova.css','upstream/styles/vega.css',
 'upstream/build/base-registry.ts','upstream/build/shadcn-tailwind-4.23.0.css',
 'tests/fixtures/slider-value-text-cases.json','reference/slider-value-text.html',
 'reference/slider-value-text.tsx','reference/capture-slider-value-text.mjs',
 'reference/generate-slider.mjs','reference/generate.mjs','reference/registry-base.mjs',
 'reference/package.json','reference/package-lock.json','reference/vite.config.mjs','reference/cn.ts',
 ...['root/SliderRoot.mjs','thumb/SliderThumb.mjs','control/SliderControl.mjs','utils/getSliderValue.mjs']
  .map(name=>'reference/node_modules/@base-ui/react/slider/'+name),
 'reference/node_modules/@base-ui/react/utils/formatNumber.mjs',
 'reference/node_modules/@base-ui/react/utils/stringifyLocale.mjs',
 'reference/node_modules/@base-ui/utils/useValueAsRef.mjs',
];
const sources=Object.fromEntries(await Promise.all(paths.map(async name=>[
 name,createHash('sha256').update(await fs.readFile(path.join(repo,name))).digest('hex')
])));
const server=await createServer({
 root:import.meta.dirname,configFile:path.join(import.meta.dirname,'vite.config.mjs'),
 cacheDir:path.join(repo,'artifacts/.vite-slider-value-text'),
 server:{port:4254,strictPort:true},
 optimizeDeps:{entries:[path.join(import.meta.dirname,'slider-value-text.html')]},
});
async function settle(page){
 await page.evaluate(async()=>{
  await document.fonts.ready;
  await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
  await Promise.allSettled(document.getAnimations().filter(animation=>animation.effect?.getTiming().iterations!==Infinity).map(animation=>animation.finished));
 });
}
async function read(page){
 return page.evaluate(()=>{
  const box=element=>{const rect=element.getBoundingClientRect();return {x:rect.x,y:rect.y,width:rect.width,height:rect.height};};
  const root=document.querySelector('[data-testid=slider]');
  const thumbs=[...root.querySelectorAll('[data-slot=slider-thumb]')];
  const inputs=thumbs.map(thumb=>thumb.querySelector('input'));
  const source=window.__sliderFormatState();
  return {
   ...source,
   root:box(root),
   retained_inputs:inputs.length===window.__sliderFormatInputs.length&&inputs.every((input,index)=>input===window.__sliderFormatInputs[index]),
   thumbs:thumbs.map((thumb,index)=>{
    const input=inputs[index],now=input.getAttribute('aria-valuenow');
    return {
     index:Number(thumb.dataset.index),now:now===null?null:Number(now),
     value:input.value,text:input.getAttribute('aria-valuetext'),
     aria_min:input.getAttribute('aria-valuemin'),aria_max:input.getAttribute('aria-valuemax'),
     min:input.min,max:input.max,step:input.step,
     disabled:input.disabled,focused:document.activeElement===input,box:box(thumb),
    };
   }),
   entries:[...new FormData(document.querySelector('[data-testid=form]'))],
  };
 });
}
let browser;
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:600,height:240},deviceScaleFactor:1,locale:'en-US'});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark']){
  for(const spec of cases){
   await page.goto(`http://127.0.0.1:4254/slider-value-text.html?style=${style}&mode=${mode}&case=${spec.name}`);
   await page.waitForFunction(()=>document.querySelector('[data-testid=source-error]')||typeof window.__sliderFormatAction==='function');
   await settle(page);
   const error=page.getByTestId('source-error');
   if(spec.error){
    assert.equal(await error.count(),1,`${style}/${mode}/${spec.name}: missing expected error`);
    reports.push({style,mode,name:spec.name,phases:[{op:'initial',error:await error.getAttribute('data-name')}]});
    assert.equal(reports.at(-1).phases[0].error,spec.error);
    continue;
   }
   assert.equal(await error.count(),0,`${style}/${mode}/${spec.name}`);
   await page.evaluate(()=>{
    window.__sliderFormatInputs=[...document.querySelectorAll('[data-slot=slider-thumb] input')];
    if(window.__sliderFormatInputs[0]&&!window.__sliderFormatInputs[0].disabled)window.__sliderFormatInputs[0].focus();
   });
   await settle(page);
   const phases=[];
   for(const op of ['initial','locale','format','clear','values']){
    if(op!=='initial')await page.evaluate(action=>window.__sliderFormatAction(action),op);
    await settle(page);
    const phaseError=page.getByTestId('source-error');
    if(await phaseError.count()){
     assert.equal(spec.phase_error?.op,op,`Unexpected official error in ${style}/${mode}/${spec.name}/${op}`);
     const name=await phaseError.getAttribute('data-name');
     assert.equal(name,spec.phase_error.name);
     phases.push({op,error:name});
     break;
    }
    assert.notEqual(spec.phase_error?.op,op,'Expected observed official phase error');
    const state=await read(page);
    assert.ok(state.retained_inputs,`${style}/${mode}/${spec.name}/${op}: remounted input`);
    assert.equal(state.events.length,0,'Formatting or host property publication emitted a value-change callback');
    if(op!=='initial'&&op!=='values'){
     const initial=phases[0].state;
     assert.deepEqual(state.value_bits,initial.value_bits,'Formatting changed the raw property');
     assert.deepEqual(state.entries,initial.entries,'Formatting changed submitted values');
     assert.deepEqual(state.root,initial.root,'Formatting changed root geometry');
     assert.deepEqual(state.thumbs.map(thumb=>thumb.box),initial.thumbs.map(thumb=>thumb.box),'Formatting changed thumb geometry');
     assert.deepEqual(state.thumbs.map(thumb=>thumb.focused),initial.thumbs.map(thumb=>thumb.focused),'Formatting lost native input focus');
    }
    phases.push({op,state});
   }
   reports.push({style,mode,name:spec.name,phases});
  }
  console.log(`${style}/${mode}: ${cases.length} official formatting scenes captured`);
 }
 const output={
  browser:await browser.version(),
  source_only:true,
  scope:'Actual official Slider locale/format/raw values/aria-valuetext, retained input identity, focus and live configuration. No native formatter conformance claimed.',
  sources,reports,
 };
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-value-text-browser.json'),JSON.stringify(output,null,2)+'\n');
 console.log(`${reports.length} official scenes / ${reports.reduce((total,report)=>total+report.phases.length,0)} states`);
}finally{
 await browser?.close();
 await server.close();
}
