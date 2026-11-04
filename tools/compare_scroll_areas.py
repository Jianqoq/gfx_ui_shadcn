"""Compare every captured scroll phase to untouched official browser expectations."""
from pathlib import Path
import hashlib,json,math,sys
root=Path(__file__).resolve().parents[1]
reference=root/(sys.argv[1] if len(sys.argv)>1 else 'tests/fixtures/scroll-area-browser.json')
expected=json.loads(reference.read_text(encoding='utf-8'))
for relative,digest in expected['sources'].items():
    if hashlib.sha256((root/relative).read_bytes()).hexdigest()!=digest:
        raise SystemExit(f'{relative}: pinned browser source changed; recapture required')
differences=[]
def compare(a,b,path):
    if isinstance(a,dict) and isinstance(b,dict):
        for key in a:
            if key not in b: differences.append(f'{path}.{key}: missing')
            else: compare(a[key],b[key],f'{path}.{key}')
    elif isinstance(a,list) and isinstance(b,list):
        if len(a)!=len(b): differences.append(f'{path}: length differs')
        for i,(av,bv) in enumerate(zip(a,b)): compare(av,bv,f'{path}[{i}]')
    elif isinstance(a,(int,float)) and not isinstance(a,bool) and isinstance(b,(int,float)) and not isinstance(b,bool):
        # Browser layout is quantized to 1/64 CSS pixel; native scene geometry stays fractional.
        if not math.isfinite(b) or abs(a-b)>0.025: differences.append(f'{path}: browser={a} native={b}')
    elif a!=b: differences.append(f'{path}: browser={a} native={b}')
for report in expected['reports']:
    key=f"{report['style']}-{report['mode']}-{report['scene']}"
    native=root/f'artifacts/native-scroll-area-{key}.json'
    if not native.exists(): differences.append(f'{key}: native capture missing');continue
    actual=json.loads(native.read_text(encoding='utf-8'))
    if actual.get('reference_sha256')!=hashlib.sha256(reference.read_bytes()).hexdigest():
        differences.append(f'{key}: source capture changed; native rerun required');continue
    phases={p['op']:p['state'] for p in actual['phases']}
    for phase in report['phases']:
        if phase['op'] not in phases: differences.append(f"{key}.{phase['op']}: phase missing");continue
        compare(phase['state'],phases[phase['op']],key+'.'+phase['op'])
result={'scenes':len(expected['reports']),'states':sum(len(r['phases']) for r in expected['reports']),'differences':differences,'verified':False}
(root/('artifacts/'+reference.stem.replace('-browser','-comparison')+'.json')).write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8')
print(f"{result['scenes']} scenes / {result['states']} states / {len(differences)} differences")
for d in differences[:18]:print(d)
raise SystemExit(bool(differences))
