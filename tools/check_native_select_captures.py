"""Check actual native select input/form results; keep geometry/raster differences explicit."""
import argparse,hashlib,json,fnmatch
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--scene');p.add_argument('--geometry',action='store_true');args=p.parse_args()
source=ROOT/'tests/fixtures/native-select-cases.json'
oracle=json.loads((ROOT/'tests/fixtures/native-select-browser.json').read_text(encoding='utf-8'))
keys=json.loads((ROOT/'tests/fixtures/native-select-semantics-browser.json').read_text(encoding='utf-8'))
assert oracle['case_sha256']==keys['case_sha256']==hashlib.sha256(source.read_bytes()).hexdigest()
assert oracle['appearance_clock']=='native-render-timeline'
assert oracle['capture_sha256']==hashlib.sha256((ROOT/'reference/capture-native-selects.mjs').read_bytes()).hexdigest()

rows=[];differences=[];states=0;keyboard_states=0;pointer_states=0
for scene in oracle['reports']:
    key=f"{scene['style']}-{scene['mode']}-{scene['name']}"
    if args.scene and not fnmatch.fnmatchcase(key,args.scene):continue
    actual=json.loads((ROOT/f'artifacts/native-html-select-{key}.json').read_text(encoding='utf-8'))
    assert actual['case_sha256']==oracle['case_sha256'] and actual['all_assertions_completed'],key
    def compare(found,wanted,op):
        global states
        for field in ('value','index','entries','valueMissing','valid','willValidate','events','focused'):
            if found[field]!=wanted[field]:differences.append({'scene':key,'op':op,'field':field,'native':found[field],'browser':wanted[field]})
        states+=1
    geometry=[]
    for a,b in zip(actual['phases'],scene['phases'],strict=True):
        assert a['op']==b['op'],key
        compare(a['state'],b['state'],a['op'])
        if scene['style']=='vega' and scene['mode']=='light' and scene['name']=='single-default' and a['op']=='initial':
            box=b['state']['control']['box'];point=(round(box['x']+box['width']/2),round(box['y']+box['height']+1))
            native=Image.open(ROOT/a['frame']).convert('RGB').getpixel(point)
            browser=Image.open(ROOT/b['frame']).convert('RGB').getpixel(point)
            if max(abs(x-y) for x,y in zip(native,browser))>2:differences.append({'scene':key,'op':a['op'],'field':'vega-shadow','native':native,'browser':browser})
        if b['state']['multiple']:
            def content_ink(file,box):
                crop=(round(box['x']+12),round(box['y']+5),round(box['x']+box['width']-32),round(box['y']+box['height']-5))
                pixels=Image.open(ROOT/file).convert('RGB').crop(crop)
                return pixels.width>0 and pixels.height>0 and max(hi-lo for lo,hi in pixels.getextrema())>32
            expected_ink=content_ink(b['frame'],b['state']['control']['box'])
            if expected_ink and not content_ink(a['frame'],a['state']['wrapper']['box']):differences.append({'scene':key,'op':a['op'],'field':'option-content-paint','native':False,'browser':True})
        delta={k:a['state']['wrapper']['box'][k]-v for k,v in b['state']['wrapper']['box'].items()};geometry.append(delta)
    if len(actual['keyboard'])>1:
        expected=next(r for r in keys['reports']if r['name']==scene['name'])['keyboard'][1:]
        for a,b in zip(actual['keyboard'],expected,strict=True):
            assert a['op']==b['op'] or a['op']=='initial-after-tab' and b['op']=='Tab'
            compare(a['state'],b['state'],a['op']);keyboard_states+=1
    if actual.get('pointer'):
        opened,chosen,reopened=actual['pointer']
        assert opened['state']['open'] and chosen['state']['value']=='b' and not chosen['state']['open'] and chosen['state']['focused'],(key,'actual pointer selection')
        assert reopened['same_option_node'] and not reopened['state']['open'],(key,'retained option and Escape')
        pointer_states+=3
    rows.append({'scene':key,'wrapper_deltas':geometry,'keyboard_states':max(0,len(actual['keyboard'])-1)})
assert rows,'No scenes checked'
report={'scenes':len(rows),'states':states,'keyboard_states':keyboard_states,'pointer_states':pointer_states,'differences':differences,'geometry':rows,'full_component_parity':False,'scope':'Actual input/change event order, selection identity, form projection and captured wrapper geometry; popup/raster/monitor-DPI acceptance remains separate'}
(ROOT/'artifacts/native-html-select-comparison.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
print(f'{len(rows)} actual native scenes / {states} states; {keyboard_states} keyboard states; {pointer_states} pointer states; {len(differences)} behavior/paint differences')
for diff in differences[:12]:print(json.dumps({**diff, 'native':len(diff['native']), 'browser':len(diff['browser'])} if diff['field']=='events' else diff))
if differences:raise SystemExit('Native select semantic differences require correction')
if args.geometry and any(abs(d)>=.03 for r in rows for delta in r['wrapper_deltas']for d in delta.values()):raise SystemExit('Wrapper geometry still differs; see recorded deltas')
