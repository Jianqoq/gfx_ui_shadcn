// Independent frozen Base UI default-percent helper. Never used by production Rust.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'node:http';
import assert from 'node:assert/strict';
import {chromium} from 'playwright-core';
const repo=path.resolve(import.meta.dirname,'..');
const paths=[
 'reference/node_modules/@base-ui/react/utils/formatNumber.mjs',
 'reference/node_modules/@base-ui/react/utils/stringifyLocale.mjs',
 'upstream/cldr/number-locales.json',
 'reference/capture-progress-locale.mjs',
 'reference/package-lock.json',
];
const sources=Object.fromEntries(await Promise.all(paths.map(async file=>[
 file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex'),
])));
const helper=path.join(repo,'reference/node_modules/@base-ui/react/utils');
const server=createServer(async(req,res)=>{
 try{
  if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>Official percent helper</title>');return;}
  const file=paths.slice(0,2).find(file=>req.url==='/'+path.basename(file)); assert.ok(file);
  res.setHeader('Content-Type','text/javascript'); res.end(await fs.readFile(path.join(helper,path.basename(file))));
 }catch(error){res.statusCode=404;res.end(String(error));}
});
let browser;
try{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({locale:'en-US'});
 await page.goto('http://127.0.0.1:'+server.address().port);
 const locales=JSON.parse(await fs.readFile(path.join(repo,'upstream/cldr/number-locales.json'),'utf8'));
 const reports=await page.evaluate(async(locales)=>{
  const {formatNumberValue,getFormatter}=await import('/formatNumber.mjs');
  const values=[null,-0,0,NaN,Infinity,-Infinity,-1234567.5,-1234.5,-1.5,-.5,.49999999999999994,.5,1.5,2.5,99.999,100,1234.5,1234567.5,1e21,-1e21,Number.MAX_VALUE,Number.MIN_VALUE,-Number.MIN_VALUE];
  const bits=value=>{const data=new DataView(new ArrayBuffer(8));data.setFloat64(0,value);return data.getBigUint64(0).toString(16).padStart(16,'0');};
  const records=[];
  const run=locale=>{
   const record={locale};
   try{
    const resolved=getFormatter(locale,{style:'percent'}).resolvedOptions();
    record.supported=Intl.NumberFormat.supportedLocalesOf(locale).length>0;
    record.resolved_locale=resolved.locale; record.numbering_system=resolved.numberingSystem;
   }catch(error){record.resolution_error=error.name;}
   record.values=values.map(value=>{
    const scaled=value===null?null:value/100;
    const sample={bits:value===null?null:bits(value),scaled:scaled===null?null:String(scaled)};
    try{sample.text=formatNumberValue(value,locale);}
    catch(error){sample.error=error.name;}
    return sample;
   });
   records.push(record);
  };
  locales.forEach(run);
  for(const locale of ['en-US','de-DE','fr-FR','hi-IN','ar-EG','fa','ur','bn','tr','so','hy','sv-SE','ps','ks','he','es-ES','pt-PT','pl']){
   run(locale);
   for(const system of Intl.supportedValuesOf('numberingSystem'))run(locale+'-u-nu-'+system);
  }
  for(const locale of [['zz-ZZ','de-DE'],['en-US','de-DE'],['en-US','bad_locale'],['abcde-US','de-DE'],['en-t-abcde','de-DE'],'bad_locale','','en-u-nu-wxyz','ar-EG-u-nu-wxyz'])run(locale);
  return records;
 },locales);
 const output={browser:await browser.version(),source_only:true,scope:'Untouched Base UI formatNumberValue without explicit format options. Full Intl options remain a separate gate.',sources,reports};
 await fs.writeFile(path.join(repo,'tests/fixtures/progress-locale-browser.json'),JSON.stringify(output,null,2)+'\n');
 console.log(JSON.stringify({reports:reports.length,values:reports.reduce((n,r)=>n+r.values.length,0),browser:output.browser}));
}finally{await browser?.close();await new Promise(resolve=>server.close(resolve));}
