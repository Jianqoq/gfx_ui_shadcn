import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Marker,MarkerContent,MarkerIcon} from './generated/components/marker';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const query=new URLSearchParams(location.search),style=query.get('style')??'nova',mode=query.get('mode')??'light';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
const icon=<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" role="img" aria-label="Decorative marker icon"><path d="M12 3v18M3 12h18"/></svg>;
const variants=['default','separator','border'] as const;
function Scene(){
 const [variant,setVariant]=React.useState<typeof variants[number]>('separator'),[presses,setPresses]=React.useState(0);
 const [direction,setDirection]=React.useState<'ltr'|'rtl'>('ltr');
 const [linkPresses,setLinkPresses]=React.useState(0);
 const [inlinePresses,setInlinePresses]=React.useState(0);
 React.useLayoutEffect(()=>{
  (window as any).updateMarker=([next,flow]:[typeof variant,typeof direction])=>{
   setVariant(next);
   setDirection(flow);
  };
 },[]);
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:900,minHeight:1000,padding:24,display:'flex',flexDirection:'column',gap:20,background:'var(--background)',color:'var(--foreground)'}}>
  {variants.map(value=><section key={value} style={{display:'flex',gap:24,alignItems:'flex-start'}}>
   {[320,112].map(width=><div key={width} style={{width,display:'flex',flexDirection:'column',gap:12}}>
    {['plain','icon','wrap','word'].map(kind=><Marker key={kind} variant={value} data-testid={`${value}-${width}-${kind}`}>
     {kind==='icon'&&<MarkerIcon data-testid={`${value}-${width}-${kind}-icon`}>{icon}</MarkerIcon>}
     <MarkerContent data-testid={`${value}-${width}-${kind}-content`}>{kind==='wrap'?'An update is available for this workspace.':kind==='word'?'abcdefghijklmnopqrstuvwxyz0123456789abcdefghij':'New messages'}</MarkerContent>
    </Marker>)}
   </div>)}
  </section>)}
  <section dir={direction} style={{width:320}}>
   <Marker variant={variant} data-testid="live">
    <MarkerIcon data-testid="live-icon">{icon}</MarkerIcon>
    <MarkerContent data-testid="live-content">Live marker</MarkerContent>
   </Marker>
  </section>
  <Marker variant="separator" data-testid="links" style={{width:320}}><MarkerContent data-testid="links-content">Read <a href="#details" data-testid="details-link">the details</a></MarkerContent></Marker>
  <Marker variant="border" data-testid="button" render={<button type="button"/>} onClick={()=>setPresses(v=>v+1)} style={{width:320}}><MarkerContent data-testid="button-content">Interactive marker</MarkerContent></Marker>
  <MarkerContent data-testid="standalone" style={{width:112}}>Standalone content without a Marker ancestor.</MarkerContent>
  <Marker variant="separator" data-testid="outer" style={{width:320}}><Marker variant="default" data-testid="nested"><MarkerContent data-testid="nested-content">Nested marker</MarkerContent></Marker></Marker>
  <div style={{display:'flex',flexDirection:'column',alignItems:'start',gap:12}}>
   <Marker data-testid="authored-icons" style={{width:320}}>
    <div style={{display:'flex'}}>
     <svg data-testid="automatic-icon" aria-hidden="true" width="24" height="24" viewBox="0 0 24 24"><path fill="currentColor" d="M6 6h12v12H6z"/></svg>
     <svg data-testid="sized-icon" aria-hidden="true" className="size-authored" style={{width:22,height:10}} viewBox="0 0 24 24"><path fill="currentColor" d="M6 6h12v12H6z"/></svg>
    </div>
   </Marker>
   <MarkerIcon data-testid="standalone-icon">
    <svg data-testid="standalone-icon-glyph" width="24" height="24" viewBox="0 0 24 24"><path fill="currentColor" d="M6 6h12v12H6z"/></svg>
   </MarkerIcon>
  </div>
  <MarkerContent data-testid="mixed-content" style={{display:'block',width:248}}>
   <span style={{fontWeight:700}}>Ready</span>{' '}for review.{' '}
   <a href="#open-summary" data-testid="summary-link">Open summary</a>
   <br />
   {'See '}<button type="button" data-testid="inline-button" onClick={()=>setInlinePresses(value=>value+1)}
    style={{display:'inline-flex',width:40,height:20,alignItems:'center',justifyContent:'center',
      color:'var(--foreground)',background:'var(--muted)'}}>Info</button>{' '}
   <span><a href="#release-notes" data-testid="release-link">release notes</a></span>{' next.'}
  </MarkerContent>
  <div style={{position:'absolute',left:560,top:36,width:260,display:'flex',flexDirection:'column',gap:12}}>
   <Marker data-testid="anchor-root" render={<a href="#files"/>} onClick={event=>{
    event.preventDefault();
    setLinkPresses(value=>value+1);
   }}><MarkerContent data-testid="anchor-root-label">View files</MarkerContent></Marker>
   <Marker data-testid="anchor-placeholder" render={<a/>}>
    <MarkerContent data-testid="anchor-placeholder-label">Old files</MarkerContent>
   </Marker>
   <Marker data-testid="semantic-link" render={<div role="link" tabIndex={0} aria-label="Role label"/>}>
    <MarkerContent data-testid="semantic-link-label">Role label</MarkerContent>
   </Marker>
  </div>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({variant,presses,direction,linkPresses,inlinePresses})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
