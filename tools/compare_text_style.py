"""Compare actual native sparse root declarations to pinned official browser components."""
import argparse
import hashlib
import json
from pathlib import Path
from png_pixels import read_png
repo=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("directory",nargs="?",type=Path,default=repo/"artifacts")
args=parser.parse_args()
source_path=repo/"tests/fixtures/text-style-browser.json"
source=json.loads(source_path.read_text(encoding="utf-8"))
assert source["commit"]==json.loads((repo/"upstream/manifest.json").read_text(encoding="utf-8"))["commit"]
for name,digest in source["sources"].items():
    assert hashlib.sha256((repo/name).read_bytes()).hexdigest()==digest
def delta(a,b):
    return max(abs(a[key]-value) for key,value in b.items())
def has_ink(pixels,box,color):
    return any(max(abs(a-b) for a,b in zip(pixels(x,y)[:3],color,strict=True))<12
        for x in range(round(box["x"]),int(box["x"]+box["width"]))
        for y in range(round(box["y"]),int(box["y"]+box["height"])))
phases=boxes=rows=0
maximum=0.
for expected in source["reports"]:
    style,mode=expected["style"],expected["mode"]
    actual=json.loads((args.directory/f"native-text-style-{style}-{mode}.json").read_text(encoding="utf-8"))
    assert (actual["style"],actual["mode"],actual["capture_completed"])==(style,mode,True)
    for phase,oracle in zip(actual["phases"],expected["phases"],strict=True):
        name=phase["phase"]
        assert name==oracle["phase"]
        for prefix in ["native","browser"]:
            size,pixels=read_png(args.directory/f"{prefix}-text-style-{style}-{mode}-{name}.png")
            assert size==(480,300)
            sample_rows=phase["rows"] if prefix=="native" else oracle["rows"]
            for row in sample_rows:
                assert has_ink(pixels,row["box"],row["color"]),(prefix,style,mode,name,row)
        actual_boxes={row["id"]:row["box"] for row in phase["boxes"]}
        for row in oracle["boxes"]:
            error=delta(actual_boxes[row["id"]],row["box"])
            assert error<.03,(style,mode,name,row["id"],error)
            maximum=max(maximum,error)
            boxes+=1
        for row,reference in zip(phase["rows"],oracle["rows"],strict=True):
            for key in ["part","family","weight","font_size","line_height","color"]:
                assert row[key]==reference[key],(style,mode,name,key,row,reference)
            error=delta(row["box"],reference["box"])
            assert error<.03,(style,mode,name,row["part"],error)
            maximum=max(maximum,error)
            rows+=1
        phases+=1
report={"profiles":len(source["reports"]),"retained_phases":phases,"part_boxes":boxes,"text_rows":rows,
    "max_box_delta":maximum,"reference_sha256":hashlib.sha256(source_path.read_bytes()).hexdigest(),
    "scope":"Actual font declarations, retained identity, per-field default restoration, live palette and screenshot foreground presence.",
    "not_claimed":"Generic-serif face selection, glyph raster or exact glyph width equivalence, relative line-height authoring, all-component style API completeness."}
assert (phases,boxes,rows)==(24,144,48),report
(args.directory/"text-style-comparison.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
print(json.dumps(report,indent=2))
