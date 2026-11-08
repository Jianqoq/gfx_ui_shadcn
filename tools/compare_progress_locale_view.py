"""Actual native/browser locale windows: text, raw input, ownership, boxes and solid track pixels."""
import json
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
ART=ROOT/"artifacts"
def compare():
    source=json.loads((ROOT/"tests/fixtures/progress-locale-view-browser.json").read_text(encoding="utf-8"))
    boxes=pixels=strings=0; maximum=0
    for profile in source["profiles"]:
        name=profile["style"]+"-"+profile["mode"]
        native=json.loads((ART/("native-progress-locale-"+name+".json")).read_text(encoding="utf-8-sig"))
        owners=None
        for actual,expected in zip(native,profile["frames"],strict=True):
            assert actual["phase"]==expected["phase"]
            current=[row["owner"] for row in actual["rows"]]
            if owners is None:owners=current;assert len(set(owners))==8
            else:assert current==owners
            phase=actual["phase"]
            image=Image.open(ART/("native-progress-locale-"+name+"-"+phase+".png")).convert("RGB")
            browser=Image.open(ART/("browser-progress-locale-"+name+"-"+phase+".png")).convert("RGB")
            assert image.size==browser.size==(840,500)
            for row,ref in zip(actual["rows"],expected["rows"],strict=True):
                assert row["locale"]==ref["locale"]
                for field in ["bits","text","value_text"]:
                    assert row[field]==ref[field],(name,phase,row["locale"],field,row[field],ref[field])
                strings+=2
                for field in ["box","track","indicator"]:
                    for axis,value in ref[field].items():
                        delta=abs(row[field][axis]-value);maximum=max(maximum,delta)
                        assert delta<=.03,(name,phase,row["locale"],field,axis,row[field],ref[field])
                    boxes+=1
                box=ref["track"]
                for p in [.05,.5,.95]:
                    xy=(int(box["x"]+box["width"]*p),int(box["y"]+box["height"]/2))
                    assert image.getpixel(xy)==browser.getpixel(xy),(name,phase,row["locale"],xy,image.getpixel(xy),browser.getpixel(xy))
                    pixels+=1
    result={"profiles":4,"frames_per_profile":4,"locales":8,"boxes":boxes,"text_pairs":strings,"solid_samples":pixels,"max_box_delta":maximum,
            "status":"in_progress","scope":"Default locale formatting, raw inputs, Value render callbacks and stable owners. Explicit Intl options, platform AT and text/DPR raster gates remain."}
    (ART/"progress-locale-view-comparison.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8",newline="\n")
    print(json.dumps(result))
if __name__=="__main__":compare()
