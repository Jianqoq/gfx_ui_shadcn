"""Verify native standalone Trigger against actual pinned Source phases, not fixture labels."""
from pathlib import Path
import argparse,hashlib,json
ROOT=Path(__file__).resolve().parents[1]
def compare(paths):
    fixture=ROOT/'tests/fixtures/combobox-trigger-browser.json';oracle=json.loads(fixture.read_text(encoding='utf-8'))
    for name,digest in oracle['sources'].items():
        if hashlib.sha256((ROOT/name).read_bytes()).hexdigest()!=digest:raise ValueError('Stale source '+name)
    source={(r['style'],r['mode'],r['kind']):r for r in oracle['reports']}
    failures=[];maximum=0.;boxes=0;states=0
    def box(a,b,label):
        nonlocal maximum,boxes
        boxes+=1;error=max(abs(a[k]-b[k])for k in ['x','y','width','height']);maximum=max(maximum,error)
        if error>0.03:failures.append(f'{label}: geometry {error}, source={a}, native={b}')
    for path in paths:
        native=json.loads(Path(path).read_text(encoding='utf-8'));key=(native['style'],native['mode'],native['kind']);reference=source[key]
        if native['reference_sha256']!=hashlib.sha256(fixture.read_bytes()).hexdigest():failures.append(f'{key}: stale reference digest')
        if hashlib.sha256((ROOT/reference['frame']).read_bytes()).hexdigest()!=reference['frameSha256']:failures.append(f'{key}: stale Source frame')
        if [p['op']for p in reference['phases']]!=[p['op']for p in native['phases']]:failures.append(f'{key}: phase order/count differs')
        for a,b in zip(reference['phases'],native['phases']):
            states+=1;label=f'{key}/{a["op"]}'
            if 'frame'in a and hashlib.sha256((ROOT/a['frame']).read_bytes()).hexdigest()!=a['frameSha256']:failures.append(label+': stale Source phase frame')
            if hashlib.sha256((ROOT/b['frame']).read_bytes()).hexdigest()!=b['frame_sha256']:failures.append(label+': stale native frame')
            a,b=a['state'],b['state']
            for field in ['value','query','open','disabled','readOnly','ownDisabled','width','focused','events']:
                if a[field]!=b[field]:failures.append(f'{label}/{field}: source={a[field]}, native={b[field]}')
            for field in ['trigger','input','popup']:
                x,y=a[field],b[field]
                if (x is None)!=(y is None):failures.append(label+'/'+field+': visibility differs');continue
                if x is None:continue
                box(x['box'],y['box'],label+'/'+field)
                for prop in ['role','disabled','expanded','hasPopup']:
                    if x[prop]!=y[prop]:failures.append(f'{label}/{field}/{prop}: source={x[prop]}, native={y[prop]}')
                if [t['role']for t in x['controlTargets']]!=[t['role']for t in y['controlTargets']]:failures.append(label+'/'+field+': actual controls target roles differ')
            if [n['name']for n in a['options']]!=[n['name']for n in b['options']]:failures.append(label+': visible option order differs')
            for x,y in zip(a['options'],b['options']):
                box(x['box'],y['box'],label+'/'+x['name'])
                if (x['disabled']=='true')!=y['disabled']or x['selected']!=y['selected']or x['highlighted']!=y['highlighted']:failures.append(label+'/'+x['name']+': option state differs')
    return dict(scenes=len(paths),states=states,boxes=boxes,max_geometry_error=maximum,failures=failures,full_component_parity=False,scope='standalone Trigger, external/popup input, actual focus and controls targets, callback order, availability and geometry; reduced motion, not full component parity')
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--output',type=Path);p.add_argument('paths',nargs='+');a=p.parse_args();r=compare(a.paths)
    if a.output:a.output.write_text(json.dumps(r,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
    print(json.dumps(r,indent=2,ensure_ascii=False));raise SystemExit(bool(r['failures']))
