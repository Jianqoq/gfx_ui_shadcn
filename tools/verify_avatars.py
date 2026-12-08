"""Compare actual native/reference Avatar boxes and text-free image/blend/ring pixels."""
import json
from pathlib import Path
from PIL import Image
root=Path(__file__).resolve().parents[1]
references=json.loads((root/'tests/fixtures/avatars-browser.json').read_text())
count=0; pixels=0; maximum=0
for case in references:
    style=case['style']
    native={r['id']:r for r in json.loads((root/f'artifacts/native-avatars-{style}.json').read_text())}
    source={r['id']:r for r in case['rows'] if r['box']['width']>0 and r['box']['height']>0 and r['display']!='none'}
    for name,row in source.items():
        assert name in native, f'{style}: missing {name}'
        for axis in ['x','y','width','height']:
            delta=abs(row['box'][axis]-native[name]['box'][axis]);maximum=max(maximum,delta)
            assert delta<0.08,(style,name,axis,row['box'],native[name]['box'])
        count+=1
    a=Image.open(root/f'artifacts/native-avatars-{style}.png').convert('RGB')
    b=Image.open(root/f'artifacts/browser-avatars-{style}.png').convert('RGB')
    for name in ['light-group-large-count-icon','dark-group-large-count-icon']:
        box=source[name]['box'];x0,y0=round(box['x']),round(box['y']);width,height=round(box['width']),round(box['height'])
        # Away from the stroke intersection, both renderers must preserve the same width,
        # centered phase and antialias coverage. Intersecting contour corner coverage can differ.
        for fraction in [1/3,2/3]:
            for offset in range(width):
                for point in [(x0+offset,y0+round(height*fraction)),(x0+round(width*fraction),y0+offset)]:
                    assert max(abs(x-y) for x,y in zip(a.getpixel(point),b.getpixel(point)))<=5,(style,name,'SVG stroke width/phase',point,a.getpixel(point),b.getpixel(point))
                    pixels+=1
    for mode in ['light','dark']:
        for direction in ['ltr', 'rtl']:
            box = source[f'{mode}-{direction}-wrapped-count']['box']
            point = (round(box['x'] + 3), round(box['y'] + box['height'] / 2))
            assert max(abs(x-y) for x,y in zip(a.getpixel(point),b.getpixel(point))) <= 3, (style,mode,direction,point)
            pixels += 1
        for name in ('badge-default', 'badge-large'):
            icon = source[f'{mode}-{name}-badge-icon']['box']
            badge = source[f'{mode}-{name}-badge']['box']
            cx = round(icon['x'] + icon['width'] / 2)
            cy = round(icon['y'] + icon['height'] / 2)
            fill_point = (cx, round(badge['y'] + 1))
            native_fill, browser_fill = a.getpixel(fill_point)[0], b.getpixel(fill_point)[0]
            for dx, dy in ((-2, 0), (1, 0), (0, -2), (0, 1)):
                point = (cx + dx, cy + dy)
                actual, expected = a.getpixel(point)[0], b.getpixel(point)[0]
                expected_ink = expected - browser_fill
                native_ink = actual - native_fill
                assert abs(expected_ink) > 80, (style, mode, name, point, expected_ink)
                if abs(icon['x'] - round(icon['x'])) < 0.0001:
                    assert abs(actual - expected) <= 3, (style, mode, name, point, actual, expected)
                else:
                    # Chromium and native place a fractional SVG stroke at different pixel phases.
                    # Compare the presence and polarity of all four arms of the visible cross.
                    assert (
                        native_ink * expected_ink > 0
                        and 2 * abs(native_ink) >= abs(expected_ink)
                    ), (style, mode, name, point, actual, expected)
                pixels += 1
        for case_name in (
            'group-default', 'standalone-overlap', 'cross-group-overlap', 'clipped-overlap',
            'identity-transform-overlap', 'translated-overlap',
            'identity-blur-overlap', 'opaque-overlap', 'nested-filter-overlap',
        ):
            badge = source[f'{mode}-{case_name}-a-badge']['box']
            # This point is inside the first badge and inside the later Avatar.
            point = (round(badge['x'] + badge['width'] - 2), round(badge['y'] + 3))
            actual, expected = a.getpixel(point), b.getpixel(point)
            assert max(abs(x-y) for x,y in zip(actual,expected)) <= 2, (style, mode, case_name, point, actual, expected)
            pixels += 1
        for name in ['default','small','large','missing','no-src']:
            box=source[f'{mode}-{name}']['box']
            for dx,dy in [(box['width']/2,0),(0,box['height']/2),(box['width']/2,2)]:
                # Fractional side edges have different browser/native pixel coverage. Keep
                # the full geometry check, but sample only shared integer-axis paint here.
                if dx==0 and abs(box['x']-round(box['x']))>0.0001:
                    continue
                point=(round(box['x']+dx),round(box['y']+dy))
                difference=max(abs(x-y) for x,y in zip(a.getpixel(point),b.getpixel(point)))
                assert difference<=3,(style,name,mode,point,a.getpixel(point),b.getpixel(point))
                pixels+=1
        for name in ['portrait','wide']:
            box=source[f'{mode}-{name}']['box'];point=(round(box['x']+box['width']/2),round(box['y']+box['height']/3))
            assert max(abs(x-y) for x,y in zip(a.getpixel(point),b.getpixel(point)))<=2
            pixels+=1
print(f'Avatar: {count} native/reference boxes, maximum raw delta {maximum:.6f}px, {pixels} actual image/border/blend/SVG samples passed')
