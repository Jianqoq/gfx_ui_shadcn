// Drive the same actual Windows UIA operations against the compiled native fixture.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {spawn,execFile} from "node:child_process";
import {promisify,isDeepStrictEqual} from "node:util";
const root=path.resolve(import.meta.dirname,".."),run=promisify(execFile);
const file=path.join(root,"tests/fixtures/native-select-uia-browser.json");
const oracle=JSON.parse(await fs.readFile(file,"utf8"));
for(const [field,name] of [["case_sha256","tests/fixtures/native-select-cases.json"],["source_sha256","upstream/base/native-select.tsx"],["host_sha256","reference/native-selects.tsx"],["driver_sha256","reference/windows-uia.ps1"],["capture_sha256","reference/capture-native-select-uia.mjs"]])assert.equal(oracle[field],createHash("sha256").update(await fs.readFile(path.join(root,name))).digest("hex"),field);
const exe=process.env.SHADCN_NATIVE_EXE||path.join(process.env.CARGO_TARGET_DIR||path.join(root,"target"),"release/examples/native_selects.exe");
const reports=[],differences=[];
const filterIndex=process.argv.indexOf("--scene");
const filter=filterIndex<0?null:new RegExp(process.argv[filterIndex+1]);
for(const scene of oracle.reports.filter(scene=>!filter||filter.test(scene.name))) {
 const env={...process.env,SHADCN_STYLE:"nova",SHADCN_MODE:"light",SHADCN_NATIVE_SELECT:scene.spec.name};
 for(const name of ["SHADCN_CAPTURE","SHADCN_NATIVE_POPUP","SHADCN_NATIVE_KEYS","SHADCN_NATIVE_POINTER","SHADCN_NATIVE_SCROLL"])delete env[name];
 const child=spawn(exe,[],{cwd:root,env,stdio:"ignore"});
 const exited=new Promise(resolve=>child.once("exit",resolve));
 const uia=async op=>{
  assert.equal(child.exitCode,null,"native fixture exited early");
  return JSON.parse((await run("powershell.exe",["-NoProfile","-NonInteractive","-File",path.join(root,"reference/windows-uia.ps1"),"-TargetProcessId",String(child.pid),"-Action",op.action,...(op.target?["-TargetName",op.target]:[])],{timeout:15000,maxBuffer:1024*1024,windowsHide:true})).stdout);
 };
 const read=async()=>{
  const until=performance.now()+10000;let error;
  do{try{const r=await uia({action:"inspect"});if(r.native)return r;}catch(e){error=e;}await new Promise(r=>setTimeout(r,20));}while(performance.now()<until);
  throw error||new Error("native semantic fixture data is not available");
 };
 const state=r=>({value:r.native.value,index:r.native.index,values:r.native.values,events:r.native.popup_events.map((event,index)=>({...event,input_focused:r.native.input_focus_events[index]})),open:r.owner.expansion==="Expanded",caption:r.owner.value??"",input_focused:r.native.input_focused,
  focus:{owner:r.owner.focused,options:r.children.filter(c=>["ControlType.ListItem","ControlType.MenuItem"].includes(c.type)).map(c=>({name:c.name,focusable:c.focusable,focused:c.focused}))}});
 try {
  await read();const phases=[];
  for(const phase of scene.phases) {
   const result=phase.op.action==="initial"?{ok:true}:await uia(phase.op);
   if(result.ok!==phase.result.ok)differences.push({scene:scene.name,op:phase.op,field:"action",actual:result,expected:phase.result});
   const until=performance.now()+3000;let found,platform;
   do{platform=await read();found=state(platform);if(isDeepStrictEqual(found,phase.state))break;}while(performance.now()<until);
   for(const [field,expected] of Object.entries(phase.state)) {
    if(!isDeepStrictEqual(found[field],expected))differences.push({scene:scene.name,op:phase.op,field,actual:found[field],expected});
   }
   if(!scene.spec.multiple&&!phase.state.open)assert.equal(platform.children.length,0,"closed native popup must not become an on-screen UIA list");
   phases.push({op:phase.op,state:found,platform,result});
  }
  reports.push({name:scene.name,phases});console.log(`Windows UIA native scene captured: ${scene.name}`);
 } finally {child.kill();await exited;}
}
await fs.mkdir(path.join(root,"artifacts"),{recursive:true});
const reportName=filter?"native-select-uia-filtered-comparison.json":"native-select-uia-comparison.json";
await fs.writeFile(path.join(root,"artifacts",reportName),JSON.stringify({reports,differences,scene_filter:filter?.source??null,capture_completed:true,all_assertions_completed:differences.length===0,reference_sha256:createHash("sha256").update(await fs.readFile(file)).digest("hex"),full_component_parity:false},null,2)+"\n");
console.log(`${reports.length} real Windows UIA native scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} transaction states; ${differences.length} differences`);
assert.equal(differences.length,0,`Windows UIA conformance differences remain; see artifacts/${reportName}`);
