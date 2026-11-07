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
def ink_bounds(pixels,box,color):
    columns=[x for x in range(round(box["x"]),int(box["x"]+box["width"]))
        if any(max(abs(a-b) for a,b in zip(pixels(x,y)[:3],color,strict=True))<50
            for y in range(round(box["y"]),int(box["y"]+box["height"])))]
    assert columns, (box,color)
    return columns[0],columns[-1]+1
phases=boxes=rows=0
maximum=max_ink_width_delta=0.
font_sets=serif_font_sets=0
for expected in source["reports"]:
    style,mode=expected["style"],expected["mode"]
    actual=json.loads((args.directory/f"native-text-style-{style}-{mode}.json").read_text(encoding="utf-8"))
    assert (actual["style"],actual["mode"],actual["capture_completed"])==(style,mode,True)
    for phase,oracle in zip(actual["phases"],expected["phases"],strict=True):
        name=phase["phase"]
        assert name==oracle["phase"]
        ink={}
        for prefix in ["native","browser"]:
            size,pixels=read_png(args.directory/f"{prefix}-text-style-{style}-{mode}-{name}.png")
            assert size==(480,300)
            sample_rows=phase["rows"] if prefix=="native" else oracle["rows"]
            for row in sample_rows:
                ink[prefix,row["part"]]=ink_bounds(pixels,row["box"],row["color"])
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
            native_ink=ink["native",row["part"]]
            browser_ink=ink["browser",row["part"]]
            width_error=abs((native_ink[1]-native_ink[0])-(browser_ink[1]-browser_ink[0]))
            assert width_error<=2,(style,mode,name,row["part"],"ink width",native_ink,browser_ink,width_error)
            max_ink_width_delta=max(max_ink_width_delta,width_error)
            # after_prepare can precede lazy shaping. The palette-only state retains an
            # already-shaped buffer and must expose the actual selected native face.
            if name=="palette":
                assert row["fonts"], (style,mode,name,row["part"],"missing shaped font")
            if row["fonts"]:
                actual_families={font["family"] for font in row["fonts"]}
                source_families={font["family"] for font in reference["fonts"]}
                assert actual_families==source_families,(style,mode,name,row["part"],row["fonts"],reference["fonts"])
                if row["family"]=="serif":
                    assert row["fonts"]==reference["fonts"],(style,mode,name,row["part"],row["fonts"],reference["fonts"])
                    serif_font_sets+=1
                font_sets+=1
            rows+=1
        phases+=1
report={"profiles":len(source["reports"]),"retained_phases":phases,"part_boxes":boxes,"text_rows":rows,
    "max_box_delta":maximum,"max_ink_width_delta":max_ink_width_delta,"actual_font_sets":font_sets,"serif_font_sets":serif_font_sets,"reference_sha256":hashlib.sha256(source_path.read_bytes()).hexdigest(),
    "scope":"Actual selected generic-serif faces, font declarations, retained identity, per-field default restoration, live palette, screenshot foreground and ink widths.",
    "not_claimed":"All-script/platform fallback coverage, glyph raster equality, variable-font optical axes, relative line-height authoring, all-component style API completeness."}
assert (phases,boxes,rows)==(24,144,48),report
assert font_sets>=8 and serif_font_sets>=8,report
(args.directory/"text-style-comparison.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
print(json.dumps(report,indent=2))
