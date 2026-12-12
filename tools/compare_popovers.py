"""Compare retained native Popover scenes against the actual pinned browser implementation."""
from pathlib import Path
import json
root=Path(__file__).resolve().parents[1]
reference=json.loads((root/'artifacts/browser-popovers.json').read_text(encoding='utf-8'))
maximum=0.0
boxes=0
for scene in reference:
    style,mode,kind=scene.get('style','nova'),scene.get('mode','light'),scene.get('kind','default')
    prefix=root/f'artifacts/native-popovers-{style}-{mode}-{kind}'
    native=json.loads(Path(str(prefix)+'-state.json').read_text(encoding='utf-8'))
    events=[dict(open=value=='true',reason=reason) for item in native['events'].split(';') if item for value,reason in [item.split(':',1)]]
    assert events==scene['state']['events'],(style,mode,kind,events,scene['state']['events'])
    assert native['open']==scene['state']['open']
    assert int(native['counter'])==scene['state']['actions']
    if kind not in ('default', 'typography'):continue
    for phase,key in [('', 'nodes'),('-switched','switched')]:
        actual={node['id']:node for node in json.loads(Path(str(prefix)+phase+'.json').read_text(encoding='utf-8'))}
        for expected in scene[key]:
            node=actual[expected['id']]
            for dimension,value in expected['box'].items():
                delta=abs(node['box'][dimension]-value)
                # Floating UI rounds window translation to DPR; native automation retains the
                # precise affine, and native paint uses the shared primitive pixel fitting.
                limit=0.51 if dimension in ('x','y') else 0.04
                assert delta<=limit,(style,mode,phase,expected['id'],dimension,delta)
                maximum=max(maximum,delta)
            boxes+=1
print(f'Popover: {len(reference)} event sequences and {boxes} boxes matched; maximum raw translation difference {maximum:.6f}px')
