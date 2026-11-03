// Actual Windows UIA input against the untouched official component in an isolated browser.
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {execFile} from "node:child_process";
import {promisify} from "node:util";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const run=promisify(execFile),root=import.meta.dirname;
const cases=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/native-select-cases.json"),"utf8"));
const ops=(...items)=>items.map(([action,target])=>({action,...(target?{target}:{})}));
const scenes=[
 {name:"single",spec:"single-default",ops:ops(["expand"],["select","Banana"],["select","Banana"],["collapse"],["expand"],["select","Cherry"],["collapse"])},
 {name:"preview",spec:"single-default",ops:ops(["expand"],["key","ArrowDown"],["select","Cherry"],["collapse"])},
 {name:"hidden",spec:"hidden-first",ops:ops(["expand"],["select","Banana"],["collapse"])},
 {name:"managed",spec:"controlled",ops:ops(["expand"],["select","Cherry"],["collapse"])},
 {name:"frozen",spec:"controlled-frozen",ops:ops(["expand"],["select","Cherry"],["collapse"])},
 {name:"multiple",spec:"multiple",ops:ops(["select","Banana"],["select","Banana"],["remove","Cherry"],["select","Apple"])},
 {name:"invoke-single",spec:"single-default",ops:ops(["expand"],["invoke","Cherry"],["collapse"])},
 {name:"invoke-multiple",spec:"multiple",ops:ops(["invoke","Cherry"])},
 {name:"multiple-disabled",spec:"multiple-disabled",ops:ops(["select","Cherry"],["select","Cherry"])},
 {name:"focus-single",spec:"single-default",ops:ops(["focus"],["expand"],["focus","Cherry"],["focus","Banana"],["collapse"])},
 {name:"focus-preview",spec:"single-default",ops:ops(["expand"],["key","ArrowDown"],["focus","Cherry"],["collapse"])},
 {name:"focus-multiple",spec:"multiple",ops:ops(["focus","Cherry"],["focus","Banana"],["key","ArrowDown"])},
 {name:"focus-disabled",spec:"multiple-disabled",ops:ops(["focus","Apple"],["focus","Cherry"])},
 {name:"focus-multiple-owner",spec:"multiple",ops:ops(["focus"],["key","ArrowDown"],["key","ArrowDown"],["select","Apple"],["focus"])},
 {name:"focus-disabled-owner",spec:"multiple-disabled",ops:ops(["focus"],["key","ArrowDown"],["focus","Cherry"])},
 {name:"multiple-then-key",spec:"multiple",ops:ops(["select","Banana"],["key","ArrowDown"])},
 {name:"multiple-focus-select",spec:"multiple",ops:ops(["focus"],["select","Banana"])},
 {name:"multiple-baseline-reset",spec:"multiple",ops:ops(["focus"],["key","ArrowDown"],["mutate","value-__missing__"],["select","Banana"],["select","Cherry"])},
 {name:"multiple-after-blur",spec:"multiple",ops:ops(["focus"],["key","ArrowDown"],["mutate","blur"],["select","Cherry"])},
 {name:"multiple-after-removal",spec:"multiple",ops:ops(["focus"],["key","ArrowDown"],["mutate","remove-b"],["select","Cherry"])}
];
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:false,args:["--force-renderer-accessibility=complete","--enable-features=UiaProvider"]});
 const browserSession=await browser.newBrowserCDPSession();const version=await browserSession.send("Browser.getVersion");
 const pid=(await browserSession.send("SystemInfo.getProcessInfo")).processInfo.find(p=>p.type==="browser").id;
 const uia=async action=>JSON.parse((await run("powershell.exe",["-NoProfile","-NonInteractive","-File",path.join(root,"windows-uia.ps1"),"-TargetProcessId",String(pid),"-Action",action.action,...(action.target?["-TargetName",action.target]:[])],{timeout:15000,maxBuffer:1024*1024,windowsHide:true})).stdout);
 const reports=[];
 for(const scene of scenes) {
  console.log(`UIA browser scene: ${scene.name}`);
  const spec=cases.find(s=>s.name===scene.spec),page=await browser.newPage({viewport:{width:760,height:540}});
  await page.goto(`http://127.0.0.1:4185/?scene=native-selects&style=nova&mode=light&case=${spec.name}`,{waitUntil:"load"});try {await page.locator("select").waitFor();} catch(error) { console.log(JSON.stringify({scene:scene.name,url:page.url(),body:await page.locator("body").innerText()}));throw error;}await page.evaluate(()=>document.fonts.ready);await page.bringToFront();
  const cdp=await page.context().newCDPSession(page);await cdp.send("Accessibility.getFullAXTree");
  await page.locator("select").evaluate(s=>{window.__uiaEvents=[];for(const kind of ["input","change"])s.addEventListener(kind,()=>window.__uiaEvents.push({kind,value:s.value,index:s.selectedIndex,values:[...s.selectedOptions].map(o=>o.value),open:s.matches(":open"),input_focused:document.activeElement===s}));s.blur();});
  const phases=[];
  const record=async(action,result)=>{
   await page.evaluate(async()=>{await Promise.all(document.getAnimations().map(a=>a.finished));await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});
   const state=await page.locator("select").evaluate(s=>({value:s.value,index:s.selectedIndex,values:[...s.selectedOptions].map(o=>o.value),open:s.matches(":open"),input_focused:document.activeElement===s,events:window.__uiaEvents}));
   const tree=await cdp.send("Accessibility.getFullAXTree");state.caption=tree.nodes.find(n=>!n.ignored&&n.role?.value==="combobox")?.value?.value??"";
   const platform=await uia({action:"inspect"});
   state.focus={owner:platform.owner.focused,options:platform.children.filter(c=>["ControlType.ListItem","ControlType.MenuItem"].includes(c.type)).map(c=>({name:c.name,focusable:c.focusable,focused:c.focused}))};
   phases.push({op:action,state,platform,result});
  };
  await record({action:"initial"},{ok:true});
  for(const op of scene.ops){
   let result;
   if(op.action==="key"){await page.keyboard.press(op.target);result={ok:true};}
   else if(op.action==="mutate"){
    await page.locator("select").evaluate((s,command)=>{
     if(command==="value-__missing__")s.value="__missing__";
     else if(command==="blur")s.blur();
     else if(command==="remove-b")s.querySelector('[data-testid="b"]').remove();
     else throw new Error("Unsupported fixture mutation");
    },op.target);result={ok:true};
   }else result=await uia(op);
   await record(op,result);
  }
  reports.push({name:scene.name,spec,phases});await page.close();
 }
 const hash=async file=>createHash("sha256").update(await fs.readFile(path.join(root,file))).digest("hex");
 const result={browser:version,case_sha256:await hash("../tests/fixtures/native-select-cases.json"),source_sha256:await hash("../upstream/base/native-select.tsx"),host_sha256:await hash("native-selects.tsx"),driver_sha256:await hash("windows-uia.ps1"),capture_sha256:await hash("capture-native-select-uia.mjs"),reports};
 await fs.writeFile(path.join(root,"../tests/fixtures/native-select-uia-browser.json"),JSON.stringify(result,null,2)+"\n");
 console.log(`${reports.length} real Windows UIA browser scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);

} finally {await browser?.close();await server.close();}
