"""Check real native Input Group composition without hiding remaining ordering/layout differences."""
from pathlib import Path
from hashlib import sha256
import argparse, json, math
from PIL import Image, ImageChops, ImageStat
parser = argparse.ArgumentParser()
parser.add_argument('--case', help='Check one named scene; the report records this narrower scope.')
parser.add_argument('--windows-desktop', action='store_true',
                    help='Allow only the documented native focus wrap at the window boundary.')
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
source = root/'tests/fixtures/input-group-browser.json'
oracle = json.loads(source.read_text(encoding='utf-8'))
for path, digest in oracle['sources'].items():
    assert sha256((root/path).read_bytes()).hexdigest() == digest, path
reference = sha256(source.read_bytes()).hexdigest()
scenes = [s for s in oracle['reports'] if not args.case or s['spec']['name'] == args.case]
assert scenes, 'No matching official scenes'
differences, raster = [], []
states = 0
for scene in scenes:
    spec = scene['spec']
    key = f"{scene['style']}-{scene['mode']}-{spec['name']}"
    actual = json.loads((root/f'artifacts/native-input-group-{key}.json').read_text(encoding='utf-8'))
    assert actual['capture_completed'] and actual['reference_sha256'] == reference, key
    for expected, found in zip(scene['phases'], actual['phases'], strict=True):
        assert found['op'] == expected['op'], key
        a, b, op = found['state'], expected['state'], expected['op']
        def compare(field, actual, expected, tolerance=0):
            equal = abs(actual-expected) <= tolerance if tolerance else actual == expected
            if not equal:
                differences.append(dict(scene=key, op=op, field=field, actual=actual, expected=expected))
        for field in ['focused', 'counts']:
            compare(field, a[field], b[field])
        expected_parts = [dict(id='group', **b['group']), *b['parts']]
        for part in expected_parts:
            name = part['id']
            if name not in a['parts']:
                compare(f'{name}.present', False, True)
                continue
            native = a['parts'][name]
            for dimension, value in part['box'].items():
                compare(f'{name}.{dimension}', native['box'][dimension], value, .04)
            if part.get('tag') in ['input', 'textarea']:
                compare(f'{name}.value', native['value'], part['value'])
                compare(f'{name}.disabled', native['disabled'], part['disabled'])
                compare(f'{name}.readOnly', native['readOnly'], part['readOnly'])
                compare(f'{name}.invalid', native['invalid'], part['invalid'] == 'true')
        native = Image.open(root/found['frame']).convert('RGB')
        browser = Image.open(root/expected['frame']).convert('RGB')
        assert native.size == browser.size == (760, 540), (key, native.size, browser.size)
        box = b['group']['box']
        x, y, w, h = (box[k] for k in ['x','y','width','height'])
        for name, point in [('border', (x+w/2, y)), ('fill', (x+w/2,y+3)),
                            ('ring', (x-2,y+h/2)), ('below',(x+w/2,y+h+2)), ('canvas',(x-5,y+h/2))]:
            point = tuple(math.floor(v) for v in point)
            n, e = native.getpixel(point), browser.getpixel(point)
            if max(abs(c-d) for c,d in zip(n,e)) > 2:
                differences.append(dict(scene=key, op=op, field=f'paint.{name}', actual=n, expected=e))
        crop = (math.floor(x-5), math.floor(y-5), math.ceil(x+w+5), math.ceil(y+h+5))
        raster.append(dict(scene=key, op=op, mean_rgb_delta=sum(ImageStat.Stat(ImageChops.difference(native.crop(crop),browser.crop(crop))).mean)/3))
        states += 1


def is_native_window_wrap(difference):
    # Chromium leaves the document for its chrome; a native window wraps to its sole
    # eligible control. Preserve both observations and only allow these exact cases.
    style, mode, case = difference['scene'].split('-', 2)
    return (style in {'nova', 'vega'} and mode in {'light', 'dark'}
            and case in {'disabled', 'disabled-invalid', 'no-control'}
            and difference['op'] == 'shift-tab'
            and difference['field'] == 'focused'
            and difference['actual'] == 'outside'
            and difference['expected'] is None)


window_wraps = [diff for diff in differences if is_native_window_wrap(diff)]
unexpected = [diff for diff in differences if not args.windows_desktop or not is_native_window_wrap(diff)]
report = dict(scenes=len(scenes), states=states, differences=differences, raster=raster,
              windows_desktop=args.windows_desktop, native_window_wraps=window_wraps,
              unexpected_differences=unexpected,
              reference_sha256=reference, all_assertions_completed=not unexpected,
              full_component_parity=False,
              scope='Native composition bounds, actual focus/activation, input values/availability and root paint samples; full raster/provider acceptance remains separate.')
name = 'input-groups-comparison' + (f'-{args.case}' if args.case else '')
(root/f'artifacts/{name}.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
print(f'{len(scenes)} native group scenes / {states} states; {len(unexpected)} unexpected differences')
if args.windows_desktop:
    print(f'{len(window_wraps)} native window focus wraps recorded separately')
for difference in unexpected[:16]:
    print(difference)
if unexpected:
    raise SystemExit('Native Input Group composition differences remain')
