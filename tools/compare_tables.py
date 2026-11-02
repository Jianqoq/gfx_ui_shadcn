"""Compare actual native Table boxes with independently generated pinned browser geometry."""
from pathlib import Path
import json,argparse
root=Path(__file__).resolve().parents[1]
source=json.loads((root/'tests/fixtures/tables-browser.json').read_text(encoding='utf-8'))
parser=argparse.ArgumentParser();parser.add_argument('folder',nargs='?',default='artifacts');parser.add_argument('--paint',action='store_true');args=parser.parse_args();folder=root/args.folder
errors=[];count=0;deltas=[]
for scene in source:
 style=scene['style'];native=json.loads((folder/f'native-tables-{style}.json').read_text(encoding='utf-8'))
 nodes={n['id']:n for n in native}
 for expected in scene['rows']:
  ident=expected['id'];actual=nodes.get(ident)
  if actual is None:errors.append(f'{style} {ident}: missing native part');continue
  if actual['focusable'] or actual['invokable']:errors.append(f'{style} {ident}: invented control capability')
  for field,value in expected['box'].items():
   delta=abs(actual['box'][field]-value);deltas.append((delta,style,ident,field,actual['box'][field],value))
   if delta>0.1:errors.append(f'{style} {ident} {field}: native {actual["box"][field]:.6f}, browser {value:.6f}')
  count+=1
 scrolled={n['id']:n for n in json.loads((folder/f'native-tables-{style}-scroll.json').read_text(encoding='utf-8'))}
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
 samples=0
 for scene in source:
  style=scene['style'];nodes={r['id']:r for r in scene['rows']}
  native=pixels(folder/f'native-tables-{style}.png');browser=pixels(folder/f'browser-tables-{style}.png')
  for mode in ['light','dark']:
   for name in ['row-0','row-1','footer-row']:
    b=nodes[f'{mode}-default-{name}']['box'];x=int(b['x']+b['width']-4);y=int(b['y']+b['height']/2)
    left,right=native(x,y),browser(x,y)
    assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,mode,name,left,right)
    samples+=1
  native=pixels(folder/f'native-tables-{style}-hover.png');browser=pixels(folder/f'browser-tables-{style}-hover.png')
  b=nodes['light-default-row-0']['box'];x=int(b['x']+b['width']-4);y=int(b['y']+b['height']/2)
  left,right=native(x,y),browser(x,y)
  assert max(abs(a-b) for a,b in zip(left,right))<=2,(style,'hover',left,right)
  samples+=1
 print(f'Table: {samples} actual palette/selected/footer/hover paint samples matched (2 levels/channel tolerance)')
