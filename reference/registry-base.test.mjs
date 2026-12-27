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

// Captures hash exact source bytes. Git must not silently store a normalized variant.
test('browser oracle inputs retain the exact bytes measured by their captures',async()=>{
 const {execFileSync}=await import('node:child_process');
 const inputs=new Set();
 for(const name of await fs.readdir(new URL('tests/fixtures/',root))){
  if(!name.endsWith('.json'))continue;
  const fixture=JSON.parse(await fs.readFile(new URL('tests/fixtures/'+name,root),'utf8'));
  for(const [file,digest] of Object.entries(fixture.sources??{})){
   const bytes=await fs.readFile(new URL(file,root));
   assert.equal(createHash('sha256').update(bytes).digest('hex'),digest,file);
   inputs.add(file);
  }
 }
 const names=[...inputs].sort();assert.ok(names.length>0);
 const attrs=execFileSync('git',['check-attr','-z','text','--',...names],{cwd:root,encoding:'utf8'}).split('\0');
 for(let i=0;i<attrs.length-1;i+=3)assert.equal(attrs[i+2],'unset',attrs[i]+' must be byte-pinned');
 const input=names.join('\n')+'\n';
 const raw=execFileSync('git',['hash-object','--no-filters','--stdin-paths'],{cwd:root,input,encoding:'utf8'});
 const stored=execFileSync('git',['hash-object','--stdin-paths'],{cwd:root,input,encoding:'utf8'});
 assert.equal(stored,raw,'Git filtering would change measured oracle inputs');
});

// Historical fixtures verify the captured bytes. A moved module must also fail
// here before the next browser run tries to import it or record its digest.
test('capture scripts can still read their Base UI modules', async () => {
  const directory = new URL('reference/', root);
  const modules = new Set();
  for (const name of await fs.readdir(directory)) {
    if (!name.endsWith('.mjs') || name.endsWith('.test.mjs')) continue;
    const script = await fs.readFile(new URL(name, directory), 'utf8');
    for (const [file] of script.matchAll(/node_modules\/@base-ui\/[\w./-]+\.m?js\b/g)) {
      modules.add(file);
    }
  }
  assert.ok(modules.size > 0);
  for (const file of modules) await fs.access(new URL(file, directory));
});
