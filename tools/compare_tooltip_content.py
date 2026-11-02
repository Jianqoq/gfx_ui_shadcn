"""Compare actual standalone native TooltipContent geometry and visible arrow paint."""
from pathlib import Path
import json,math
from PIL import Image
root=Path(__file__).resolve().parents[1]
scenes=json.loads((root/'tests/fixtures/tooltips-browser-layout.json').read_text(encoding='utf-8'))
assert len(scenes)==16
maximum=0.0
boxes=arrows=0
for scene in scenes:
 key=f"{scene['style']}-{scene['mode']}-"+('rtl' if scene['rtl'] else 'ltr')+'-'+scene['flow']
 native={n['id']:n for n in json.loads((root/f'artifacts/native-tooltips-{key}.json').read_text(encoding='utf-8'))}
 source=Image.open(root/f'artifacts/browser-tooltips-{key}.png').convert('RGB')
 target=Image.open(root/f'artifacts/native-tooltips-{key}.png').convert('RGB')
 assert source.size==target.size==(640,840)
 for node in scene['nodes']:
  box=node['box']
  if node['id'].endswith('-arrow'):
   assert node['id'] not in native,'decorative arrow must not expose semantic content'
   # A small patch around the measured arrow center verifies its real paint, including the
   # source's logical selectors in RTL. It is independent of any native geometry values.
   center=(math.floor(box['x']+box['width']/2),math.floor(box['y']+box['height']/2))
   for dx,dy in [(0,0),(1,0),(-1,0),(0,1),(0,-1)]:
    xy=(center[0]+dx,center[1]+dy)
    if 0<=xy[0]<640 and 0<=xy[1]<840:
     a,b=target.getpixel(xy),source.getpixel(xy)
     assert max(abs(x-y) for x,y in zip(a,b))<=2,(key,node['id'],'arrow paint',xy,a,b)
   arrows+=1
   continue
  actual=native[node['id']]
  for dimension,value in box.items():
   difference=abs(value-actual['box'][dimension]);assert difference<0.04,(key,node['id'],dimension,value,actual['box'][dimension]);maximum=max(maximum,difference)
  boxes+=1
print(f'Tooltip Content: {len(scenes)} actual window scenes / {boxes} boxes (max {maximum:.6f}px), {arrows} decorative arrows painted without semantic exposure')
