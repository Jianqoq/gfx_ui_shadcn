"""Actual native/browser Bubble boxes and unfiltered paint samples."""
from pathlib import Path
import json, math
from PIL import Image
root=Path(__file__).resolve().parents[1]
scenes=json.loads((root/'tests/fixtures/bubbles-browser.json').read_text(encoding='utf-8'))
assert len(scenes)==4
maximum=0.0
boxes=samples=0
for scene in scenes:
 key=f"{scene['style']}-{scene['mode']}"
 native={n['id']:n for n in json.loads((root/f'artifacts/native-bubbles-{key}.json').read_text(encoding='utf-8'))}
 target=Image.open(root/f'artifacts/native-bubbles-{key}.png').convert('RGB')
 source=Image.open(root/f'artifacts/browser-bubbles-{key}.png').convert('RGB')
 assert target.size==source.size==(640,840)
 for node in scene['nodes']:
  actual=native[node['id']]
  for dimension,value in node['box'].items():
   difference=abs(value-actual['box'][dimension])
   assert difference<0.04,(key,node['id'],dimension,value,actual['box'][dimension])
   maximum=max(maximum,difference)
  boxes+=1
  if node['id'].endswith('-content') and not node['id'].startswith('ghost-'):
   box=node['box']
   xy=(math.floor(box['x']+box['width']/2),math.floor(box['y']+box['height']-4))
   a,b=target.getpixel(xy),source.getpixel(xy)
   assert max(abs(x-y) for x,y in zip(a,b))<=2,(key,node['id'],'paint',a,b)
   samples+=1
print(f'Bubble: {len(scenes)} actual window scenes / {boxes} boxes (max {maximum:.6f}px) and {samples} source/native paint samples matched')
