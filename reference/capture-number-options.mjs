// Untouched pinned Base UI helper: every case passes an explicit format object.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'node:http';
import {chromium} from 'playwright-core';
const root=path.resolve(import.meta.dirname,'..');
const files=['reference/node_modules/@base-ui/react/utils/formatNumber.mjs','reference/node_modules/@base-ui/react/utils/stringifyLocale.mjs','reference/capture-number-options.mjs','reference/package-lock.json'];
const sources=Object.fromEntries(await Promise.all(files.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(root,file))).digest('hex')])));
const server=createServer(async(req,res)=>{
 try{
  if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>Official numeric options</title>');return;}
  const file=files.slice(0,2).find(file=>req.url==='/'+path.basename(file));if(!file)throw Error('Unknown module');
  res.setHeader('Content-Type','text/javascript');res.end(await fs.readFile(path.join(root,file)));
 }catch(error){res.statusCode=404;res.end(String(error));}
});
let browser;
try{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({locale:'en-US'});
 await page.goto('http://127.0.0.1:'+server.address().port);
 const result=await page.evaluate(async()=>{
  const {formatNumberValue,getFormatter}=await import('/formatNumber.mjs');
  const input=[null,-0,0,NaN,Infinity,-Infinity,Number.MAX_VALUE,Number.MIN_VALUE,-Number.MIN_VALUE,-1e21,1e21,-1234567.89,1234567.89,-1234.56789,1234.56789,-999.95,999.95,-999.5,999.5,-99.95,99.95,-9.995,9.995,-2.5,2.5,-1.5,1.5,-1.25,1.25,-1.05,1.05,-.5,.5,-.1,.1,.49999999999999994,-.49999999999999994,.000123456,.009995,10.005,123.4567,1000,10000,100000,0.00000000000000000001];
  const bits=value=>{const data=new DataView(new ArrayBuffer(8));data.setFloat64(0,value);return data.getBigUint64(0).toString(16).padStart(16,'0');};
  const options=[{}, {style:'percent'}];
  for(const n of [0,1,2,5,21,22])options.push({minimumIntegerDigits:n});
  for(const pair of [[null,0],[2,null],[null,2],[2,2],[0,100],[2,3],[3,2],[101,null],[null,101]])options.push(Object.fromEntries(['minimumFractionDigits','maximumFractionDigits'].flatMap((key,i)=>pair[i]===null?[]:[[key,pair[i]]])));
  for(const pair of [[null,1],[null,3],[null,21],[3,null],[3,3],[3,6],[0,2],[2,1],[1,22]])options.push(Object.fromEntries(['minimumSignificantDigits','maximumSignificantDigits'].flatMap((key,i)=>pair[i]===null?[]:[[key,pair[i]]])));
  for(const style of ['decimal','percent']){
   for(const roundingMode of ['ceil','floor','expand','trunc','halfCeil','halfFloor','halfExpand','halfTrunc','halfEven'])
    for(const maximumFractionDigits of [0,2,6])options.push({style,roundingMode,maximumFractionDigits});
   for(const roundingIncrement of [1,2,5,10,20,25,50,100,200,250,500,1000,2000,2500,5000])
    for(const digits of [0,2])options.push({style,roundingIncrement,minimumFractionDigits:digits,maximumFractionDigits:digits});
   for(const signDisplay of ['auto','always','never','exceptZero','negative'])
    for(const maximumFractionDigits of [0,2])options.push({style,signDisplay,maximumFractionDigits});
   for(const numberingSystem of ['latn','arab','arabext','deva','mathsanb','hanidec','wxyz','abcd-efgh','LATN','ab','','invalid_name','ab--cd'])options.push({style,numberingSystem});
  }
  for(const roundingPriority of ['auto','morePrecision','lessPrecision'])
   for(const precision of [[1,2],[2,4],[4,6]])
    for(const fraction of [[0,0],[0,2],[2,4]])options.push({roundingPriority,minimumSignificantDigits:precision[0],maximumSignificantDigits:precision[1],minimumFractionDigits:fraction[0],maximumFractionDigits:fraction[1]});
  for(const useGrouping of [false,'auto','always','min2'])
   for(const minimumIntegerDigits of [1,5,10])options.push({useGrouping,minimumIntegerDigits});
  for(const trailingZeroDisplay of ['auto','stripIfInteger'])
   for(const minimumFractionDigits of [2,6])options.push({trailingZeroDisplay,minimumFractionDigits});
  options.push({roundingIncrement:0},{roundingIncrement:3},{roundingIncrement:10000},{roundingIncrement:5,maximumFractionDigits:2},{roundingIncrement:5,minimumSignificantDigits:3},{roundingIncrement:5,minimumFractionDigits:2,maximumFractionDigits:2,roundingPriority:'morePrecision'},{minimumSignificantDigits:3,minimumFractionDigits:101});
  const unique=[...new Map(options.map(option=>[JSON.stringify(option),option])).values()];
  const reports=[];
  const run=(locale,option)=>{
   const report={locale,options:option};
   try{report.resolved=getFormatter(locale,option).resolvedOptions();}catch(error){report.error=error.name;}
   report.values=input.map(value=>{try{return formatNumberValue(value,locale,option);}catch(error){return {error:error.name};}});
   reports.push(report);
  };
  for(const locale of ['en-US','de-DE','fr-FR','hi-IN','tr','so','ar-EG','fa'])for(const option of unique)run(locale,option);
  for(const locale of ['es-ES','pt-PT','pl'])for(const option of unique.filter(option=>'useGrouping' in option))run(locale,option);
  for(const locale of ['en-US-u-nu-arab','ar-EG-u-nu-latn'])for(const numberingSystem of ['latn','arab','wxyz','LATN','abcd-efgh'])run(locale,{numberingSystem});
  return {input_bits:input.map(value=>value===null?null:bits(value)),input_decimal:input.map(value=>value===null?null:Object.is(value,-0)?"-0":String(value)),reports};
 });
 const output={browser:await browser.version(),source_only:true,scope:'Explicit standard decimal/percent formatting, numeric digit/group/sign/rounding options. Currency, unit and alternate notation remain separate gates.',sources,...result};
 await fs.writeFile(path.join(root,'tests/fixtures/number-options-browser.json'),JSON.stringify(output,null,2)+'\n');
 console.log(JSON.stringify({browser:output.browser,reports:output.reports.length,values:output.input_bits.length*output.reports.length}));
}finally{await browser?.close();await new Promise(resolve=>server.close(resolve));}
