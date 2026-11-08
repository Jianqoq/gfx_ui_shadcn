// The pinned official helper, without native formatting code or replacement Intl hooks.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'node:http';
import {chromium} from 'playwright-core';
const root=path.resolve(import.meta.dirname,'..');
const files=['reference/node_modules/@base-ui/react/utils/formatNumber.mjs','reference/node_modules/@base-ui/react/utils/stringifyLocale.mjs','reference/capture-number-currency.mjs','reference/package-lock.json'];
const sources=Object.fromEntries(await Promise.all(files.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(root,file))).digest('hex')])));
const server=createServer(async(req,res)=>{
 try{
  if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>Official currency options</title>');return;}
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
  const input=[null,-0,0,NaN,Infinity,-Infinity,Number.MAX_VALUE,Number.MIN_VALUE,-Number.MIN_VALUE,-1e21,1e21,-1234567.89,1234567.89,-1234.56789,1234.56789,-9.995,9.995,-2.5,2.5,-1,1,1.01,1.5,2,3,4,5,11,21,101,.49999999999999994,.000123456,10.005,123.4567,1000,10000,1.0001];
  const bits=value=>{const data=new DataView(new ArrayBuffer(8));data.setFloat64(0,value);return data.getBigUint64(0).toString(16).padStart(16,'0');};
  const options=[];
  for(const currency of ['USD','EUR','CAD','JPY','KWD','CLF','PTE','XXX','ZZZ'])
   for(const currencyDisplay of ['symbol','narrowSymbol','code','name'])
    for(const currencySign of ['standard','accounting'])options.push({style:'currency',currency,currencyDisplay,currencySign});
  for(const currency of ['USD','JPY','KWD'])
   for(const digits of [{maximumFractionDigits:0},{maximumFractionDigits:1},{minimumFractionDigits:4},{minimumSignificantDigits:1,maximumSignificantDigits:3},{roundingIncrement:5},{roundingIncrement:25,minimumFractionDigits:2,maximumFractionDigits:2},{trailingZeroDisplay:'stripIfInteger'}])
    for(const currencyDisplay of ['symbol','name'])options.push({style:'currency',currency,currencyDisplay,...digits});
  for(const signDisplay of ['auto','always','never','exceptZero','negative'])
   for(const currencySign of ['standard','accounting'])options.push({style:'currency',currency:'USD',currencySign,signDisplay,maximumFractionDigits:0});
  for(const currency of ['usd','','US','USDD','12$','éU1']){
   options.push({style:'currency',currency});
   options.push({style:'decimal',currency});
  }
  options.push({style:'currency'},{style:'currency',currency:'USD',minimumSignificantDigits:3,minimumFractionDigits:101});
  const unique=[...new Map(options.map(option=>[JSON.stringify(option),option])).values()];
  const reports=[];
  for(const locale of ['en-US','de-DE','fr-FR','hi-IN','ar-EG','fa','ja-JP','pt-PT','ru','pl','sv','zh-CN','bn','he','ml','mr','gu-u-nu-gujr','te-u-nu-telu']){
   for(const option of unique){
    const row={locale,options:option};
    try{row.resolved=getFormatter(locale,option).resolvedOptions();}catch(error){row.error=error.name;}
    row.values=input.map(value=>{try{return formatNumberValue(value,locale,option);}catch(error){return {error:error.name};}});
    reports.push(row);
   }
  }
  return {input_bits:input.map(value=>value===null?null:bits(value)),input_decimal:input.map(value=>value===null?null:Object.is(value,-0)?'-0':String(value)),reports};
 });
 const output={browser:await browser.version(),source_only:true,scope:'Standard currency style, display, sign, currency digit defaults and explicit precision. Unit and alternate notation remain open.',sources,...result};
 await fs.writeFile(path.join(root,'tests/fixtures/number-currency-browser.json'),JSON.stringify(output,null,2)+'\n');
 console.log(JSON.stringify({browser:output.browser,reports:output.reports.length,values:output.input_bits.length*output.reports.length}));
}finally{await browser?.close();await new Promise(resolve=>server.close(resolve));}
