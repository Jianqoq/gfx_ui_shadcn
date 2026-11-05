"""Compare actual native chip input, keyboard focus and retained row flow to pinned Base UI."""
from pathlib import Path
import argparse, hashlib, json
from png_pixels import read_png
ROOT=Path(__file__).resolve().parents[1]
def compare(paths):
    fixture=ROOT/'tests/fixtures/combobox-chips-browser.json'
    oracle=json.loads(fixture.read_text(encoding='utf-8'))
    for name,digest in oracle['sources'].items():
        if hashlib.sha256((ROOT/name).read_bytes()).hexdigest()!=digest: raise ValueError(f'Stale source: {name}')
    for report in oracle['reports']:
        if hashlib.sha256((ROOT/report['frame']).read_bytes()).hexdigest()!=report['frameSha256']: raise ValueError('Stale browser frame: '+report['frame'])
    source={(r['style'],r['mode'],r['direction']):r for r in oracle['reports']}
    failures=[];maximum=0.;boxes=0;states=0
    def box(a,b,label):
        nonlocal maximum,boxes
        boxes+=1;delta=max(abs(a[k]-b[k]) for k in ['x','y','width','height']);maximum=max(maximum,delta)
        if delta>0.03:failures.append(f'{label}: geometry error {delta}, source {a}, native {b}')
    for path in paths:
        native=json.loads(Path(path).read_text(encoding='utf-8'));key=(native['style'],native['mode'],native['direction']);expected=source[key]
        if native['reference_sha256']!=hashlib.sha256(fixture.read_bytes()).hexdigest():failures.append(f'{key}: stale fixture digest')
        if [p['op'] for p in native['phases']]!=[p['op'] for p in expected['phases']]:failures.append(f'{key}: phase order/count differs')
        for phase in native['phases']:
            if hashlib.sha256((ROOT/phase['frame']).read_bytes()).hexdigest()!=phase['frame_sha256']:failures.append(f'{key}: stale native frame '+phase['frame'])
        phases={p['op']:p for p in native['phases']}
        for a in expected['phases']:
            states+=1;name=a['op'];label=f'{key}/{name}'
            if name not in phases:continue
            b=phases[name];a=a['state'];b=b['state']
            for field in ['value','query','open','disabled','readOnly','veto','width','focused','events']:
                if a[field]!=b[field]:failures.append(f'{label}/{field}: source {a[field]}, native {b[field]}')
            for field in ['chips','input']:box(a[field]['box'],b[field]['box'],label+'/'+field)
            if a['chips']['role']!=b['chips']['role']:failures.append(label+': toolbar role differs')
            for field in ['disabled','readOnly','value']:
                if a['input'][field]!=b['input'][field]:failures.append(label+'/input/'+field+': differs')
            if [v['name'] for v in a['values']]!=[v['name'] for v in b['values']]:failures.append(label+': retained chip order differs')
            for x,y in zip(a['values'],b['values']):
                box(x['box'],y['box'],label+'/'+x['name']);box(x['remove']['box'],y['remove']['box'],label+'/'+x['name']+'/remove')
        # Bare ChipsInput has no disabled opacity utility in the official source. Its placeholder
        # must keep its actual raster contrast instead of inheriting the styled Input's opacity.
        if 'initial' in phases and 'disabled' in phases:
            a,b=phases['initial'],phases['disabled'];_,p=read_png(ROOT/a['frame']);_,q=read_png(ROOT/b['frame']);r=a['state']['input']['box']
            differences=sum(p(x,y)!=q(x,y) for y in range(round(r['y'])+2,round(r['y']+r['height'])-2) for x in range(round(r['x'])+2,round(r['x']+r['width'])-2))
            if differences>5:failures.append(f'{key}: disabled bare input incorrectly changes text raster ({differences} pixels)')
    return dict(scenes=len(paths),states=states,boxes=boxes,max_geometry_error=maximum,failures=failures,full_component_parity=False,scope='Source controlled chip values, callbacks, keyboard/pointer focus, RTL behavior, disabled bare editor contrast and native layout; reduced motion, not full raster/forms parity')
if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--output',type=Path);parser.add_argument('paths',nargs='+');args=parser.parse_args();result=compare(args.paths)
    if args.output:args.output.write_text(json.dumps(result,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
    print(json.dumps(result,indent=2,ensure_ascii=False));raise SystemExit(bool(result['failures']))
