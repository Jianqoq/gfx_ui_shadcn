import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import postcss from 'postcss';
import {createHash} from 'node:crypto';
import {registryBaseCss} from './registry-base.mjs';
const root=new URL('../',import.meta.url);
const source=await fs.readFile(new URL('upstream/build/base-registry.ts',root),'utf8');
function rules(css){const rows=[];postcss.parse(css).walkAtRules('layer',layer=>{if(layer.params==='base')layer.walkRules(rule=>rows.push([rule.selector,rule.nodes.map(n=>n.toString()).join(';')]));});return rows;}
test('fixed official registry contains only component initialization defaults',async()=>{
 const manifest=JSON.parse(await fs.readFile(new URL('upstream/manifest.json',root),'utf8'));
 assert.equal(createHash('sha256').update(source).digest('hex'),manifest.supporting_sources['upstream/build/base-registry.ts']);
 assert.deepEqual(rules(registryBaseCss(source)),[['*','@apply border-border outline-ring/50'],['body','@apply bg-background text-foreground']]);
});
test('actual reference generation excludes website mobile active opacity and page layout rules',async()=>{
 const generated=await fs.readFile(new URL('reference/generated/reference.css',root),'utf8');
 assert.deepEqual(rules(generated),rules(registryBaseCss(source)));
});
