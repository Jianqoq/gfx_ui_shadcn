// Authoritative helper outputs from the installed, pinned Base UI implementation.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {getDecimalPrecision} from './node_modules/@base-ui/react/utils/decimal.mjs';
import {roundValueToStep} from './node_modules/@base-ui/react/slider/utils/roundValueToStep.mjs';
import {resolveThumbCollision} from './node_modules/@base-ui/react/slider/utils/resolveThumbCollision.mjs';
import {getSliderValue} from './node_modules/@base-ui/react/slider/utils/getSliderValue.mjs';
import {validateMinimumDistance} from './node_modules/@base-ui/react/slider/utils/validateMinimumDistance.mjs';
import {clamp} from './node_modules/@base-ui/utils/clamp.mjs';
const repo=path.resolve(import.meta.dirname,'..');let seed=0x57ad12;
function random(){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/0x100000000;}
function result(f){try{const value=f();return {value,negativeZero:Object.is(value,-0)};}catch(error){return {error:error.name};}}
const fixed=[];
for(const value of [0,0.5,-0.5,1.25,-1.25,2.25,2.75,4.125,-4.125,2**-13,-(2**-13),1.005,2.675,1e-30,-1e-30,1.234e21,1e22,Number.MIN_VALUE,Number.MAX_VALUE])for(const precision of [0,1,2,3,12,20,50,100,101])fixed.push({value,precision,result:result(()=>Number(value.toFixed(precision)))});
const rounded=[];
for(const min of [0,-0.35,3,0.125,-100,1e-8,1.234e21])for(const step of [1,0.1,0.125,7,1e-8,1e-30,1e-100,1e-105])for(const value of [min,min-0.5*step,min+0.5*step,min+1.5*step,min+3.25*step,min-4.75*step])rounded.push({value,min,step,precision:Math.max(getDecimalPrecision(min),getDecimalPrecision(step)),result:result(()=>roundValueToStep(value,step,min))});
const domains=[{min:0,max:100,step:1,minStepsBetweenValues:0},{min:0,max:100,step:5,minStepsBetweenValues:2},{min:-0.35,max:1.05,step:0.1,minStepsBetweenValues:2},{min:3,max:101,step:7,minStepsBetweenValues:2},{min:0,max:1,step:0.125,minStepsBetweenValues:0.5}];
const collision=[],input=[];
for(let n=0;n<960;n++){
 const domain=domains[n%domains.length],span=domain.max-domain.min,length=n%6;
 const values=Array.from({length},()=>Math.round((domain.min+span*random())*1000)/1000).sort((a,b)=>a-b);
 const index=length?Math.floor(random()*length):0,nextValue=domain.min+span*(random()*1.6-0.3);
 const initialValues=n%3===0?values.map(v=>v+span*(random()*0.2-0.1)).sort((a,b)=>a-b):undefined;
 const currentValues=n%4===0?values.map(v=>v+span*(random()*0.1-0.05)).sort((a,b)=>a-b):undefined;
 for(const behavior of ['push','swap','none']){
  const args={...domain,values,pressedIndex:index,nextValue,behavior,...(initialValues?{initialValues}:{}),...(currentValues?{currentValues}:{})};
  const result=resolveThumbCollision(behavior,values,currentValues,initialValues,index,nextValue,
    domain.min,domain.max,domain.step,domain.minStepsBetweenValues);
  collision.push({args,result});
 }
 if(length)for(const range of [false,true]){const value=getSliderValue(nextValue,index,domain.min,domain.max,range,values);input.push({domain,values,index,range,nextValue,result:value,valid:validateMinimumDistance(value,domain.step,domain.minStepsBetweenValues)});}
}
// Evaluate the exact private arithmetic helper, without rewriting its implementation.
const thumbPath='reference/node_modules/@base-ui/react/slider/thumb/SliderThumb.mjs';
const thumbSource=await fs.readFile(path.join(repo,thumbPath),'utf8'),start=thumbSource.indexOf('function getNewValue('),end=thumbSource.indexOf('\n}',start)+2;
if(start<0||end<start)throw Error('Pinned keyboard increment helper missing');
const getNewValue=new Function('getDecimalPrecision','clamp','return ('+thumbSource.slice(start,end)+')')(getDecimalPrecision,clamp);
const keyIncrements=[];
for(const domain of [...domains,{min:0,max:1,step:0.1,minStepsBetweenValues:0},{min:0,max:1e300,step:1e-100,minStepsBetweenValues:0},{min:-1e300,max:0,step:1e-100,minStepsBetweenValues:0}])for(const current of [0.20000000000000004,0.30000000000000004,18.123456,-1e299,domain.min,domain.min+domain.step/2,domain.max-domain.step/2])for(const increment of [domain.step,10,0.1,0.3,0.125,15])for(const direction of [-1,1]){
 const rounded=roundValueToStep(current,domain.step,domain.min);
 keyIncrements.push({domain,current,increment,direction,result:result(()=>getNewValue(rounded,increment,direction,domain.min,domain.max))});
}
const paths=['reference/capture-slider-math.mjs',...['resolveThumbCollision','getPushedThumbValues','roundValueToStep','getSliderValue','asc','validateMinimumDistance'].map(n=>`reference/node_modules/@base-ui/react/slider/utils/${n}.mjs`),'reference/node_modules/@base-ui/utils/clamp.mjs','reference/node_modules/@base-ui/react/utils/decimal.mjs',thumbPath,'reference/package-lock.json'];
const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
await fs.writeFile(path.join(repo,'tests/fixtures/slider-math.json'),JSON.stringify({sources,fixed,rounded,collision,input,keyIncrements},null,2)+'\n');
console.log(`${fixed.length} decimal, ${rounded.length} step, ${collision.length} collision and ${input.length} input/min-distance and ${keyIncrements.length} keyboard increment official cases`);
