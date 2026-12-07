"""Compare actual native Table boxes with independently generated pinned browser geometry."""
from pathlib import Path
import json,argparse
root=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser();parser.add_argument('folder',nargs='?',default='artifacts');parser.add_argument('--paint',action='store_true')
cases=parser.add_mutually_exclusive_group()
cases.add_argument('--row-spans',action='store_true')
cases.add_argument('--sections',action='store_true')
cases.add_argument('--controls',action='store_true')
cases.add_argument('--rtl',action='store_true')
cases.add_argument('--inline-sizing',action='store_true')
cases.add_argument('--block-sizing',action='store_true')
args=parser.parse_args();folder=root/args.folder
capture='table-block-sizing' if args.block_sizing else 'table-sizing' if args.inline_sizing else 'table-rtl' if args.rtl else 'table-controls' if args.controls else 'table-sections' if args.sections else 'table-spans' if args.row_spans else 'tables'
reference=root/'tests/fixtures/tables-browser.json' if capture=='tables' else folder/f'browser-{capture}.json'
source=json.loads(reference.read_text(encoding='utf-8'))
errors=[];count=0;deltas=[]
for scene in source:
 style=scene['style'];native=json.loads((folder/f'native-{capture}-{style}.json').read_text(encoding='utf-8'))
 nodes={n['id']:n for n in native}
 for expected in scene['rows']:
  ident=expected['id'];actual=nodes.get(ident)
  if actual is None:errors.append(f'{style} {ident}: missing native part');continue
  if actual['focusable']!=expected.get('focusable',False) or actual['invokable']!=expected.get('invokable',False):
   errors.append(f'{style} {ident}: unexpected focus or activation capability')
  for field,value in expected['box'].items():
   delta=abs(actual['box'][field]-value);deltas.append((delta,style,ident,field,actual['box'][field],value))
   if delta>0.1:errors.append(f'{style} {ident} {field}: native {actual["box"][field]:.6f}, browser {value:.6f}')
  count+=1
 if not scene['scrolled']:continue
 scrolled={n['id']:n for n in json.loads((folder/f'native-{capture}-{style}-scroll.json').read_text(encoding='utf-8'))}
 for expected in scene['scrolled']:
  actual=scrolled.get(expected['id'])
  if actual is None:errors.append(f'{style} scrolled {expected["id"]}: missing native part');continue
  for field,value in expected['box'].items():
   delta=abs(actual['box'][field]-value);deltas.append((delta,style,expected['id'],field,actual['box'][field],value))
   if delta>0.1:errors.append(f'{style} scrolled {expected["id"]} {field}: native {actual["box"][field]:.6f}, browser {value:.6f}')
  count+=1
if errors:
 print('\n'.join(errors[:24]));print(f'{len(errors)} mismatched measurements, {count} boxes');raise SystemExit(1)
print(f'Table: {count} native/browser boxes; maximum raw delta {max(d[0] for d in deltas):.6f}px')

