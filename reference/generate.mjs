import fs from "node:fs/promises";
import path from "node:path";
import { stripTypeScriptTypes } from "node:module";
import postcss from "postcss";
import { Project } from "ts-morph";
import {registryBaseCss} from "./registry-base.mjs";
const root = path.resolve(import.meta.dirname, "..");
const generated = path.join(import.meta.dirname,"generated");
const names = ["input-group", "native-select", "item", "select", "avatar", "table", "hover-card", "tooltip", "bubble", "tabs", "breadcrumb", "popover", "alert-dialog", "sheet", "collapsible", "empty", "accordion", "dialog", "radio-group", "direction", "pagination", "toggle", "toggle-group", "alert", "button", "button-group", "card", "badge", "checkbox", "switch", "progress", "separator", "label", "kbd", "skeleton", "input", "textarea", "field", "aspect-ratio", "spinner"];
await fs.mkdir(generated,{recursive:true});
// Use the pinned official install transform. Scoped cn-* CSS has a different cascade from the
// published utility classes and incorrectly overrides group borders and consumer className.
for (const name of ["create-style-map","transform-style-map"]) {
  let source=await fs.readFile(path.join(root,`upstream/build/${name}.ts`),"utf8");
  source=source.replace('import { TransformerStyle } from "@/src/styles/transform"',
    'type TransformerStyle<T> = (args: {sourceFile:T,styleMap:Record<string,string>}) => Promise<T>');
  source=source.replace('from "cn"','from "tailwind-merge"');
  source=source.replace('from "./create-style-map"','from "./create-style-map.mjs"');
  await fs.writeFile(path.join(generated,`${name}.mjs`),stripTypeScriptTypes(source));
}
const {createStyleMap}=await import("./generated/create-style-map.mjs");
const {transformStyleMap}=await import("./generated/transform-style-map.mjs");
async function styledSource(source,styleMap) {
  const project=new Project({useInMemoryFileSystem:true});
  const sourceFile=project.createSourceFile("component.tsx",source);
  await transformStyleMap({sourceFile,styleMap});
  return sourceFile.getFullText().replaceAll("@/registry/bases/base/ui/","./");
}
const manifest=JSON.parse(await fs.readFile(path.join(root,"upstream/manifest.json"),"utf8"));
for (const style of ["nova","vega"]) {
  const map=createStyleMap(await fs.readFile(path.join(root,`upstream/styles/${style}.css`),"utf8"));
  await fs.mkdir(path.join(generated,style),{recursive:true});
  for (const name of names) {
    const source=await fs.readFile(path.join(root,`upstream/base/${name}.tsx`),"utf8");
    await fs.writeFile(path.join(generated,style,`${name}.tsx`),await styledSource(source,map));
  }
}
await fs.mkdir(path.join(generated,"components"),{recursive:true});
for (const name of names) {
  const exports=manifest.components.find(c=>c.name===name).exports;
  const selected='new URLSearchParams(location.search).get("style")==="vega"';
  const lines=[`import * as nova from "../nova/${name}";`,`import * as vega from "../vega/${name}";`,
    ...exports.map(part=>`export const ${part} = ${selected} ? vega.${part} : nova.${part};`)];
  await fs.writeFile(path.join(generated,"components",`${name}.tsx`),lines.join("\n")+"\n");
}
const globals = postcss.parse(await fs.readFile(path.join(root, "upstream/reference-globals.css"), "utf8"));
// Installed defaults come from BASE_STYLE, never the documentation website's base layer.
const base = registryBaseCss(await fs.readFile(path.join(root,"upstream/build/base-registry.ts"),"utf8"));
const theme = globals.nodes.filter(n => n.type === "atrule" && n.name === "theme").map(n => n.toString()).join("\n");
let css = '@import "tailwindcss";\n@import "tw-animate-css";\n@import "../../upstream/build/shadcn-tailwind-4.23.0.css";\n@source "./";\n@source "../app.tsx";\n@custom-variant dark (&:is(.dark *));\n' + theme + '\n' + base;
css += `\n@font-face {font-family:Inter;src:url("../../assets/Inter.ttf");font-weight:100 900;font-display:block;}\n:root{--radius:0.625rem;--radius-sm:calc(var(--radius)*0.6);--radius-md:calc(var(--radius)*0.8);--radius-lg:var(--radius);--radius-xl:calc(var(--radius)*1.4);--font-heading:Inter;--font-sans:Inter;}\nbody{margin:0;font-family:Inter,sans-serif;font-size:14px;line-height:20px;font-synthesis-weight:none;text-rendering:optimizeLegibility;}\n`;
await fs.writeFile(path.join(generated,"reference.css"),css);
