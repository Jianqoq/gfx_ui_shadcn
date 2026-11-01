"""Component layout under matched optical sizing, plus honest default-font difference evidence."""
import json
import sys
from pathlib import Path
from png_pixels import read_png
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1]/"artifacts"
layout=json.loads((root/"browser-empty-layout.json").read_text(encoding="utf-8"))
default=json.loads((root/"browser-empty.json").read_text(encoding="utf-8"))
count=0;maximum=0.0;samples=0;default_gap=0.0
for scene in layout:
    style=scene["style"];assert scene["fontOpticalSizing"]=="none"
    native={r["id"]:r for r in json.loads((root/f"native-empty-{style}.json").read_text(encoding="utf-8"))}
    expected={r["id"]:r for r in scene["rows"]}
    assert native.keys()==expected.keys(),(style,"missing or invented authored parts")
    for id,row in expected.items():
        delta=max(abs(native[id]["box"][key]-value) for key,value in row["box"].items())
        maximum=max(maximum,delta);assert delta<0.03,(style,id,delta)
        assert row["optical"]=="none";count+=1
    for row in next(s for s in default if s["style"]==style)["rows"]:
        default_gap=max(default_gap,max(abs(native[row["id"]]["box"][key]-value) for key,value in row["box"].items()))
    size,reference=read_png(root/f"browser-empty-layout-{style}.png")
    native_size,paint=read_png(root/f"native-empty-{style}.png");assert native_size==size==(1040,1000)
    for mode in ["light","dark"]:
        media=expected[f"{mode}-icon-media"]["box"];image=expected[f"{mode}-image-art"]["box"]
        points=[(int(media["x"])+3,int(media["y"]+media["height"]/2)),(int(image["x"])+20,int(image["y"])+10),(25 if mode=="light" else 545,55)]
        for x,y in points:
            assert max(abs(a-b) for a,b in zip(paint(x,y),reference(x,y)))<=2,(style,mode,"surface",x,y)
            samples+=1
        # Check actual text ink, not just valid semantic boxes or empty backgrounds. This catches
        # a missing application foreground declaration while permitting edge raster differences.
        for suffix in ["icon-heading","icon-copy","image-heading","image-note","plain-heading"]:
            row=expected[f"{mode}-{suffix}"];b=row["box"]
            color=tuple(row["colorRgb"])
            background=reference(25 if mode=="light" else 545,55)
            contrast=max(abs(c-bg) for c,bg in zip(color,background))
            assert contrast>0
            ink=0
            for y in range(int(b["y"]),int(b["y"]+b["height"])):
                for x in range(int(b["x"]),int(b["x"]+b["width"])):
                    if max(abs(a-bg) for a,bg in zip(paint(x,y),background))>=contrast*0.5:ink+=1
            assert ink>3,(style,mode,suffix,"text foreground missing",color,ink)
print(f"{count} Empty boxes match at explicit optical-none (max {maximum:.6f}px); {samples} surface and 20 text-ink checks passed")
print(f"Unmodified browser optical-auto maximum box difference: {default_gap:.6f}px (known font-axis gap, not claimed as parity)")
