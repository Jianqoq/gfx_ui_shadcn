import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Message,MessageGroup,MessageAvatar,MessageContent,MessageHeader,MessageFooter} from './generated/components/message';
import {Bubble,BubbleContent} from './generated/components/bubble';
import {installDocumentTheme} from './document-theme';
import cases from './message-cases.json';
import './generated/reference.css';
const params=new URLSearchParams(location.search);installDocumentTheme(params.get('style')??'nova',params.get('mode')??'light');
function Scene(){
 const [input,setInput]=React.useState(cases[0]);
 React.useLayoutEffect(()=>{(window as any).messageCommand=(name:string)=>{const c=cases.find(c=>c.name===name);if(!c)throw Error(`Unknown Message case ${name}`);setInput(c);};},[]);
 const override=input.align_override?{'data-align':input.align_override}:{};
 const marker=(name:string)=>input.dir&&<span data-testid={name} style={{width:9,height:8,background:'#2563eb'}}/>;
 return <main style={{width:900,height:560,padding:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
  <MessageGroup data-testid='group' dir={input.dir} style={{width:input.width}}>
   <Message data-testid='message' align={input.align as any} {...override}>
    <MessageAvatar data-testid='avatar' style={{display:input.avatar?undefined:'none'}}><div data-testid='face' style={{width:32,height:32,background:'#2563eb'}}/></MessageAvatar>
    <MessageContent data-testid='content'>
     <MessageHeader data-testid='header'>{marker('author-marker')}Ada</MessageHeader>
     <Bubble data-testid='bubble' variant={input.variant as any}><BubbleContent data-testid='bubble-content'>{input.text}</BubbleContent></Bubble>
     <div data-testid='plain' style={{width:40,height:18,background:'#2563eb'}}/>
     <div data-testid='tagged' data-slot={input.tag_slot??undefined} className={input.tag_align==='stretch'?'self-stretch':'self-start'} style={{width:40,height:18,background:'#2563eb'}}/>
     <MessageFooter data-testid='footer' data-slot={input.footer_slot} style={{display:input.footer?undefined:'none'}}>{marker('time-marker')}12:30</MessageFooter>
    </MessageContent>
   </Message>
  </MessageGroup>
  <output data-testid='state' style={{display:'none'}}>{input.name}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
