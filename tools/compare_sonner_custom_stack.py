"""Check actual native pixels inside and outside the transformed percent-width custom cards."""
import json
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
COLORS={"a":(245,158,11),"b":(22,163,74),"c":(37,99,235)}
def compare():
    profiles=["nova-light-820","nova-dark-820","vega-light-820","vega-dark-820","nova-light-420","nova-dark-300"]
    rows=samples=0
    for profile in profiles:
        data=json.loads((ROOT/"artifacts"/f"native-sonner-custom-{profile}.json").read_text(encoding="utf-8-sig"))
        background=(10,10,10) if "-dark-" in profile else (255,255,255)
        assert len(data["frames"])==4
        for frame in data["frames"]:
            im=Image.open(ROOT/"artifacts"/f"native-sonner-custom-{profile}-{frame['phase']}.png").convert("RGB")
            for row in frame["rows"]:
                box=row["row"];y=int(box["y"]+box["height"]-3)
                inside=(int(box["x"]+box["width"]/2),y)
                outside=(int(box["x"]+box["width"]+4),y)
                assert im.getpixel(inside)==COLORS[row["id"]],(profile,frame["phase"],row["id"],"inside",inside,im.getpixel(inside))
                assert im.getpixel(outside)==background,(profile,frame["phase"],row["id"],"outside",outside,im.getpixel(outside))
                rows+=1;samples+=2
    result={"profiles":len(profiles),"phases":4,"rows":rows,"solid_samples":samples,
        "scope":"Actual animated custom percent-width row, nested Rect/Text projection, owner retention and unclipped paint extent; not whole Sonner/browser parity."}
    (ROOT/"artifacts/sonner-custom-stack-comparison.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8",newline="\n")
    print(json.dumps(result))
if __name__=="__main__":compare()
