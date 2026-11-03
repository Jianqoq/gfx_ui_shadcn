"""Validate real native mixed forms against the official DOM oracle, not fixture predictions."""
import json
from pathlib import Path
from PIL import Image

root=Path(__file__).resolve().parents[1]
variants=["basic","cancel-reset","no-validate","disabled-default","no-default"]
source=json.loads((root/"tests/fixtures/forms-browser.json").read_text(encoding="utf-8"))
expected={(style,variant) for style in ["nova","vega"] for variant in variants}
assert len(source)==len(expected)
assert {(s["style"],s["variant"]) for s in source}==expected
reports=[]
states=rectangles=0
for case in source:
    style,variant=case["style"],case["variant"]
    native=json.loads((root/f"artifacts/native-forms-{style}-{variant}.json").read_text(encoding="utf-8"))
    assert native["all_assertions_completed"] is True
    assert len(native["phases"])==len(case["phases"])==9
    for actual,browser in zip(native["phases"],case["phases"],strict=True):
        assert actual["op"]==browser["op"]
        a,b=actual["state"],browser["state"]
        options=b["options"]
        assert options=={"noValidate":variant=="no-validate","disabled":variant=="disabled-default","submitType":"button" if variant=="no-default" else "submit"}
        for key in ["entries","valid","focus"]:
            assert a[key]==b[key],(style,variant,actual["op"],key)
        for key in ["fruit","account","events"]:
            assert a["meta"][key]==b["meta"][key],(style,variant,actual["op"],key)
        assert a["checked"]==[{"value":v["value"],"checked":v["checked"]} for v in b["checked"]]
        assert a["bounds"].keys()==b["bounds"].keys()
        for control,rect in b["bounds"].items():
            assert all(abs(value-a["bounds"][control][key])<=0.01 for key,value in rect.items()),(style,variant,control)
            rectangles+=1
        states+=1
    for phase in [0,7]:
        for engine in ["browser","native"]:
            with Image.open(root/f"artifacts/{engine}-forms-{style}-{variant}-{phase}.png") as image:
                assert image.size==(760,640)
                if engine=="native":assert image.convert("RGBA").getchannel("A").getextrema()==(255,255),"native scene must paint its full canvas"
    reports.append(native)
(root/"artifacts/native-forms.json").write_text(json.dumps(reports,indent=2)+"\n",encoding="utf-8")
print(f"{len(reports)} real mixed-form sequences: {states} states, {rectangles} control rectangles, entry order, validity, focus, checked radios and submit/reset events match official browser behavior")
