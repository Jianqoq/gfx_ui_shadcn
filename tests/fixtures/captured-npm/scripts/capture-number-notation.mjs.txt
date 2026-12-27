// Capture the unchanged pinned Base UI formatter; no replacement Intl hooks.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'node:http';
import {chromium} from 'playwright-core';
const root=path.resolve(import.meta.dirname,'..');
const files=['reference/node_modules/@base-ui/react/utils/formatNumber.mjs','reference/node_modules/@base-ui/react/utils/stringifyLocale.mjs','reference/capture-number-notation.mjs','reference/package-lock.json'];
const sources=Object.fromEntries(await Promise.all(files.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(root,file))).digest('hex')])));
const server=createServer(async(req,res)=>{try{
 if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>Official notation</title>');return;}
 const file=files.slice(0,2).find(file=>req.url==='/'+path.basename(file));if(!file)throw Error('Unknown module');
 res.setHeader('Content-Type','text/javascript');res.end(await fs.readFile(path.join(root,file)));
}catch(e){res.statusCode=404;res.end(String(e));}});
let browser;
try{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({locale:'en-US'});await page.goto('http://127.0.0.1:'+server.address().port);
 const result=await page.evaluate(async()=>{
  const {formatNumberValue,getFormatter}=await import('/formatNumber.mjs');
  const input=[null,-0,0,NaN,Infinity,-Infinity,Number.MAX_VALUE,Number.MIN_VALUE,-Number.MIN_VALUE,-1e21,1e21,-1234567.89,1234567.89,-999999.5,999999.5,-999.999,999.999,-99.999,99.999,-9.999,9.999,-1,1,1.01,1.5,2,3,5,11,21,101,999,1000,10000,1000000,1200000,.000123456,.0000000012345,.49999999999999994,10.005,999499.9,999500];
  const bits=n=>{const view=new DataView(new ArrayBuffer(8));view.setFloat64(0,n);return view.getBigUint64(0).toString(16).padStart(16,'0');};
  const modes=[{notation:'standard'},{notation:'scientific'},{notation:'engineering'},{notation:'compact'},{notation:'compact',compactDisplay:'long'}],options=[];
  for(const mode of modes)for(const style of [
   {},{style:'percent'},{style:'currency',currency:'USD'},{style:'currency',currency:'USD',currencyDisplay:'name'},
   {style:'currency',currency:'JPY'},{style:'currency',currency:'KWD',currencyDisplay:'code'},
   {style:'currency',currency:'CAD',currencyDisplay:'narrowSymbol'},{style:'currency',currency:'USD',currencySign:'accounting'},
   {style:'unit',unit:'meter',unitDisplay:'long'}])options.push({...mode,...style});
  for(const mode of modes.slice(1))for(const digits of [
   {minimumFractionDigits:2},{maximumFractionDigits:0},{minimumSignificantDigits:3},{maximumSignificantDigits:3},
   {minimumFractionDigits:2,maximumFractionDigits:2,roundingIncrement:25},
   {minimumFractionDigits:1,maximumFractionDigits:3,minimumSignificantDigits:2,maximumSignificantDigits:3,roundingPriority:'morePrecision'},
   {minimumFractionDigits:2,trailingZeroDisplay:'stripIfInteger'},{roundingIncrement:5}
  ])options.push({...mode,...digits});
  for(const notation of ['scientific','engineering','compact'])for(const roundingMode of ['ceil','floor','expand','trunc','halfCeil','halfFloor','halfExpand','halfTrunc','halfEven'])options.push({notation,roundingMode,maximumFractionDigits:1});
  for(const notation of ['scientific','engineering','compact'])for(const signDisplay of ['auto','always','never','exceptZero','negative'])options.push({notation,signDisplay,compactDisplay:'long'});
  for(const notation of ['scientific','engineering','compact'])for(const useGrouping of ['auto','always',false,'min2'])options.push({notation,useGrouping,minimumIntegerDigits:10});
  for(const notation of ['scientific','engineering','compact'])for(const numberingSystem of ['latn','arab'])options.push({notation,numberingSystem});
  options.push({notation:'compact',style:'currency',currency:'PTE'},{notation:'scientific',minimumSignificantDigits:3,minimumFractionDigits:101});
  const unique=[...new Map(options.map(o=>[JSON.stringify(o),o])).values()],reports=[];
  for(const locale of ['en-US','fr-FR','de-DE','sv','ar-EG','fa','hi','bn','ja','zh','ru','pl','my','si','sw-CD','te-u-nu-telu'])for(const option of unique){
   const row={locale,options:option};
   try{row.resolved=getFormatter(locale,option).resolvedOptions();}catch(e){row.error=e.name;}
   row.values=input.map(value=>{try{return formatNumberValue(value,locale,option);}catch(e){return {error:e.name};}});reports.push(row);
  }
  return {input_bits:input.map(n=>n===null?null:bits(n)),input_decimal:input.map(n=>n===null?null:Object.is(n,-0)?'-0':String(n)),reports};
 });
 const output={browser:await browser.version(),source_only:true,sources,...result};
 await fs.writeFile(path.join(root,'tests/fixtures/number-notation-browser.json'),JSON.stringify(output,null,2)+'\n');
 console.log(JSON.stringify({browser:output.browser,configs:result.reports.length,values:result.reports.length*result.input_bits.length}));
}finally{await browser?.close();await new Promise(resolve=>server.close(resolve));}
