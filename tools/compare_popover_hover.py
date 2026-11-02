"""Compare actual native hover transactions with the pinned Base browser implementation."""
from pathlib import Path
import json

root = Path(__file__).resolve().parents[1]
scenes = json.loads((root / 'artifacts/browser-popover-hover.json').read_text(encoding='utf-8'))
expected = {'rest-and-corridor', 'close-delay', 'fast-click-sticks', 'patient-click-closes',
            'hover-switch-and-escape', 'hover-controlled', 'hover-veto', 'hover-disabled', 'hover-modal'}
assert len(scenes) == len(expected) and {s['name'] for s in scenes} == expected
boolean = {'true': True, 'false': False}
for scene in scenes:
    name = scene['name']
    kind = name if name in {'hover-controlled', 'hover-veto', 'hover-disabled', 'hover-modal'} else 'hover'
    native = json.loads((root / f'artifacts/native-popovers-nova-light-{kind}-{name}.json').read_text(encoding='utf-8'))
    events = [dict(open=boolean[value], reason=reason) for item in native['events'].split(';') if item
              for value, reason in [item.split(':', 1)]]
    complete = [boolean[item] for item in native['complete'].split(';') if item]
    assert native['name'] == name
    assert events == scene['state']['events'], (name, events, scene['state']['events'])
    assert complete == scene['state']['complete'], (name, complete, scene['state']['complete'])
    assert native['focused'] == scene['focused'], (name, native['focused'], scene['focused'])
    assert native['open'] == scene['state']['open'], name
    assert int(native['counter']) == scene['state']['actions'], name
print(f'Popover hover: {len(scenes)} native/browser event, completion, focus and activation sequences matched')
