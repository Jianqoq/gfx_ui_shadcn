import fs from "node:fs/promises";
import path from "node:path";
import postcss from "postcss";
const root = path.resolve(import.meta.dirname, "..");
const names = ["button", "card", "badge", "checkbox", "switch", "progress", "separator", "label", "kbd", "skeleton", "input", "textarea", "field"];
// Match the component's declared classes exactly: input must not accidentally include input-otp.
const owned = new Set();
for (const name of names) {
  const source = await fs.readFile(path.join(root, `upstream/base/${name}.tsx`), "utf8");
  for (const token of source.matchAll(/\bcn-[a-zA-Z0-9-]+/g)) owned.add(token[0]);
}
const globals = postcss.parse(await fs.readFile(path.join(root, "upstream/reference-globals.css"), "utf8"));
const base = globals.nodes.filter(n => n.type === "atrule" && n.name === "layer" && n.params === "base").map(n => n.toString()).join("\n");
const theme = globals.nodes.filter(n => n.type === "atrule" && n.name === "theme").map(n => n.toString()).join("\n");
let css = '@import "tailwindcss";\n@source "../../upstream/base";\n@source "../app.tsx";\n@custom-variant dark (&:is(.dark *));\n' + theme + '\n' + base;
for (const style of ["nova", "vega"]) {
  const source = postcss.parse(await fs.readFile(path.join(root, `upstream/styles/${style}.css`), "utf8"));
  const scope = source.nodes.find(n => n.type === "rule" && n.selector === `.style-${style}`);
  const rules = scope.nodes.filter(n => n.type === "rule" && owned.has(n.selector.match(/^\.(cn-[a-zA-Z0-9-]+)/)?.[1]));
  css += `\n.style-${style} {\n${rules.map(n => n.toString()).join("\n")}\n}\n`;
}
css += `\n@font-face {font-family:Inter;src:url("../../assets/Inter.ttf");font-weight:100 900;font-display:block;}\n:root{--radius:0.625rem;--radius-sm:calc(var(--radius)*0.6);--radius-md:calc(var(--radius)*0.8);--radius-lg:var(--radius);--radius-xl:calc(var(--radius)*1.4);--font-heading:Inter;--font-sans:Inter;}\nbody{margin:0;font-family:Inter,sans-serif;font-size:14px;line-height:20px;}\n`;
await fs.mkdir(path.join(import.meta.dirname, "generated"), { recursive: true });
await fs.writeFile(path.join(import.meta.dirname, "generated/reference.css"), css);
