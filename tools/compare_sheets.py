"""Compare actual official and native Sheet boxes and paint across edges, themes and breakpoints."""
import math
import json
import sys
from pathlib import Path
from png_pixels import read_png
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1]/"artifacts"
scenes=json.loads((root/"browser-sheets.json").read_text(encoding="utf-8"))
ids={"content","header","title","description","fields","name-label","name","footer","save","cancel","sheet-close"}
count=0;maximum=0.0;surfaces=0;ink_checks=0;shadow_samples=0
assert len(scenes)==16
for scene in scenes:
    style,mode,side=(scene[k] for k in ("style","mode","side"))
    for narrow in (False,True):
        suffix="-narrow" if narrow else ""
        name=f"sheets-{style}-{mode}-{side}{suffix}"
        native={r["id"]:r for r in json.loads((root/f"native-{name}.json").read_text(encoding="utf-8"))}
        expected={r["id"]:r for r in scene["narrow" if narrow else "nodes"] if r["id"] in ids}
        assert expected.keys()==ids,(name,"reference parts missing")
        assert ids<=native.keys(),(name,"native parts missing",ids-native.keys())
        for id,row in expected.items():
            delta=max(abs(native[id]["box"][key]-value) for key,value in row["box"].items())
            maximum=max(maximum,delta);assert delta<0.03,(name,id,delta,native[id]["box"],row["box"]);count+=1
        size,reference=read_png(root/f"browser-{name}.png")
        native_size,paint=read_png(root/f"native-{name}.png")
        width=480 if narrow else 960
        assert size==native_size==(width,720)
        popup=expected["content"]["box"]
        outside={"top":(width//2,700),"bottom":(width//2,20),"right":(20,400),"left":(width-20,400)}[side]
        inside=(int(popup["x"])+8,int(popup["y"])+8)
        for x,y in (outside,inside):
            assert max(abs(a-b) for a,b in zip(reference(x,y),paint(x,y)))<=2,(name,"surface",x,y,reference(x,y),paint(x,y));surfaces+=1
        for distance in (1,2,4,6,8,12,20):
            if side=="top":x,y=width//2,math.ceil(popup["y"]+popup["height"])+distance
            elif side=="bottom":x,y=width//2,math.floor(popup["y"])-distance-1
            elif side=="right":x,y=math.floor(popup["x"])-distance-1,360
            else:x,y=math.ceil(popup["x"]+popup["width"])+distance,360
            assert max(abs(a-b) for a,b in zip(reference(x,y),paint(x,y)))<=2,(name,"shadow profile",distance,reference(x,y),paint(x,y))
            shadow_samples+=1
        # These are actual glyph/icon contrast checks, not a claim of identical edge rasterization.
        background=paint(*inside)
        for id in ("title","description","name-label","sheet-close"):
            b=expected[id]["box"];ink=0
            for y in range(max(0,int(b["y"])),min(720,int(b["y"]+b["height"]))):
                for x in range(max(0,int(b["x"])),min(width,int(b["x"]+b["width"]))):
                    if max(abs(a-bg) for a,bg in zip(paint(x,y),background))>20:ink+=1
            assert ink>3,(name,id,"missing actual text/icon ink");ink_checks+=1
print(f"{count} Sheet boxes across 32 native windows match the official browser (max {maximum:.6f}px); {surfaces} surface and {ink_checks} glyph/icon and {shadow_samples} shadow-profile checks passed")
