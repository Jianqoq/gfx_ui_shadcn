// Freeze the untouched Base UI helper; this is evidence, never a production formatter.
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
 'reference/capture-number-defaults.mjs',
 'reference/package-lock.json',
];
const sources=Object.fromEntries(await Promise.all(paths.map(async file=>[
 file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex'),
])));
const helper=path.join(repo,'reference/node_modules/@base-ui/react/utils');
const server=createServer(async(req,res)=>{
 try{
  if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>Official numeric helper</title>');return;}
  const file=paths.slice(0,2).find(file=>req.url==='/'+path.basename(file));
  assert.ok(file);
  res.setHeader('Content-Type','text/javascript');
  res.end(await fs.readFile(path.join(helper,path.basename(file))));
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
  const {formatNumber}=await import('/formatNumber.mjs');
  const {getFormatter}=await import('/formatNumber.mjs');
  const values=[-1234567.8915,-0,0,0.0005,1.2345,1234.5,1234567.8915,1e21];
  const bits=value=>{const data=new DataView(new ArrayBuffer(8));data.setFloat64(0,value);return data.getBigUint64(0).toString(16).padStart(16,'0');};
  const records=[];
  const run=locale=>{
   try{
    const resolved=getFormatter(locale).resolvedOptions();
    records.push({locale,supported:Intl.NumberFormat.supportedLocalesOf(locale).length>0,resolved_locale:resolved.locale,numbering_system:resolved.numberingSystem,
     values:values.map(value=>({bits:bits(value),text:formatNumber(value,locale)}))});
   }catch(error){records.push({locale,error:error.name});}
  };
  // Full official locale index; digit systems cover different punctuation, bidi and grouping.
  locales.forEach(run);
  for(const locale of ['en-US','de-DE','fr-FR','hi-IN','ar-EG','fa','ur','bn','th','zh-TW','sv-SE','da','fi','ps','ks','he','es-ES','pt-PT','pl']){
   for(const system of Intl.supportedValuesOf('numberingSystem'))run(locale+'-u-nu-'+system);
  }
  for(const locale of [['zz-ZZ','en-US'],['en-US','de-DE'],['zz-ZZ','fr-FR'],['abcde-US','de-DE'],['abcdefgh','en-US'],['en-US','abcde_INVALID'],['en-t-abcde','de-DE'],['iw','en'],['sh','de'],['en-US','bad_locale'],'bad_locale','', 'en-u-nu-wxyz','ar-EG-u-nu-wxyz'])run(locale);
  return records;
 },locales);
 const output={browser:await browser.version(),source_only:true,scope:'Untouched Base UI formatNumber helper: default decimal only. No explicit Intl options or component parity claim.',sources,reports};
 await fs.writeFile(path.join(repo,'tests/fixtures/number-defaults-browser.json'),JSON.stringify(output,null,2)+'\n');
 console.log(reports.length+' official default-decimal locale cases / '+reports.reduce((n,r)=>n+(r.values?.length||0),0)+' values');
}finally{await browser?.close();await new Promise(resolve=>server.close(resolve));}
