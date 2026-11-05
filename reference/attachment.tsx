import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Attachment,AttachmentMedia,AttachmentContent,AttachmentTitle,AttachmentDescription,AttachmentActions,AttachmentAction,AttachmentTrigger,AttachmentGroup} from './generated/components/attachment';
import {installDocumentTheme} from './document-theme';
import './generated/reference.css';
const params=new URLSearchParams(location.search);installDocumentTheme(params.get('style')??'nova',params.get('mode')??'light');
const Icon=()=> <svg xmlns='http://www.w3.org/2000/svg' width='24' height='24' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='2' strokeLinecap='round'><path d='M12 3v18M3 12h18'/></svg>;
function Scene(){
 const [state,setState]=React.useState<any>('done'),[disabled,setDisabled]=React.useState(false),[width,setWidth]=React.useState(264),[events,setEvents]=React.useState<string[]>([]);
 React.useLayoutEffect(()=>{(window as any).attachmentCommand=(s:string)=>{if(s.startsWith('state:'))setState(s.slice(6));else if(s==='disabled')setDisabled(true);else if(s==='resize')setWidth(180);else if(s==='reset'){setState('done');setDisabled(false);setWidth(264);setEvents([]);}};},[]);
 const item=(name:string,size:any='default',orientation:any='horizontal',content=true,media=true,image=false,interactive=true)=>
  <Attachment key={name} data-testid={name} state={state} size={size} orientation={orientation} style={orientation==='horizontal'&&content?{width}:undefined}>
   {media&&<AttachmentMedia data-testid={`${name}-media`} variant={image?'image':'icon'}>{image?<img alt='Blue attachment' src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='100'%3E%3Crect width='160' height='100' fill='%232563eb'/%3E%3C/svg%3E"/>:<Icon/>}</AttachmentMedia>}
   {content&&<AttachmentContent data-testid={`${name}-content`}><AttachmentTitle data-testid={`${name}-title`}>Report.pdf</AttachmentTitle><AttachmentDescription data-testid={`${name}-description`}>2.4 MB</AttachmentDescription></AttachmentContent>}
   {interactive&&<AttachmentActions data-testid={`${name}-actions`}><AttachmentAction data-testid={`${name}-action`} aria-label={`Remove ${name}`} disabled={disabled} onClick={()=>setEvents(v=>[...v,`remove:${name}`])}><Icon/></AttachmentAction></AttachmentActions>}
   {interactive&&<AttachmentTrigger data-testid={`${name}-trigger`} aria-label={`Open ${name}`} disabled={disabled} onClick={()=>setEvents(v=>[...v,`open:${name}`])}/>}
  </Attachment>;
 return <main style={{width:900,height:900,padding:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px',display:'flex',flexDirection:'column',gap:20,alignItems:'flex-start'}}>
  <div data-testid='horizontal' style={{display:'flex',gap:16,alignItems:'flex-start'}}>{['default','sm','xs'].map(size=>item(`h-${size}`,size))}</div>
  <div data-testid='vertical' style={{display:'flex',gap:16,alignItems:'flex-start'}}>{['default','sm','xs'].map(size=>item(`v-${size}`,size,'vertical'))}{item('image','default','vertical',true,true,true)}</div>
  <div data-testid='extras' style={{display:'flex',gap:16,alignItems:'flex-start'}}>{item('media-only','default','horizontal',false,true,false,false)}{item('content-only','default','horizontal',true,false,false,false)}{item('no-media','default','horizontal',true,false)}</div>
  <AttachmentGroup data-testid='group' style={{width:340}}>{['one','two','three'].map(s=>item(`group-${s}`,'sm','horizontal',true,true,false,false))}</AttachmentGroup>
  <output data-testid='state' style={{display:'none'}}>{JSON.stringify({state,disabled,width,events})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
