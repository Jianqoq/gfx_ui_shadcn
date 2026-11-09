"""Compare actual native and pinned browser direction-context acceptance windows."""
import json, sys
from pathlib import Path
root = Path(__file__).resolve().parents[1]
artifacts = root / 'artifacts'
fixture = 'directions-fragment' if '--fragment' in sys.argv else 'directions'
maximum = 0.0
boxes = 0
for style in ('nova', 'vega'):
    for mode in ('light', 'dark'):
        native = json.loads((artifacts/f'native-{fixture}-{style}-{mode}.json').read_text(encoding='utf-8'))
        browser = json.loads((artifacts/f'browser-{fixture}-{style}-{mode}.json').read_text(encoding='utf-8'))
        assert native['steps'] == browser['steps'], (style, mode, 'keyboard transitions')
        for phase in ('initial', 'final'):
            actual = {node['id']: node['box'] for node in native[phase]}
            expected = {node['id']: node['box'] for node in browser[phase]}
            assert actual.keys() == expected.keys(), (style, mode, phase, actual.keys() ^ expected.keys())
            for name, bounds in expected.items():
                delta = max(abs(actual[name][axis]-bounds[axis]) for axis in ('x', 'y', 'width', 'height'))
                assert delta < .04, (style, mode, phase, name, actual[name], bounds)
                maximum = max(maximum, delta)
                boxes += 1
print(f'Direction: {boxes} matching native/browser boxes; max delta {maximum:.8f}px; 16 matching keyboard transitions')
