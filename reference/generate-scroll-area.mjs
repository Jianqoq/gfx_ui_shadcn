// Use the same pinned official install transform without changing any earlier capture's inputs.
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
 const source=project.createSourceFile('scroll-area.tsx',await fs.readFile(path.join(root,'upstream/base/scroll-area.tsx'),'utf8'));
 await transformStyleMap({sourceFile:source,styleMap:map});
 await fs.writeFile(path.join(generated,style,'scroll-area.tsx'),source.getFullText());
}
await fs.writeFile(path.join(generated,'components/scroll-area.tsx'),`import * as nova from '../nova/scroll-area';\nimport * as vega from '../vega/scroll-area';\nconst selected=new URLSearchParams(location.search).get('style')==='vega'?vega:nova;\nexport const ScrollArea=selected.ScrollArea;\nexport const ScrollBar=selected.ScrollBar;\n`);
