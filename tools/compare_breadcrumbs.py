"""Compare actual native Breadcrumb layouts with the pinned installed browser parts."""
from pathlib import Path
import json
root=Path(__file__).resolve().parents[1]
scenes=json.loads((root/'artifacts/browser-breadcrumbs.json').read_text(encoding='utf-8'))
assert len(scenes)==8
maximum=0.0
boxes=0
for scene in scenes:
    key=f"{scene['style']}-{scene['mode']}-{scene['width']}"
    actual={n['id']:n for n in json.loads((root/f'artifacts/native-breadcrumbs-{key}.json').read_text(encoding='utf-8'))}
    for node in scene['nodes']:
        if node['hidden']=='true':
            assert node['id'] not in actual,(key,node['id'],'decorative subtree exposed')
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
