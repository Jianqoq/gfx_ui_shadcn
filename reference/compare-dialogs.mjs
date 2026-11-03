// Real native geometry versus the pinned official installed Dialog, in all eight captures.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
const root = path.resolve(import.meta.dirname, "..");
const evidence = path.resolve(process.argv[2] || path.join(root, "docs/screenshots"));
const prefix = process.argv[3] || "native-dialog-parts";
const browser = JSON.parse(await fs.readFile(path.join(evidence, "browser-dialogs.json"), "utf8"));
let count = 0, maximum = 0;
for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
  const reference = browser.find(row => row.style === style && row.mode === mode);
  assert.ok(reference, `${style} ${mode}: official capture missing`);
  for (const narrow of [false, true]) {
    const suffix = narrow ? "-narrow" : "";
    const native = JSON.parse(await fs.readFile(path.join(evidence,
      `${prefix}-${style}-${mode}${suffix}.json`), "utf8"));
    const byId = new Map(reference[narrow ? "narrow" : "nodes"].filter(n => n.id).map(n => [n.id, n]));
    assert.equal(native.length, 9); assert.equal(new Set(native.map(n => n.id)).size, 9);
    assert.equal(native.find(n => n.id === "title").heading_level, 2);
    for (const node of native) {
      const expected = byId.get(node.id); assert.ok(expected, node.id);
      for (const key of ["x", "y", "width", "height"]) {
        assert.ok(Number.isFinite(node[key]));
        const delta = Math.abs(node[key] - expected[key]);
        assert.ok(delta < .02, `${style} ${mode}${suffix} ${node.id} ${key}: native=${node[key]}, browser=${expected[key]}`);
        maximum = Math.max(maximum, delta);
      }
      count++;
    }
  }
}
console.log(`${count} matched Dialog boxes; maximum delta ${maximum.toFixed(8)} logical px`);
