"""Independent rich Accordion layout, interaction and straight underline paint comparison."""
import json
from pathlib import Path
from png_pixels import read_png
root=Path(__file__).resolve().parents[1]/"artifacts"
maximum=0.0
boxes=states=paint_samples=bars=0
for style in ("nova","vega"):
 for mode in ("light","dark"):
  prefix=f"accordion-rich-{style}-{mode}"
  native=json.loads((root/f"native-{prefix}.json").read_text(encoding="utf-8"))
  browser=json.loads((root/f"browser-{prefix}.json").read_text(encoding="utf-8"))
  assert native["steps"]==browser["steps"]
  assert len(native["states"])==len(browser["states"])==6
  for a,e in zip(native["states"],browser["states"]):
   phase=a["phase"];assert phase==e["phase"]
   actual={n["id"]:n["box"]for n in a["boxes"]}
   expected={n["id"]:n["box"]for n in e["boxes"]}
   assert actual.keys()==expected.keys(),(style,mode,phase,actual.keys()^expected.keys())
   for name,b in expected.items():
    delta=max(abs(actual[name][k]-b[k])for k in ("x","y","width","height"))
    assert delta<.04,(style,mode,phase,name,actual[name],b)
    maximum=max(maximum,delta);boxes+=1
   size,reference=read_png(root/f"browser-{prefix}-{phase}.png")
   nsize,observed=read_png(root/f"native-{prefix}-{phase}.png")
   assert size==nsize==(760,650)
   if phase in ("initial","hover"):
    background=reference(750,640)
    def colored(x,y):return max(abs(v-b)for v,b in zip(reference(x,y),background))>8
    def clear(x,y):return max(abs(v-b)for v,b in zip(reference(x,y),background))<=3
    for node in e["boxes"]:
     if node["id"] not in ("guide","orders","placeholder"):continue
     assert node["underline"]=="underline" and node["underlineOffset"]=="3px"
     for rect in node["fragments"]:
      left,right=round(rect["x"])+2,round(rect["x"]+rect["width"])-2
      rows=[]
      for y in range(round(rect["y"]+rect["height"])-3,round(rect["y"]+rect["height"])+7):
       pixels=[x for x in range(left,right)if colored(x,y)and clear(x,y-1)and clear(x,y+1)]
       rows.append((len(pixels),y,pixels))
      length,y,pixels=max(rows)
      assert length>=.45*(right-left),(style,mode,phase,node["id"],"no isolated source underline band",rect,[(n,y)for n,y,_ in rows])
      for x in pixels:
       delta=max(abs(v-b)for v,b in zip(observed(x,y),reference(x,y)))
       assert delta<=3,(style,mode,phase,node["id"],"underline",x,y,observed(x,y),reference(x,y))
       paint_samples+=1
      bars+=1
   states+=1
print(f"Rich Accordion: {states} states, {boxes} matching boxes; max delta {maximum:.8f}px; 16 matching interaction outcomes")
print(f"Native descendant underline paint: {bars} source bands, {paint_samples} isolated matching RGB samples")
