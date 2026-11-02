"""Compare actual native HoverCard inputs/geometry with the immutable browser reference."""
from pathlib import Path
import json
import sys
repo=Path(__file__).resolve().parents[1]
root=Path(sys.argv[1]) if len(sys.argv)>1 else repo/'artifacts'
source=json.loads((repo/'tests/fixtures/hover-cards-browser.json').read_text(encoding='utf-8'))
readings=boxes=0
maximum=0.0
for case in source:
    style,mode,kind=(case[key] for key in ['style','mode','kind'])
    prefix=root/f'native-hover-cards-{style}-{mode}-{kind}'
    actual=json.loads(Path(str(prefix)+'-state.json').read_text(encoding='utf-8'))
    assert actual==case['steps'],(style,mode,kind,actual,case['steps'])
    readings+=len(actual)
    if kind!='default':continue
    native={row['id']:row for row in json.loads(Path(str(prefix)+'.json').read_text(encoding='utf-8'))}
    for expected in case['nodes']:
        for dimension,value in expected['box'].items():
            delta=abs(native[expected['id']]['box'][dimension]-value)
            assert delta<0.04,(style,mode,expected['id'],dimension,delta)
            maximum=max(maximum,delta)
        boxes+=1
print(f'HoverCard: {len(source)} input sequences, {readings} exact readings; {boxes} boxes, maximum delta {maximum:.6f}px')
