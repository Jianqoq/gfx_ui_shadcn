"""Actual native Card geometry and structural paint against the pinned installed browser source."""
import json
import sys
from pathlib import Path
from png_pixels import read_png
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1]/"artifacts"
source=json.loads((root/"browser-cards.json").read_text(encoding="utf-8"))
boxes=0;maximum=0.0;samples=0
for scene in source:
    style,group=scene["style"],scene["group"]
    native=json.loads((root/f"native-cards-{style}-{group}.json").read_text(encoding="utf-8"))
    actual={row["id"]:row for row in native};expected={row["id"]:row for row in scene["rows"]}
    assert actual.keys()<=expected.keys(),(style,group,"unexpected native automation nodes")
    for identifier,row in expected.items():
        b=row["box"]
        if b["width"]==0 or b["height"]==0:continue
        assert identifier in actual,(style,group,identifier,"missing native part")
        delta=max(abs(actual[identifier]["box"][key]-value) for key,value in b.items())
        maximum=max(maximum,delta);assert delta<0.03,(style,group,identifier,delta)
        if identifier.endswith(("-title","-description","-header","-content","-footer","-action")):
            assert actual[identifier]["heading"] is None,(style,group,identifier,"invented heading")
        boxes+=1
    size,reference=read_png(root/f"browser-cards-{style}-{group}.png")
    native_size,paint=read_png(root/f"native-cards-{style}-{group}.png");assert size==native_size==(1040,1000)
    # Straight outside ring and border/background samples avoid glyph and rounded-edge raster
    # differences. They still catch layout-consuming rings, lost Vega shadows and tinted interiors.
    if group=="composition":
        for mode in ["light","dark"]:
            card=expected[f"{mode}-default"]["box"];footer=expected[f"{mode}-default-footer"]["box"]
            x=int(card["x"]);right=int(card["x"]+card["width"]);y=int(card["y"])+40
            points=[(x-1,y),(right,y),(x+4,y),(int(footer["x"]+footer["width"]-30),int(footer["y"])+10)]
            if style=="vega":points += [(x+100,int(card["y"]+card["height"])+2)]
            for px,py in points:
                a,b=paint(px,py),reference(px,py)
                assert max(abs(v-w) for v,w in zip(a,b))<=2,(style,mode,"surface paint",px,py,a,b)
                samples+=1
print(f"{boxes} native/browser Card boxes match (max {maximum:.6f}px); {samples} ring, shadow and surface samples match")
