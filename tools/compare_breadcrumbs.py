"""Compare actual native Breadcrumb layouts with the pinned installed browser parts."""
from pathlib import Path
import json
from PIL import Image
root=Path(__file__).resolve().parents[1]
scenes=json.loads((root/'artifacts/browser-breadcrumbs.json').read_text(encoding='utf-8'))
assert len(scenes)==16
assert len({(s["style"],s["mode"],s["width"],s["custom"]) for s in scenes})==16
maximum=0.0
boxes=0
for scene in scenes:
    key=f"{scene['style']}-{scene['mode']}-{scene['width']}"+("-custom" if scene["custom"] else "")
    actual={n['id']:n for n in json.loads((root/f'artifacts/native-breadcrumbs-{key}.json').read_text(encoding='utf-8'))}
    images={}
    if scene['custom']:
        for prefix in ('native','browser'):
            with Image.open(root/f'artifacts/{prefix}-breadcrumbs-{key}.png') as image:images[prefix]=image.convert('RGB')
    for node in scene['nodes']:
        if node['hidden']=='true':
            assert node['id'] not in actual,(key,node['id'],'decorative subtree exposed')
            if scene['custom']:
                box=node['box'];bounds=(round(box['x']),round(box['y']),round(box['x']+box['width']),round(box['y']+box['height']))
                for prefix,image in images.items():
                    pixels=image.crop(bounds).getdata()
                    assert any(r>g+40 and r>b+40 for r,g,b in pixels),(key,node['id'],prefix,'icon did not inherit the custom red color')
            continue
        native=actual[node['id']]
        for dimension,value in node['box'].items():
            # The 16px fixture heading is outside Breadcrumb. Its optical-size advance is a
            # separately documented font gap; still verify its height and stack position.
            if node['id']=='heading' and dimension=='width':continue
            delta=abs(native['box'][dimension]-value)
            assert delta<0.04,(key,node['id'],dimension,native['box'][dimension],value)
            maximum=max(maximum,delta)
        assert native['focusable']==(node['id'] in ('home','docs')),(key,node['id'],'focus policy')
        boxes+=1
print(f'Breadcrumb: {len(scenes)} native/browser scenes, {boxes} boxes matched; maximum difference {maximum:.6f}px')