if args.paint:
 def pixels(path):
  try:
   from PIL import Image
   with Image.open(path) as image: retained=image.convert('RGB')
   return lambda x,y:retained.getpixel((x,y))
  except ImportError:
   from png_pixels import read_png
   return read_png(path)[1]
 def check_rule(native,browser,box,case):
  x=int(box['x']+box['width']-6)
  y=int(box['y']+box['height'])
  left,right=native(x,y),browser(x,y)
  assert right!=browser(x,y+2),(*case,'reference rule lacks contrast',right)
  assert max(abs(a-b) for a,b in zip(left,right))<=2,(*case,'collapsed rule',left,right)
 def check_spanning_rule(native,browser,box,edge,visible,case):
  x=int(box['x']+box['width']-4)
  window=range(edge-2,edge+2)
  background=browser(x,edge+3)[0]
  # Check integrated coverage across the rule even at fractional coordinates.
  expected=sum(abs(browser(x,y)[0]-background) for y in window)
  actual=sum(abs(native(x,y)[0]-background) for y in window)
  assert (expected>2)==visible,(*case,'reference spanning rule',expected)
  assert abs(actual-expected)<=2,(*case,'spanning rule coverage',actual,expected)
 def text_left(pixels,box):
  left=int(box['x'])
  top=int(box['y'])
  center=int(box['y']+box['height']/2)
  background=pixels(left+2,top+3)[1]
  return next(x for x in range(left+3,int(box['x']+box['width'])-3)
              if any(abs(pixels(x,y)[1]-background)>=64 for y in range(center-8,center+9)))
 samples=0
 anchors=0
 for scene in source:
  style=scene['style'];nodes={r['id']:r for r in scene['rows']}
  if args.block_sizing:
   native=pixels(folder/f'native-{capture}-{style}.png')
   browser=pixels(folder/f'browser-{capture}-{style}.png')
   for mode in ['light','dark']:
    for row in ['height-grid-head-row-0','height-grid-body-row-0','height-grid-body-row-1']:
     box=nodes[f'{mode}-{row}']['box']
     edge=round(box['y']+box['height'])
     check_spanning_rule(native,browser,box,edge,True,(style,mode,row))
     samples+=1
    row=nodes[f'{mode}-height-span-body-row-0']['box']
    edge=round(row['y']+row['height'])
    for index,visible in [(0,False),(1,True)]:
     cell=nodes[f'{mode}-height-span-body-cell-0-{index}']['box']
     check_spanning_rule(native,browser,cell,edge,visible,(style,mode,index))
     samples+=1
   continue
  if args.inline_sizing:
   native=pixels(folder/f'native-{capture}-{style}.png')
   browser=pixels(folder/f'browser-{capture}-{style}.png')
   for mode in ['light','dark']:
    box=nodes[f'{mode}-sizing-minimum-table']['box']
    edge=round(nodes[f'{mode}-sizing-minimum-row-0']['box']['y'])
    viewport=round(box['x'])
    for x,visible in [(viewport+4,True),(viewport+356,True),(viewport+364,False)]:
     left,right=native(x,edge),browser(x,edge)
     assert (right!=browser(x,edge-2))==visible,(style,mode,x,'reference preferred width clip')
     assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,mode,x,left,right)
     samples+=1
   continue
  if args.rtl:
   native=pixels(folder/f'native-{capture}-{style}.png')
   browser=pixels(folder/f'browser-{capture}-{style}.png')
   native_scroll=pixels(folder/f'native-{capture}-{style}-scroll.png')
   browser_scroll=pixels(folder/f'browser-{capture}-{style}-scroll.png')
   for mode in ['light','dark']:
    for name,edge in [('rtl-overflow','row-1'),('rtl-local','row-0')]:
     table=nodes[f'{mode}-{name}-table']['box']
     viewport=round(table['x']+table['width'])-220 if name=='rtl-overflow' else round(table['x'])
     boundary=int(nodes[f'{mode}-{name}-{edge}']['box']['y'])
     for x,inside in [(viewport-3,False),(viewport+3,True),(viewport+217,True),(viewport+223,False)]:
      left,right=native_scroll(x,boundary),browser_scroll(x,boundary)
      assert (right!=browser_scroll(x,boundary-2))==inside,(style,mode,name,x,'reference clip')
      assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,mode,name,x,left,right)
      samples+=1
    row=nodes[f'{mode}-rtl-span-row-0']['box']
    y=round(row['y']+row['height'])
    for index,visible in [(0,False),(1,True),(2,False)]:
     cell=nodes[f'{mode}-rtl-span-cell-0-{index}']['box']
     check_spanning_rule(native,browser,cell,y,visible,(style,mode,index))
     samples+=1
    for label in ['head-0','head-1','head-2','head-3','cell-0-1']:
     box=nodes[f'{mode}-rtl-span-{label}']['box']
     actual,expected=text_left(native,box),text_left(browser,box)
     assert abs(actual-expected)<=2,(style,mode,label,'left text ink',actual,expected)
     anchors+=1
   continue
  if args.controls:
   native=pixels(folder/f'native-{capture}-{style}.png')
   browser=pixels(folder/f'browser-{capture}-{style}.png')
   native_open=pixels(folder/f'native-{capture}-{style}-open.png')
   browser_open=pixels(folder/f'browser-{capture}-{style}-open.png')
   native_closed=pixels(folder/f'native-{capture}-{style}-closed.png')
   browser_closed=pixels(folder/f'browser-{capture}-{style}-closed.png')
   for mode in ['light','dark']:
    for row in range(2):
     box=nodes[f'{mode}-control-states-row-{row}']['box']
     x=round(box['x']+box['width']-6)
     y=round(box['y']+box['height']/2)
     before,after,closed=browser(x,y),browser_open(x,y),browser_closed(x,y)
     assert (before!=after)==(row==0),(style,mode,row,before,after)
     assert closed==before,(style,mode,row,closed,before)
     for left,right in [(native(x,y),before),(native_open(x,y),after),(native_closed(x,y),closed)]:
      assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,mode,row,left,right)
      samples+=1
    edge=nodes[f'{mode}-control-states-row-0']['box']
    for state,actual,reference in [('initial',native,browser),('expanded',native_open,browser_open),('closed',native_closed,browser_closed)]:
     check_rule(actual,reference,edge,(style,mode,state))
     samples+=1
   continue
  if args.sections:
   native=pixels(folder/f'native-{capture}-{style}.png')
   browser=pixels(folder/f'browser-{capture}-{style}.png')
   for mode in ['light','dark']:
    for name in ['section-order-first-footer','section-order-second-footer','section-empty-second-footer','section-exterior-first-footer']:
     box=nodes[f'{mode}-{name}']['box']
     x=round(box['x']+box['width']-12)
     y=round(box['y']+box['height']/2)
     left,right=native(x,y),browser(x,y)
     assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,mode,name,left,right)
     samples+=1
    box=nodes[f'{mode}-section-exterior-table']['box']
    x=round(box['x']+box['width']-12)
    y=round(box['y'])
    left,right=native(x,y),browser(x,y)
    assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,mode,'exterior rule',left,right)
    assert right!=browser(x,y+4),(style,mode,'exterior rule has no contrast')
    samples+=1
   continue
  if args.row_spans:
   native=pixels(folder/f'native-table-spans-{style}.png')
   browser=pixels(folder/f'browser-table-spans-{style}.png')
   for mode in ['light','dark']:
    row=nodes[f'{mode}-span-mixed-row-0']['box']
    edge=round(row['y']+row['height'])
    for index,visible in [(0,False),(1,True),(2,False)]:
     cell=nodes[f'{mode}-span-mixed-cell-0-{index}']['box']
     check_spanning_rule(native,browser,cell,edge,visible,(style,mode,index))
     samples+=1
   continue
  native=pixels(folder/f'native-tables-{style}.png');browser=pixels(folder/f'browser-tables-{style}.png')
  for mode in ['light','dark']:
   check_rule(native,browser,nodes[f'{mode}-default-row-0']['box'],(style,mode,'selected next row'))
   samples+=1
   for name in ['row-0','row-1','footer-row']:
    b=nodes[f'{mode}-default-{name}']['box'];x=int(b['x']+b['width']-4);y=int(b['y']+b['height']/2)
    left,right=native(x,y),browser(x,y)
    assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,mode,name,left,right)
    samples+=1
  view=nodes['light-narrow-table']['box']
  inside=round(view['x'])+218
  edge=int(nodes['light-narrow-row-0']['box']['y'])
  native_scroll=pixels(folder/f'native-tables-{style}-scroll.png')
  browser_scroll=pixels(folder/f'browser-tables-{style}-scroll.png')
  for x,visible in [(inside,True),(inside+4,False)]:
   left,right=native_scroll(x,edge),browser_scroll(x,edge)
   assert (right!=browser_scroll(x,edge-2))==visible,(style,'reference scroll clipping',x,right)
   assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,'scroll clipping',x,left,right)
   samples+=1
  native=pixels(folder/f'native-tables-{style}-hover.png');browser=pixels(folder/f'browser-tables-{style}-hover.png')
  b=nodes['light-default-row-0']['box'];x=int(b['x']+b['width']-4);y=int(b['y']+b['height']/2)
  left,right=native(x,y),browser(x,y)
  assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,'hover',left,right)
  samples+=1
 print(f'Table: {samples} actual paint samples matched (2 levels/channel tolerance)')
 if args.rtl:
  print(f'Table: {anchors} text alignment samples matched (2 logical pixels tolerance)')
