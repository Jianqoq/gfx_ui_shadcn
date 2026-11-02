"""Actual native disclosure geometry, state, paint and event ordering against official Base UI."""
import json
import sys
from pathlib import Path
from png_pixels import read_png
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1]/"artifacts"
scenes=json.loads((root/"browser-collapsible.json").read_text(encoding="utf-8"))
count=0;maximum=0.0;samples=0;events=0
for scene in scenes:
    style=scene["style"];expected={r["id"]:r for r in scene["rows"]}
    actual={r["id"]:r for r in json.loads((root/f"native-collapsible-{style}.json").read_text(encoding="utf-8"))}
    assert actual.keys()<=expected.keys(),(style,"unexpected authored native nodes")
    for id,row in expected.items():
        # content-visibility:hidden retains its own padding/background, but none of its contents
        # paints or receives input. Chrome can still force descendant boxes via DOM measurement.
        if row["hiddenAncestor"] or not row["box"]["width"] or not row["box"]["height"]:continue
        assert id in actual,(style,id,"missing visible part")
        delta=max(abs(actual[id]["box"][k]-v) for k,v in row["box"].items());maximum=max(maximum,delta)
        assert delta<0.03,(style,id,delta)
        if row["expanded"] is not None:
            assert actual[id]["expanded"]==(row["expanded"]=="true"),(style,id,"expanded")
            assert actual[id]["disabled"]==(row["disabled"]=="true"),(style,id,"disabled")
        count+=1
    a=json.loads((root/f"native-collapsible-events-{style}.json").read_text(encoding="utf-8"))
    b=json.loads((root/f"browser-collapsible-events-{style}.json").read_text(encoding="utf-8"))
    assert a==b,(style,"native/browser change sequence differs",a,b);events+=len(a)
    size,source=read_png(root/f"browser-collapsible-{style}.png")
    native_size,paint=read_png(root/f"native-collapsible-{style}.png");assert size==native_size==(920,900)
    for mode in ["light","dark"]:
        initial=expected[f"{mode}-initial-panel"]["box"];found=expected[f"{mode}-found-panel"]["box"]
        row=expected[f"{mode}-default"]["box"]
        points=[(int(initial["x"])+1,int(initial["y"])+1),(int(found["x"])+1,int(found["y"])+4),(int(row["x"])+2,int(row["y"]+row["height"])-1)]
        for x,y in points:
            assert max(abs(a-b) for a,b in zip(paint(x,y),source(x,y)))<=2,(style,mode,"panel/border paint",x,y,paint(x,y),source(x,y))
            samples+=1
print(f"{count} native/browser Collapsible boxes match (max {maximum:.6f}px), {events} change events in identical order; {samples} surface/border samples match")
