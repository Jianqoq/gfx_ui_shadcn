"""Compare explicit native anchor geometry and require visible native option ink."""
from pathlib import Path
import argparse,hashlib,json
from png_pixels import read_png
ROOT=Path(__file__).resolve().parents[1]
def compare(paths):
    oracle=json.loads((ROOT/'tests/fixtures/combobox-anchor-browser.json').read_text(encoding='utf-8'))
    for name,digest in oracle['sources'].items():
        if hashlib.sha256((ROOT/name).read_bytes()).hexdigest()!=digest:raise ValueError(f'Stale source: {name}')
    source={(r['style'],r['mode'],r['kind']):r for r in oracle['reports']};failures=[];maximum=0.;boxes=0;states=0
    def box(a,b,label):
        nonlocal maximum,boxes
        boxes+=1;error=max(abs(a[k]-b[k]) for k in ['x','y','width','height']);maximum=max(maximum,error)
        if error>0.03:failures.append(f'{label}: geometry error {error}; expected {a}, got {b}')
    for path in paths:
        native=json.loads(Path(path).read_text(encoding='utf-8'));key=(native['style'],native['mode'],native['kind']);expected=source[key]
        if native['reference_sha256']!=hashlib.sha256((ROOT/'tests/fixtures/combobox-anchor-browser.json').read_bytes()).hexdigest():failures.append(f'{key}: stale reference digest')
        if len(native['phases'])!=len(expected['phases']):failures.append(f'{key}: phase count differs')
        for a,b in zip(expected['phases'],native['phases']):
            states+=1;label=f'{key}/{a["op"]}'
            if a['op']!=b['op']:failures.append(label+': phase mismatch')
            a,b=a['state'],b['state']
            for name in ['anchor','input','popup']:box(a[name],b[name],label+'/'+name)
            if [o['name'] for o in a['options']]!=[o['name'] for o in b['options']]:failures.append(label+': option order differs')
            for x,y in zip(a['options'],b['options']):box(x['box'],y['box'],label+'/'+x['name'])
            if b['expanded'] is not True:failures.append(label+': popup not expanded')
        for reference_phase,phase in zip(expected['phases'],native['phases']):
            _,pixel=read_png(ROOT/phase['frame']);background=pixel(880,630);r=phase['state']['options'][0]['box']
            theme=reference_phase['state']['portalTheme'];popup=phase['state']['popup'];color=theme['backgroundRgba']
            if color[3]==255:
                actual=pixel(round(popup['x']+popup['width']/2),round(popup['y']+popup['height'])-2)
                if max(abs(a-b) for a,b in zip(actual,color[:3]))>2:failures.append(f'{key}/{phase["op"]}: native popup background {actual} differs from source {color}')
            if theme['highlight'] and theme['highlight']['backgroundRgba'][3]==255:
                option=next(o['box'] for o in phase['state']['options'] if o['name']==theme['highlight']['name'])
                actual=pixel(round(option['x']+option['width'])-40,round(option['y']+option['height']/2));color=theme['highlight']['backgroundRgba']
                if max(abs(a-b) for a,b in zip(actual,color[:3]))>2:failures.append(f'{key}/{phase["op"]}: native highlight {actual} differs from source {color}')
            ink=sum(sum(abs(x-y) for x,y in zip(pixel(px,py),background))>60
                for py in range(round(r['y'])+5,round(r['y'])+22)
                for px in range(round(r['x'])+8,round(r['x'])+72))
            if ink<30:failures.append(f'{key}/{phase["op"]}: native option label not visibly painted ({ink} ink pixels)')
    return {'scenes':len(paths),'states':states,'boxes':boxes,'max_geometry_error':maximum,'failures':failures,'full_component_parity':False,'scope':'explicit committed geometry refs and bare ChipsInput; open/resize/fractional transform/reset; geometry, source theme colors and native label ink, not full raster/motion parity'}
if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--output',type=Path);parser.add_argument('paths',nargs='+');a=parser.parse_args();r=compare(a.paths)
    if a.output:a.output.write_text(json.dumps(r,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
    print(json.dumps(r,indent=2,ensure_ascii=False));raise SystemExit(bool(r['failures']))
