import assert from "node:assert/strict";
import test from "node:test";
import {runtimeSurface} from "./check-exports.mjs";
test("barrel aliases and type-only exports preserve the real public names",()=>{
  assert.deepEqual(runtimeSurface('export {DirectionProvider,useDirection as useFlow,type DirectionProps} from "optional";export type {Hidden} from "other";'),{exports:["DirectionProvider","useFlow"],recipe_exports:[]});
});
test("private hooks stay private while public component aliases and recipes are recorded",()=>{
  assert.deepEqual(runtimeSurface('const buttonVariants=cva("x");function usePrivate(){};function Button(){};const Toaster=()=>null;export{Button as Action,Toaster,buttonVariants};'),{exports:["Action","Toaster","buttonVariants"],recipe_exports:["buttonVariants"]});
});
test("direct runtime declarations and default exports are not silently lost",()=>{
  assert.deepEqual(runtimeSurface('export const Manager=1;export function useManager(){};export class Provider{};export enum Mode{A};export default ()=>null;'),{exports:["Manager","Mode","Provider","default","useManager"],recipe_exports:[]});
});
test("unresolved star exports fail instead of declaring an empty public contract",()=>{
  assert.throws(()=>runtimeSurface('export * from "optional";'),/Star exports/);
});


test("reference generation covers every pinned component and public runtime export",async()=>{
  const fs=await import("node:fs/promises");
  const root=new URL("../",import.meta.url);
  const manifest=JSON.parse(await fs.readFile(new URL("upstream/manifest.json",root),"utf8"));
  for(const component of manifest.components){
    for(const style of ["nova","vega","components"]){
      const generated=await fs.readFile(new URL(`reference/generated/${style}/${component.name}.tsx`,root),"utf8");
      assert.deepEqual(runtimeSurface(generated).exports,[...component.exports].sort(),`${style}/${component.name}`);
    }
  }
});
