// Apply the same pinned official install transform without editing older oracle inputs.
import fs from 'node:fs/promises';
import path from 'node:path';
import {Project} from 'ts-morph';
import './generate.mjs';
const root=path.resolve(import.meta.dirname,'..'),generated=path.join(import.meta.dirname,'generated');
const {createStyleMap}=await import('./generated/create-style-map.mjs');
const {transformStyleMap}=await import('./generated/transform-style-map.mjs');
for(const style of ['nova','vega']){
 const map=createStyleMap(await fs.readFile(path.join(root,`upstream/styles/${style}.css`),'utf8'));
 const project=new Project({useInMemoryFileSystem:true});
 const source=project.createSourceFile('slider.tsx',await fs.readFile(path.join(root,'upstream/base/slider.tsx'),'utf8'));
 await transformStyleMap({sourceFile:source,styleMap:map});
 await fs.writeFile(path.join(generated,style,'slider.tsx'),source.getFullText());
}
await fs.writeFile(path.join(generated,'components/slider.tsx'),`import * as nova from '../nova/slider';\nimport * as vega from '../vega/slider';\nexport const Slider=new URLSearchParams(location.search).get('style')==='vega'?vega.Slider:nova.Slider;\n`);
