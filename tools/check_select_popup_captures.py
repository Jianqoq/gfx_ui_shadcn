"""Check real popup boxes and selected/arrow/separator paint; text raster remains a separate gate."""
from pathlib import Path
import json
from PIL import Image
root=Path(__file__).resolve().parents[1]
boxes=samples=0
for style in ('nova','vega'):
    for mode in ('light','dark'):
        name=f'select-popup-{style}-{mode}-selected'
        source={r['id']:r['box'] for r in json.loads((root/f'artifacts/browser-{name}.json').read_text(encoding='utf8'))}
        native={r['id']:r['box'] for r in json.loads((root/f'artifacts/native-{name}.json').read_text(encoding='utf8'))}
        result=json.loads((root/f'artifacts/native-{name}-completed.json').read_text(encoding='utf8'))
        assert result['all_assertions_completed']
        common=source.keys() & native.keys()
        assert len(common)>=8,(style,mode,len(common))
        for key in common:
            assert max(abs(source[key][a]-native[key][a]) for a in ('x','y','width','height'))<0.03,(style,mode,key,source[key],native[key])
            boxes+=1
        a=Image.open(root/f'artifacts/native-{name}.png').convert('RGB')
        b=Image.open(root/f'artifacts/browser-{name}.png').convert('RGB')
        assert a.size==b.size==(1040,1100)
        popup=source[f'{mode}-selected-content']
        selected=source[f'{mode}-selected-banana']
        next_item=source[f'{mode}-selected-blueberry']
        separator=source[f'{mode}-selected-separator']
        points=[(popup['x']+170,popup['y']+12),(selected['x']+150,selected['y']+14),
                (next_item['x']+150,next_item['y']+14),(separator['x']+100,separator['y']),
                (popup['x']+popup['width']/2,popup['y']-1)]
        for x,y in points:
            point=(round(x),round(y))
            actual,expected=a.getpixel(point),b.getpixel(point)
            assert max(abs(v-r) for v,r in zip(actual,expected))<=1,(style,mode,point,actual,expected)
            samples+=1
print(f'{boxes} native/browser popup boxes and {samples} actual paint samples agree across both styles/themes')
