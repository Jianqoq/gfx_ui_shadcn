import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { Node,Project } from "ts-morph";

// Inspect syntax, not resolved dependencies: explicit re-exports remain public even when the
// originating optional dependency is not installed in the reference harness.
export function runtimeSurface(source) {
  const project=new Project({useInMemoryFileSystem:true});
  const file=project.createSourceFile("component.tsx",source);
  const names=new Set();
  for(const declaration of file.getExportDeclarations()) {
    if(declaration.isTypeOnly()) continue;
    const namespace=declaration.getNamespaceExport();
    if(namespace) names.add(namespace.getName());
    else {
      assert(!declaration.isNamespaceExport(),"Star exports require a resolved, pinned dependency surface");
      for(const specifier of declaration.getNamedExports()) {
        if(!specifier.isTypeOnly()) names.add(specifier.getAliasNode()?.getText()??specifier.getName());
      }
    }
  }
  const recipes=new Set();
  for(const statement of file.getStatements()) {
    if(Node.isFunctionDeclaration(statement)||Node.isClassDeclaration(statement)||Node.isEnumDeclaration(statement)) {
      if(statement.getModifiers().some(modifier=>modifier.getKindName()==="ExportKeyword")) names.add(statement.isDefaultExport()?"default":statement.getName());
    }
    if(Node.isVariableStatement(statement)) {
      for(const declaration of statement.getDeclarations()) {
        if(statement.getModifiers().some(modifier=>modifier.getKindName()==="ExportKeyword")) names.add(declaration.getName());
        const initializer=declaration.getInitializer();
        if(initializer&&Node.isCallExpression(initializer)&&initializer.getExpression().getText()==="cva") recipes.add(declaration.getName());
      }
    }
  }
  if(file.getExportAssignments().some(assignment=>!assignment.isExportEquals())) names.add("default");
  assert(!names.has(undefined),"Anonymous exports require an explicit public name");
  return {exports:[...names].sort(),recipe_exports:[...recipes].filter(name=>names.has(name)).sort()};
}
export async function checkExports({update=false}={}) {
  const root=path.resolve(import.meta.dirname,"..");
  const file=path.join(root,"upstream/manifest.json");
  const manifest=JSON.parse(await fs.readFile(file,"utf8"));
  let count=0;
  const errors=[];
  for(const component of manifest.components) {
    const source=await fs.readFile(path.join(root,component.source));
    assert.equal(createHash("sha256").update(source).digest("hex"),component.sha256,`${component.name}: source differs from the pinned snapshot`);
    const surface=runtimeSurface(source.toString("utf8"));
    assert(surface.exports.length>0,`${component.name}: no public runtime exports`);
    count+=surface.exports.length;
    if(update) Object.assign(component,surface);
    else {
      for(const key of ["exports","recipe_exports"]) {
        if(JSON.stringify([...(component[key]??[])].sort())!==JSON.stringify(surface[key])) errors.push(`${component.name}.${key}: expected ${surface[key].join(", ")}`);
      }
    }
  }
  if(update) await fs.writeFile(file,JSON.stringify(manifest,null,2)+"\n");
  assert.deepEqual(errors,[],"Pinned public export surface differs from the completion inventory");
  console.log(`Export surface checked: ${manifest.components.length} components, ${count} public runtime exports`);
}
if(path.resolve(process.argv[1]??"")===fileURLToPath(import.meta.url)) await checkExports({update:process.argv.includes("--update")});
