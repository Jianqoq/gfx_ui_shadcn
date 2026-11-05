// A real browser assertion: an unthemed portaled menu can have correct boxes but invisible text.
export async function readPortalTheme(page,selector='[data-testid="content"]'){
 return page.evaluate(selector=>{
  const popup=document.querySelector(selector);if(!popup)return null;
  const root=getComputedStyle(document.documentElement);
  if(!root.getPropertyValue('--popover').trim()||!root.getPropertyValue('--popover-foreground').trim()){
   throw Error('Portaled reference content has no document-level theme tokens');
  }
  const probe=document.createElement('span');probe.style.position='fixed';probe.style.color='var(--popover-foreground)';
  document.body.append(probe);const expected=getComputedStyle(probe).color;probe.remove();
  const style=getComputedStyle(popup);
  if(style.color!==expected)throw Error(`Portal foreground ${style.color} differs from theme ${expected}`);
  if(style.backgroundColor==='rgba(0, 0, 0, 0)'||style.backgroundColor==='transparent')throw Error('Portaled reference menu background is unthemed');
  const canvas=document.createElement('canvas');canvas.width=canvas.height=1;const context=canvas.getContext('2d');
  const rgba=color=>{context.clearRect(0,0,1,1);context.fillStyle=color;context.fillRect(0,0,1,1);return [...context.getImageData(0,0,1,1).data];};
  const highlighted=popup.querySelector('[role=option][data-highlighted]');
  return {foreground:style.color,background:style.backgroundColor,backgroundRgba:rgba(style.backgroundColor),backdrop:getComputedStyle(popup,'::before').backdropFilter,
   highlight:highlighted?{name:highlighted.getAttribute('data-testid'),backgroundRgba:rgba(getComputedStyle(highlighted).backgroundColor)}:null};
 },selector);
}
