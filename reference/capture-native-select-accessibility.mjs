// Preserve the complete logical tree, independently of native popup paint visibility.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const cases=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/native-select-cases.json"),"utf8"));
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const version=await (await browser.newBrowserCDPSession()).send("Browser.getVersion");
 const reports=[];
 for(const spec of cases) {
  const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:1});
  const cdp=await page.context().newCDPSession(page);
  await page.goto(`http://127.0.0.1:4185/?scene=native-selects&style=nova&mode=light&case=${spec.name}`,{waitUntil:"load"});
  await page.locator("select").waitFor();await page.evaluate(()=>document.fonts.ready);
  const phases=[];
  const record=async op=>{
   const {nodes}=await cdp.send("Accessibility.getFullAXTree");
   const index=new Map(nodes.map(n=>[n.nodeId,n]));
   const owner=nodes.find(n=>!n.ignored&&["combobox","listbox"].includes(n.role?.value));
   assert(owner);
   const project=async id=>{
    const n=index.get(id),children=(await Promise.all((n.childIds??[]).map(project))).flat();
    if(n.ignored)return children;
    const properties=Object.fromEntries((n.properties??[]).map(p=>[p.name,p.value.value]));
    let key=null;
    if(n.backendDOMNodeId){const {node}=await cdp.send("DOM.describeNode",{backendNodeId:n.backendDOMNodeId});const at=node.attributes?.indexOf("data-testid");if(at>=0)key=node.attributes[at+1];}
    return [{role:n.role.value,key,name:n.name?.value??"",disabled:properties.disabled??false,selected:properties.selected??null,focusable:properties.focusable??false,children}];
   };
   phases.push({op,tree:(await project(owner.nodeId))[0]});
  };
  await record("initial");
  // Native properties keep the original component and children; no replacement implementation.
  await page.locator("select").evaluate(s=>{s.multiple=true;});
  await record("multiple-owner");
  if(spec.nodes.some(n=>n.id==="b")){
   await page.locator('[data-testid="b"]').evaluate(n=>n.remove());
   await record("remove-b");
  }
  await page.locator("select").evaluate(s=>{s.multiple=false;});
  await record("single-owner");
  reports.push({name:spec.name,phases});await page.close();
 }
 const hash=async file=>createHash("sha256").update(await fs.readFile(path.join(root,file))).digest("hex");
 const output={browser:version,case_sha256:await hash("../tests/fixtures/native-select-cases.json"),source_sha256:await hash("../upstream/base/native-select.tsx"),host_sha256:await hash("native-selects.tsx"),capture_sha256:await hash("capture-native-select-accessibility.mjs"),reports};
 await fs.writeFile(path.join(root,"../tests/fixtures/native-select-accessibility-browser.json"),JSON.stringify(output,null,2)+"\n");
 console.log(`${reports.length} actual browser logical accessibility scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
} finally {await browser?.close();await server.close();}
