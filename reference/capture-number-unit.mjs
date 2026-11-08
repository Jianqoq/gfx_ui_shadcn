// Execute the unchanged pinned Base UI helper in the official browser.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'node:http';
import {chromium} from 'playwright-core';
const root=path.resolve(import.meta.dirname,'..');
const files=['reference/node_modules/@base-ui/react/utils/formatNumber.mjs','reference/node_modules/@base-ui/react/utils/stringifyLocale.mjs','reference/capture-number-unit.mjs','reference/package-lock.json'];
const sources=Object.fromEntries(await Promise.all(files.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(root,file))).digest('hex')])));
const server=createServer(async(req,res)=>{
 try{
  if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>Official units</title>');return;}
  const file=files.slice(0,2).find(file=>req.url==='/'+path.basename(file));if(!file)throw Error('Unknown module');
  res.setHeader('Content-Type','text/javascript');res.end(await fs.readFile(path.join(root,file)));
 }catch(e){res.statusCode=404;res.end(String(e));}
});
let browser;
try{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({locale:'en-US'});
 await page.goto('http://127.0.0.1:'+server.address().port);
 const result=await page.evaluate(async()=>{
  const {formatNumberValue,getFormatter}=await import('/formatNumber.mjs');
  const input=[null,-0,0,NaN,Infinity,-Infinity,Number.MAX_VALUE,Number.MIN_VALUE,-Number.MIN_VALUE,-1234567.89,1234567.89,-1,1,1.01,1.5,2,3,4,5,11,21,101,1000,10000,1.0001];
  const bits=value=>{const view=new DataView(new ArrayBuffer(8));view.setFloat64(0,value);return view.getBigUint64(0).toString(16).padStart(16,'0');};
  const simple='acre bit byte celsius centimeter day degree fahrenheit fluid-ounce foot gallon gigabit gigabyte gram hectare hour inch kilobit kilobyte kilogram kilometer liter megabit megabyte meter microsecond mile mile-scandinavian milliliter millimeter millisecond minute month nanosecond ounce percent petabyte pound second stone terabit terabyte week yard year'.split(' ');
  const compound=['meter-per-second','kilometer-per-hour','mile-per-hour','liter-per-kilometer','kilometer-per-liter','byte-per-second','meter-per-meter','percent-per-day','celsius-per-percent','fluid-ounce-per-hour','microsecond-per-nanosecond'];
  const options=[];
  for(const unit of [...simple,...compound])for(const unitDisplay of ['short','narrow','long'])options.push({style:'unit',unit,unitDisplay});
  for(const unit of ['meter','second','percent','byte-per-second'])for(const signDisplay of ['auto','always','never','exceptZero','negative'])for(const precision of [{maximumFractionDigits:0},{minimumFractionDigits:2},{maximumSignificantDigits:3},{minimumFractionDigits:2,maximumFractionDigits:2,roundingIncrement:25},{trailingZeroDisplay:'stripIfInteger',minimumFractionDigits:2}])options.push({style:'unit',unit,unitDisplay:'long',signDisplay,...precision});
  for(const unit of ['', 'Meter','meters','meter-per-second-per-hour','meter-per-','square-meter'])for(const style of ['decimal','unit'])options.push({style,unit});
  options.push({style:'unit'},{style:'decimal',unit:'meter'},{style:'unit',unit:'meter',numberingSystem:'arab'});
  const reports=[];
  for(const locale of ['en-US','fr-FR','de-DE','ar','ru','pl','he','ja','bn','fa','te-u-nu-telu','ml']){
   for(const option of options){
    const row={locale,options:option};
    try{row.resolved=getFormatter(locale,option).resolvedOptions();}catch(e){row.error=e.name;}
    row.values=input.map(value=>{try{return formatNumberValue(value,locale,option);}catch(e){return {error:e.name};}});
    reports.push(row);
   }
  }
  return {input_bits:input.map(n=>n===null?null:bits(n)),input_decimal:input.map(n=>n===null?null:Object.is(n,-0)?'-0':String(n)),reports};
 });
 const output={browser:await browser.version(),source_only:true,sources,...result};
 await fs.writeFile(path.join(root,'tests/fixtures/number-unit-browser.json'),JSON.stringify(output,null,2)+'\n');
 console.log(JSON.stringify({browser:output.browser,reports:result.reports.length,values:result.reports.length*result.input_bits.length}));
}finally{await browser?.close();await new Promise(resolve=>server.close(resolve));}
