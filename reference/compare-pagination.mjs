// Compare real native and official browser captures, preserving CSS's 1/64px quantization.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
const root=path.resolve(import.meta.dirname,"..");
const artifacts=path.resolve(process.argv[2]||path.join(root,"artifacts"));
for(const [style,suffix] of [["nova",""],["vega","-vega"]]) {
  const native=JSON.parse(await fs.readFile(path.join(artifacts,`native-pagination${suffix}-metrics.json`),"utf8"));
  const browser=JSON.parse(await fs.readFile(path.join(artifacts,`browser-pagination-${style}-metrics.json`),"utf8"));
  const byId=new Map(browser.filter(n=>n.id).map(n=>[n.id,n]));
  assert.equal(native.length,13);assert.equal(new Set(native.map(n=>n.id)).size,13);
  let maximum=0;
  for(const node of native) {
    const reference=byId.get(node.id);assert.ok(reference,node.id);
    assert.equal(node.role,"Button");assert.equal(node.current===true,reference.current==="page");
    for(const field of ["x","y","width","height"]) {
      assert.ok(Number.isFinite(node[field]));const delta=Math.abs(node[field]-reference[field]);
      assert.ok(delta<.05,`${style} ${node.id} ${field}: native=${node[field]}, browser=${reference[field]}`);
      maximum=Math.max(maximum,delta);
    }
  }
  console.log(`${style}: ${native.length} native/browser links, maximum position/size difference ${maximum.toFixed(6)} logical px`);
}
