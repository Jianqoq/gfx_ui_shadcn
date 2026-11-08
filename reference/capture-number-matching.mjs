// Observe the unchanged pinned Base UI formatter's locale negotiation in real Chromium.
import fs from 'node:fs/promises';
import path from 'node:path';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {createServer} from 'node:http';
import {chromium} from 'playwright-core';
const root=path.resolve(import.meta.dirname,'..');
const numbers=process.argv[process.argv.indexOf('--numbers')+1];
if(!process.argv.includes('--numbers')||!numbers)throw Error('Pass --numbers <hash-verified CLDR numbers archive>');
const catalog=JSON.parse(execFileSync(process.env.PYTHON||'python',
 [path.join(root,'tools/generate_cldr_matching.py'),'--numbers',numbers,'--list-locales'],
 {encoding:'utf8',env:{...process.env,PYTHONUTF8:'1',PYTHONDONTWRITEBYTECODE:'1'}}));
const files=['reference/node_modules/@base-ui/react/utils/formatNumber.mjs','reference/node_modules/@base-ui/react/utils/stringifyLocale.mjs','reference/capture-number-matching.mjs','reference/package-lock.json','tools/generate_cldr_matching.py','tools/generate_number_symbols.py'];
const sources=Object.fromEntries(await Promise.all(files.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(root,p))).digest('hex')])));
const server=createServer(async(req,res)=>{try{
 if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>Official locale matching</title>');return;}
 const file=files.slice(0,2).find(p=>req.url==='/'+path.basename(p));if(!file)throw Error('Unknown module');
 res.setHeader('Content-Type','text/javascript');res.end(await fs.readFile(path.join(root,file)));
}catch(error){res.statusCode=404;res.end(String(error));}});
let browser,experimental;
try {
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 const url='http://127.0.0.1:'+server.address().port;
 const launch=args=>chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,args});
 browser=await launch([]);
 const page=await browser.newPage({locale:'en-US'});await page.goto(url);
 const result=await page.evaluate(async catalog=>{
  const {getFormatter,formatNumberValue}=await import('/formatNumber.mjs');
  const extras=['en-US','de-DE','fr-FR','zh-TW','zh-Hant-TW','az-Arab','sr-Arab','sr-Latn-ME','zh-Hans-TW','zh-Hant-CN','und-Arab','und-Latn','zz-ZZ','abcde-US',
   ['az-Arab','fr-FR'],['zh-Latn','de-DE'],['und','fr-FR'],['gsw-FR','de-DE'],['zz-ZZ','de-DE'],['en-AQ','fr-FR'],
   ['en-XX','de-DE'],['es-XX','fr-FR'],['sr-Arab','fr-FR'],['en-US','bad_locale'],['de','en--US'],'',
   'en-u-nu-arab','fr-CA-u-nu-latn','en-Latn-QQ-t-de-u-nu-arab-x-widget',[],['abcde-US','de-DE']];
  const requests=[...new Map([...catalog,...extras].map(locale=>[JSON.stringify(locale),locale])).values()];
  const input=[null,1234567.89,-0,1234.5,Infinity];
  const bits=n=>{const v=new DataView(new ArrayBuffer(8));v.setFloat64(0,n);return v.getBigUint64(0).toString(16).padStart(16,'0');};
  const reports=requests.flatMap(locale=>['lookup','best fit'].map(localeMatcher=>{
   const options={localeMatcher};const row={locale,options};
   try{row.resolved=getFormatter(locale,options).resolvedOptions();row.supported=Intl.NumberFormat.supportedLocalesOf(locale,options);}
   catch(error){row.error=error.name;}
   row.values=input.map(n=>{try{return formatNumberValue(n,locale,options);}catch(error){return {error:error.name};}});
   return row;
  }));
  return {input_decimal:[null,'1234567.89','-0','1234.5','Infinity'],input_bits:input.map(n=>n===null?null:bits(n)),reports};
 },catalog.locales);
 // Record why the pinned native policy uses Prefix for both accepted options.
 const requests=[['az-Arab','fr-FR'],['sr-Arab','fr-FR'],['zh-Latn','fr-FR']];
 const policies=async p=>p.evaluate(async requests=>{
  const {getFormatter}=await import('/formatNumber.mjs');
  return requests.map(locale=>['lookup','best fit'].map(localeMatcher=>getFormatter(locale,{localeMatcher}).resolvedOptions().locale));
 },requests);
 const standard=await policies(page);
 experimental=await launch(['--js-flags=--harmony-intl-best-fit-matcher']);
 const experimentalPage=await experimental.newPage({locale:'en-US'});await experimentalPage.goto(url);
 const enabled=await policies(experimentalPage);
 const output={browser:await browser.version(),source_only:true,sources,catalog:catalog.locales,catalog_integrity:catalog.integrity,
  policy_reference:{requests,standard,with_experimental_distance_flag:enabled},...result};
 await fs.writeFile(path.join(root,'tests/fixtures/number-matching-browser.json'),JSON.stringify(output,null,2)+'\n');
 console.log(JSON.stringify({browser:output.browser,locales:catalog.locales.length,reports:result.reports.length,values:result.reports.length*result.input_bits.length,policy_reference:output.policy_reference}));
}finally{await experimental?.close();await browser?.close();await new Promise(resolve=>server.close(resolve));}
