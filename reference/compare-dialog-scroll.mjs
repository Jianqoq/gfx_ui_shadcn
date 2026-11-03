// Compare recorded actual native offsets to the pinned official browser, not fixture targets.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
const dir=path.resolve(process.argv[2] || path.join(import.meta.dirname,"../docs/screenshots"));
const browser=JSON.parse(await fs.readFile(path.join(dir,"browser-dialog-scroll.json"),"utf8"));
const cases={modal:"Modal",nonmodal:"NonModal",trap:"Trap",held:"Held","force-open":"ForceOpen"};
function text(value) {
  const match=/^Some\(Text\((.*)\)\)$/.exec(value);
  assert.ok(match,`actual native text value missing: ${value}`);
  return JSON.parse(match[1]);
}
let count=0, maximum=0;
for(const row of browser) {
  const native=JSON.parse(await fs.readFile(path.join(dir,`native-dialog-scroll-${cases[row.kind]}.json`),"utf8"));
  assert.deepEqual(native.points.map(p=>p.label),row.points.map(p=>p.label));
  for(const [i,p] of row.points.entries()) {
    const n=native.points[i];
    assert.equal(Number(text(n.document)),p.document,`${row.kind} ${p.label} document`);
    assert.equal(Number(text(n.inner)),p.inner,`${row.kind} ${p.label} inner`);
    // The retained exit deliberately samples native input at exit-start, before its animation
    // completes. All open/remounted popup geometry is compared after actual entry completion.
    if(p.label!=="held-unlocked")for(const key of ["x","y","width","height"]) {
      const delta=Math.abs(n.popup[key]-p.popup[key]);
      assert.ok(delta<.02,`${row.kind} ${p.label} ${key}: ${n.popup[key]} vs ${p.popup[key]}`);
      maximum=Math.max(maximum,delta);
    }
    count++;
  }
  const doc=native.nodes.find(n=>n.id==="document-offset");
  assert.equal(Number(text(doc.value)),row.closedDocument);
  const events=text(native.nodes.find(n=>n.id==="outside-log").value);
  assert.deepEqual([...events.matchAll(/complete:(true|false);/g)].map(m=>m[1]==="true"),row.state.complete);
  assert.deepEqual([...events.matchAll(/(open|close):([^;]+);/g)].map(m=>({open:m[1]==="open",reason:m[2]})),
    row.state.events.map(e=>({open:e.open,reason:e.reason})));
}
console.log(`${browser.length} native/browser scroll cases; ${count} actual offset pairs; max open popup delta ${maximum.toFixed(8)} logical px`);
