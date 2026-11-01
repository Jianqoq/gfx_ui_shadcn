"""Actual native/browser text-link geometry, colors, underline baselines and focus bands."""
import json, math
from pathlib import Path
from png_pixels import read_png
root=Path(__file__).resolve().parents[1]/"artifacts"
source=json.loads((root/"browser-prose-links.json").read_text(encoding="utf-8"))
boxes=bars=0;maximum=0.0
for scene in source:
    style=scene["style"]
    native=json.loads((root/f"native-prose-links-{style}.json").read_text(encoding="utf-8"))
    actual={row["id"]:row for row in native}
    for row in scene["idle"]:
        a=actual[row["id"]]
        delta=max(abs(a["box"][key]-value) for key,value in row["box"].items())
        maximum=max(maximum,delta);assert delta<=0.02,(style,row["id"],delta)
        assert a["href"]==row["href"],(style,row["id"],"destination")
        if row["href"] is not None:assert a["focusable"] and a["invokable"]
        if row["id"].endswith("placeholder"):assert not a["focusable"] and not a["invokable"]
        boxes+=1
    _,reference=read_png(root/f"browser-prose-links-{style}.png")
    _,paint=read_png(root/f"native-prose-links-{style}.png")
    for row in scene["idle"]:
        if not row["id"].endswith(("doc","placeholder","next","glyphs")):continue
        b=row["box"];xs=range(math.ceil(b["x"])+2,math.floor(b["x"]+b["width"])-2)
        background=255 if row["id"].startswith("light-") else 10
        ys=range(math.floor(b["y"]+b["height"]*0.75),math.ceil(b["y"]+b["height"]))
        # Locate the source stroke in the real bottom-of-line pixel data, independent of native
        # baseline arithmetic. The current 14px source styles have a fully painted 1px bar here.
        y=max(ys,key=lambda y:sum(abs(reference(x,y)[0]-background) for x in xs))
        for x in xs:
            assert max(abs(a-b) for a,b in zip(reference(x,y),paint(x,y)))<=2,(style,row["id"],"underline",x,y,reference(x,y),paint(x,y))
        bars+=1
    _,ref_hover=read_png(root/f"browser-prose-links-{style}-hover.png")
    _,native_hover=read_png(root/f"native-prose-links-{style}-hover.png")
    b=next(row["box"] for row in scene["idle"] if row["id"]=="light-doc")
    pixels=[(x,y) for y in range(math.floor(b["y"]),math.ceil(b["y"]+b["height"])) for x in range(math.ceil(b["x"])+2,math.floor(b["x"]+b["width"])-2)]
    assert abs(min(ref_hover(x,y)[0] for x,y in pixels)-min(native_hover(x,y)[0] for x,y in pixels))<=2,(style,"hover foreground")
    _,ref_placeholder=read_png(root/f"browser-prose-links-{style}-placeholder-hover.png")
    _,native_placeholder=read_png(root/f"native-prose-links-{style}-placeholder-hover.png")
    pb=next(row["box"] for row in scene["idle"] if row["id"]=="light-placeholder")
    pp=[(x,y) for y in range(math.floor(pb["y"]),math.ceil(pb["y"]+pb["height"])) for x in range(math.ceil(pb["x"])+2,math.floor(pb["x"]+pb["width"])-2)]
    assert abs(min(ref_placeholder(x,y)[0] for x,y in pp)-min(native_placeholder(x,y)[0] for x,y in pp))<=2,(style,"placeholder hover foreground")
    _,ref_focus=read_png(root/f"browser-prose-links-{style}-focus.png")
    _,native_focus=read_png(root/f"native-prose-links-{style}-focus.png")
    right=math.floor(b["x"]+b["width"]);middle=math.floor(b["y"]+b["height"]/2)
    for x in range(right,right+5):
        assert max(abs(a-b) for a,b in zip(ref_focus(x,middle),native_focus(x,middle)))<=2,(style,"auto focus",x,middle,ref_focus(x,middle),native_focus(x,middle))
print(f"{boxes} native/browser boxes match (max {maximum:.6f}px); {bars} underline bars, hover colors and focus bands match")
