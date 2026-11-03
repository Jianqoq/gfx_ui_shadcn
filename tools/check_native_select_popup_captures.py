"""Gate actual native popup traces and default popup geometry/palette against the browser.

Hidden-option active-descendant differences remain explicit; --strict rejects them too.
This is not whole-component, complete-raster or monitor-DPI acceptance.
"""
import argparse,hashlib,json
from pathlib import Path
from PIL import Image,ImageChops,ImageStat
r=Path(__file__).resolve().parents[1]
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--strict',action='store_true')
a=p.parse_args()
f=r/'tests/fixtures/native-select-popup-browser.json'
o=json.loads(f.read_text(encoding='utf-8'))
for field,path in [('source_sha256','upstream/base/native-select.tsx'),('host_sha256','reference/native-selects.tsx'),('case_sha256','tests/fixtures/native-select-cases.json'),('capture_sha256','reference/capture-native-select-popup.mjs')]:
    assert o[field]==hashlib.sha256((r/path).read_bytes()).hexdigest(),f'stale popup {field}'
digest=hashlib.sha256(f.read_bytes()).hexdigest()
differences=[];states=0;paint=[]
scenes=o['reports']+o['mutation_reports']
for scene in scenes:
    name=scene['name']
    n=json.loads((r/f'artifacts/native-select-popup-{name}.json').read_text(encoding='utf-8'))
    assert n['reference_sha256']==digest and n['all_assertions_completed'],name
    actual_differences=[]
    for index,(expected,actual) in enumerate(zip(scene['phases'],n['phases'],strict=True)):
        assert actual['op']==expected['op'],name
        for field,wanted in expected['state'].items():
            if actual['state'][field]!=wanted:
                diff={'op':expected['op'],'field':field,'actual':actual['state'][field],'browser':wanted}
                actual_differences.append(diff)
                hidden=field=='active' and any(node.get('id')==wanted and node.get('hidden') for node in scene['spec']['nodes'])
                assert hidden,(name,diff)
        states+=1
        if name=='single-default' and expected['state']['open']:
            browser=Image.open(r/expected['frame']).convert('RGB')
            native=Image.open(r/f'artifacts/native-select-popup-{name}-{index}.png').convert('RGB')
            # Default 14px Inter: 3 accessible 25px rows and two native 1px borders.
            box=(24,56,118,133)
            b,c=browser.crop(box),native.crop(box)
            assert b.size==c.size
            for y in range(77):
                for x in (0,93):assert c.getpixel((x,y))==b.getpixel((x,y)),('popup border',index,x,y)
            for y in (0,76):
                for x in range(94):assert c.getpixel((x,y))==b.getpixel((x,y)),('popup border',index,x,y)
            # Interior sample points avoid glyph antialiasing; they assert candidate row placement
            # and Canvas/Highlight palette, separately from full text raster differences.
            for y in (12,37,62):assert c.getpixel((2,y))==b.getpixel((2,y)),('popup highlight',index,y)
            paint.append({'op':expected['op'],'mean_rgb_delta':sum(ImageStat.Stat(ImageChops.difference(b,c)).mean)/3})
    assert len(n['differences'])==len(actual_differences),name
    differences.extend({'scene':name,**d} for d in actual_differences)
report={'scenes':len(scenes),'states':states,'differences':differences,'default_popup_paint':paint,'full_component_parity':False,'monitor_dpi_verified':False}
(r/'artifacts/native-select-popup-comparison.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
print(f"{len(scenes)} actual native popup scenes / {states} states; {len(paint)} default popup border/palette captures; {len(differences)} explicit hidden-option accessibility differences")
if a.strict and differences:raise SystemExit('Strict popup accessibility gate remains incomplete')
