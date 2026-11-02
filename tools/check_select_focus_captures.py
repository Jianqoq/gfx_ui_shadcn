"""Compare actual official/native focused and active-but-unfocused option paint."""
import json
from pathlib import Path
from PIL import Image
root=Path(__file__).resolve().parents[1]
count=0
for style in ["nova","vega"]:
 for step in [2,3]:
  prefixes=[root/f"artifacts/{kind}-select-focus-{style}-step-{step}" for kind in ["browser","native"]]
  boxes=[{row["id"]:row["box"] for row in json.loads(p.with_suffix(".json").read_text(encoding="utf-8"))} for p in prefixes]
  images=[Image.open(p.with_suffix(".png")).convert("RGB") for p in prefixes]
  for name in ["apple","banana","blueberry"]:
   colors=[]
   for image,items in zip(images,boxes):
    b=items[f"light-selected-{name}"]
    point=(round(b["x"]+b["width"]-28),round(b["y"]+b["height"]/2))
    colors.append(image.getpixel(point))
   assert max(abs(a-b) for a,b in zip(*colors))<=3,(style,step,name,colors)
   count+=1
print(f"{count} actual browser/native option paint samples match in both focus states")
