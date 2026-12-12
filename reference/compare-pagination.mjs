// Compare real native and official browser captures, preserving CSS's 1/64px quantization.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
const artifacts = path.resolve(process.argv[2] || path.join(import.meta.dirname, "../artifacts"));
const read = async file => JSON.parse(await fs.readFile(path.join(artifacts, file), "utf8"));
const key = node => `${node.viewport}/${node.id}`;

for (const [style, suffix] of [["nova", ""], ["vega", "-vega"]]) {
  const native = await read(`native-pagination${suffix}-metrics.json`);
  const browser = await read(`browser-pagination-${style}-metrics.json`);
  const ranges = await read(`browser-pagination-${style}-ranges.json`);
  const links = browser.filter(node => node.slot === "pagination-link" &&
    /^light-(pages|size)-/.test(node.id)).map(node => ({ ...node, viewport: 1040 }));
  assert.equal(links.length, 13);
  for (const viewport of [1040, 600, 640]) {
    assert.equal(ranges.filter(node => node.viewport === viewport).length, 8);
  }
  const expected = new Map([...links, ...ranges].map(node => [key(node), node]));
  assert.equal(expected.size, 37);
  assert.equal(native.length, expected.size);
  let maximum = 0;
  for (const node of native) {
    const id = key(node);
    const reference = expected.get(id);
    assert.ok(reference, id);
    expected.delete(id);
    assert.equal(node.role.toLowerCase(), reference.role, id);
    assert.equal(node.current === true, reference.current === "page", id);
    if (node.name === null && reference.name === null) {
      assert.deepEqual(node.captions, [reference.text], id);
    } else {
      assert.equal(node.name, reference.name ?? reference.text, id);
    }
    for (const field of ["x", "y", "width", "height"]) {
      const delta = Math.abs(node[field] - reference[field]);
      assert.ok(Number.isFinite(node[field]) && delta < 0.05,
        `${style} ${id} ${field}: native=${node[field]}, browser=${reference[field]}`);
      maximum = Math.max(maximum, delta);
    }
  }
  console.log(`${style}: ${native.length} paired parts, maximum position/size difference ${maximum.toFixed(6)} logical px`);
}
