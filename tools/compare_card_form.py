"""Check composed native Card form behavior and geometry against pinned installed source."""
import argparse
import hashlib
import json
from pathlib import Path
repo=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("directory",nargs="?",type=Path,default=repo/"artifacts")
parser.add_argument("--output",type=Path)
args=parser.parse_args()
reference=repo/"tests/fixtures/card-form-browser.json"
source=json.loads(reference.read_text(encoding="utf-8"))
manifest=json.loads((repo/"upstream/manifest.json").read_text(encoding="utf-8"))
assert source["commit"]==manifest["commit"]
for file,digest in source["sources"].items():
    assert hashlib.sha256((repo/file).read_bytes()).hexdigest()==digest
states=boxes=relations=0
maximum=0.0
for expected in source["reports"]:
    style,mode=expected["style"],expected["mode"]
    actual=json.loads((args.directory/f"native-card-form-{style}-{mode}.json").read_text(encoding="utf-8"))
    assert (actual["style"],actual["mode"],actual["capture_completed"])==(style,mode,True)
    for native,browser in zip(actual["phases"],expected["phases"],strict=True):
        context=(style,mode,browser["phase"])
        for field in ("phase","data","controls","focused","save_disabled"):
            assert native[field]==browser[field],(context,field,native[field],browser[field])
        assert len(native["controls"])==3
        relations+=3
        rows={row["id"]:row["box"] for row in native["boxes"]}
        for row in browser["boxes"]:
            delta=max(abs(rows[row["id"]][field]-value) for field,value in row["box"].items())
            assert delta<0.03,(context,row["id"],delta,rows[row["id"]],row["box"])
            maximum=max(maximum,delta)
            boxes+=1
        states+=1
assert (states,boxes,relations)==(52,572,156),(states,boxes,relations)
report={"profiles":len(source["reports"]),"retained_states":states,"part_and_control_boxes":boxes,
        "label_relationships":relations,"max_box_delta":maximum,
        "reference_sha256":hashlib.sha256(reference.read_bytes()).hexdigest(),
        "scope":["Label pointer activation","Checkbox Space / Switch Enter",
                 "actual input and checked state","save disabled state and action count",
                 "focus order","live light/dark and Card size changes","retained control identity"],
        "not_claimed":"Native AutomationSnapshot.name is authored metadata; platform-computed accessible-name equivalence and glyph raster equivalence are separate gates."}
output=args.output or args.directory/"card-form-comparison.json"
output.write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
print(json.dumps(report,indent=2))
