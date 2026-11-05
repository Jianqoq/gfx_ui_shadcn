// Portals leave the page container. Reference themes must therefore live at document scope.
import {THEMES} from '../upstream/themes';
export function installDocumentTheme(style:string,mode:string){
 const palette=THEMES.find(theme=>theme.name==='neutral')!.cssVars as Record<string,Record<string,string>>;
 const tokens=palette[mode];if(!tokens)throw Error(`Unknown reference color mode: ${mode}`);
 const root=document.documentElement;
 for(const name of [...root.classList])if(name.startsWith('style-'))root.classList.remove(name);
 root.classList.add(`style-${style}`);root.classList.toggle('dark',mode==='dark');
 for(const [name,value] of Object.entries(tokens))root.style.setProperty(`--${name}`,value);
}
