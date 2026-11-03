// The CLI's base registry defines installed defaults; website globals add unrelated page behavior.
import postcss from 'postcss';
import {Project,SyntaxKind} from 'ts-morph';
function name(property){const key=property.getNameNode();return key.isKind(SyntaxKind.StringLiteral)?key.getLiteralText():key.getText();}
function object(property){return property.getInitializerIfKindOrThrow(SyntaxKind.ObjectLiteralExpression);}
function field(value,key){const property=value.getProperties().find(p=>p.isKind(SyntaxKind.PropertyAssignment)&&name(p)===key);if(!property)throw new Error(`Missing official registry CSS field ${key}`);return property;}
export function registryBaseCss(source){
 const project=new Project({useInMemoryFileSystem:true});
 const file=project.createSourceFile('registry.ts',source);
 const style=file.getVariableDeclarationOrThrow('BASE_STYLE').getInitializerIfKindOrThrow(SyntaxKind.ObjectLiteralExpression);
 const base=object(field(object(field(style,'css')),'@layer base'));
 const layer=postcss.atRule({name:'layer',params:'base'});
 for(const entry of base.getProperties()){
  if(!entry.isKind(SyntaxKind.PropertyAssignment))throw new Error('Unsupported official base registry spread');
  const rule=postcss.rule({selector:name(entry)});rule.raws.semicolon=true;
  for(const declaration of object(entry).getProperties()){
   if(!declaration.isKind(SyntaxKind.PropertyAssignment)||!name(declaration).startsWith('@apply ')||object(declaration).getProperties().length)throw new Error('Unsupported official base registry declaration');
   rule.append(postcss.atRule({name:'apply',params:name(declaration).slice(7)}));
  }
  layer.append(rule);
 }
 return layer.toString();
}
