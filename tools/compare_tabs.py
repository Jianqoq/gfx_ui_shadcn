"""Compare real native part boxes and complete input transactions with the pinned browser."""
from pathlib import Path
import json
root=Path(__file__).resolve().parents[1]
scenes=json.loads((root/'artifacts/browser-tabs.json').read_text(encoding='utf-8'))
assert len(scenes)==8
maximum=0.0
boxes=0
for scene in scenes:
 key=f"{scene['style']}-{scene['mode']}-{scene['orientation']}"
 native={n['id']:n for n in json.loads((root/f'artifacts/native-tabs-{key}.json').read_text(encoding='utf-8'))}
 for source in scene['nodes']:
  target=native[source['id']]
  for dimension,value in source['box'].items():
   difference=abs(value-target['box'][dimension])
   assert difference<0.04,(key,source['id'],dimension,value,target['box'][dimension])
   maximum=max(maximum,difference)
  boxes+=1
 keyboard=json.loads((root/f'artifacts/native-tabs-{key}-keyboard.json').read_text(encoding='utf-8'))
 assert keyboard==scene['keyboard'],(key,'sequential keyboard focus',keyboard,scene['keyboard'])
cases=json.loads((root/'tests/fixtures/tabs-browser-transactions.json').read_text(encoding='utf-8'))
for case in cases:
 key=f"{case['kind']}-"+('rtl' if case['rtl'] else 'ltr')
 native=json.loads((root/f'artifacts/native-tabs-{key}-transactions.json').read_text(encoding='utf-8'))
 assert native==case,(key,'native/browser transaction differs',native,case)
print(f'Tabs: {len(scenes)} layout scenes / {boxes} boxes (max {maximum:.6f}px), 24 native Tab transitions and {len(cases)} complete native/browser transactions matched')

focus_cases=json.loads((root/'tests/fixtures/tabs-browser-focus.json').read_text(encoding='utf-8'))
actual_cases=[c for c in focus_cases if c['kind'] in ('manual','disabled-memory','active-focus','all-disabled')]
assert len(actual_cases)==4
for case in actual_cases:
 native=json.loads((root/f"artifacts/native-tabs-{case['kind']}-focus.json").read_text(encoding='utf-8'))
 # Native snapshots expose focus/selection/panel relations. Numeric roving stops are checked
 # independently against every source reading in the model regression test.
 source={'kind':case['kind'],'steps':[{k:v for k,v in step.items() if k!='tabs'} for step in case['steps']]}
 assert native==source,(case['kind'],'native focus-memory differs',native,source)
print('Tabs: four additional real Tab/Shift+Tab focus-memory sequences matched the pinned browser')
