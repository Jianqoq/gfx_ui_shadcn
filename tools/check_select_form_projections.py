"""Compare the actual native Select reader with official browser FormData/Validity states."""
import json
from pathlib import Path

root=Path(__file__).resolve().parents[1]
cases=json.loads((root/"tests/fixtures/select-form-cases.json").read_text(encoding="utf-8"))
source=json.loads((root/"tests/fixtures/select-forms-browser.json").read_text(encoding="utf-8"))
expected={(style,case["name"]) for style in ["nova","vega"] for case in cases}
assert len(source)==len(expected)
assert {(row["style"],row["name"]) for row in source}==expected
reports=[]
states=entries=0
for row in source:
    suffix=f'select-form-{row["style"]}-{row["name"]}'
    native=json.loads((root/f"artifacts/native-{suffix}.json").read_text(encoding="utf-8"))
    assert native["all_assertions_completed"] is True
    assert len(native["phases"])==2
    for actual,browser in zip(native["phases"],row["phases"][:2],strict=True):
        assert actual["op"]==browser["op"]
        assert actual["snapshot"]==browser["state"]["snapshot"],(suffix,actual["op"])
        states+=1
        entries+=len(actual["snapshot"]["entries"])
    # These are controlled official Roots. This records the browser's own reset result;
    # it does not assert that a native form host/reset dispatcher has been implemented.
    assert row["phases"][2]["op"]=="reset"
    assert row["phases"][2]["state"]==row["phases"][1]["state"]
    reports.append(native)
(root/"artifacts/native-select-form-projections.json").write_text(json.dumps(reports,indent=2)+"\n",encoding="utf-8")
print(f"{len(reports)} real native form projections: {states} states and {entries} successful entries match official FormData/Validity; controlled browser reset evidence retained")
