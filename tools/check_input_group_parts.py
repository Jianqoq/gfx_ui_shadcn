"""Compare actual native InputGroupButton/Text parts with hash-verified official renders."""
from pathlib import Path
from hashlib import sha256
import json,math
from PIL import Image,ImageChops,ImageStat
root=Path(__file__).resolve().parents[1]
file=root/'tests/fixtures/input-group-parts-browser.json'
oracle=json.loads(file.read_text(encoding='utf-8'))
for path,digest in oracle['sources'].items():
    assert sha256((root/path).read_bytes()).hexdigest()==digest,path
reference_sha256=sha256(file.read_bytes()).hexdigest()
differences=[];raster=[];states=0
for scene in oracle['reports']:
    key='-'.join(scene[k] for k in ['style','mode','size','variant'])
    actual=json.loads((root/f'artifacts/native-input-group-parts-{key}.json').read_text(encoding='utf-8'))
    assert actual['reference_sha256']==reference_sha256 and actual['capture_completed'],key
    for expected,found in zip(scene['phases'],actual['phases'],strict=True):
        assert found['op']==expected['op'],key
        op=expected['op'];a=found['state'];b=expected['state']
        for field in ['focused','count']:
            if a[field]!=b[field]:differences.append(dict(scene=key,op=op,field=field,actual=a[field],expected=b[field]))
        for part in ['action','note','copy']:
            for field,value in b['parts'][part]['box'].items():
                if abs(a['parts'][part]['box'][field]-value)>0.04:
                    differences.append(dict(scene=key,op=op,field=f'{part}.{field}',actual=a['parts'][part]['box'][field],expected=value))
        native=Image.open(root/found['frame']).convert('RGB');browser=Image.open(root/expected['frame']).convert('RGB')
        assert native.size==browser.size==(400,180),(key,native.size,browser.size)
        box=b['parts']['action']['box'];x=box['x'];y=box['y'];w=box['width'];h=box['height']
        for name,point in [('fill',(x+4,y+h/2)),('ring',(x-2,y+h/2)),('below',(x+w/2,y+h+2)),('canvas',(x+w+5,y+h/2))]:
            point=tuple(math.floor(v) for v in point)
            n=native.getpixel(point);v=browser.getpixel(point)
            if max(abs(c-d) for c,d in zip(n,v))>2:
                differences.append(dict(scene=key,op=op,field=name,actual=n,expected=v))
        crop=(18,18,math.ceil(x+w+6),math.ceil(y+h+6))
        raster.append(dict(scene=key,op=op,mean_rgb_delta=sum(ImageStat.Stat(ImageChops.difference(native.crop(crop),browser.crop(crop))).mean)/3))
        states+=1
report=dict(scenes=len(oracle['reports']),states=states,differences=differences,button_raster=raster,
    all_assertions_completed=not differences,reference_sha256=reference_sha256,full_component_parity=False,
    scope='Actual Button/Text parts: dimensions, inherited text, hover/focus/pressed geometry, activation count, fill/ring/shadow samples. Whole Input Group composition and full text/vector raster fidelity remain incomplete.')
(root/'artifacts/input-group-parts-comparison.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
print(f"{len(oracle['reports'])} native Input Group part scenes / {states} states; {len(differences)} behavior/geometry/paint-sample differences")
for difference in differences[:12]:print(difference)
if differences:raise SystemExit('Native Input Group part differences remain')
