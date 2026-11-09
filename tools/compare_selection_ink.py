"""Compare actual source/native selection ink without equating font rasterizers."""
import argparse
import hashlib
import json
import math
from pathlib import Path
from PIL import Image
from evidence_json import write_json

ROOT=Path(__file__).resolve().parents[1]
BACKGROUND=(0,105,202)

def samples(image, box, ranges):
    x,y,w,h=(box[k] for k in ("x","y","width","height"))
    # Interior line-band samples avoid leading; the range, not the whole label, owns ink.
    left=max(0,math.ceil(x+1));right=min(image.width,math.floor(x+w-1))
    top=max(0,math.ceil(y+h*.25));bottom=min(image.height,math.floor(y+h*.75))
    pixels=image.load()
    selected=[pixels[px,py] for py in range(top,bottom) for px in range(left,right)
              if any(rx<=px+.5<rx+rw and ry<=py+.5<ry+rh for rx,ry,rw,rh in ranges)]
    if not selected:
        raise ValueError("capture has no interior pixels in the actual selected range")
    return selected

def extrema(pixels, target):
    return tuple((max if value>=base else min)(p[channel] for p in pixels)
                 for channel,(value,base) in enumerate(zip(target,BACKGROUND)))

def outside_changes(before, after, ranges):
    if before.size!=after.size:
        raise ValueError("selection cannot resize the capture")
    width,height=before.size
    # Antialias coverage can reach the neighboring device pixel at a logical edge.
    bands=[(math.floor(x)-1,math.floor(y)-1,math.ceil(x+w)+1,math.ceil(y+h)+1)
           for x,y,w,h in ranges]
    a,b=before.load(),after.load()
    return sum(a[x,y]!=b[x,y] for y in range(height) for x in range(width)
               if not any(x0<=x<x1 and y0<=y<y1 for x0,y0,x1,y1 in bands))

def validate_sources(root, sources):
    if not sources:
        raise ValueError("browser selection evidence has no source hashes")
    for name,expected in sources.items():
        path=root/name
        if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest()!=expected:
            raise ValueError(f"browser selection evidence is stale: {name}")

def compare(artifacts):
    reference=json.loads((ROOT/"tests/fixtures/selection-ink-browser.json").read_text(encoding="utf-8"))
    validate_sources(ROOT,reference.get("sources"))
    specs={c["id"]:c for c in json.loads((ROOT/"tests/fixtures/selection-ink-cases.json").read_text(encoding="utf-8"))}
    failures=[];readings=[]
    for profile in reference["profiles"]:
        style,mode=profile["style"],profile["mode"]
        native=json.loads((artifacts/f"native-selection-ink-{style}-{mode}.json").read_text(encoding="utf-8"))
        natives={c["id"]:c for c in native["cases"]}
        for case in profile["cases"]:
            identity=f"{style}-{mode}-{case['id']}"
            spec=specs[case["id"]];own=natives[case["id"]]
            images={}
            for backend,item in (("browser",case),("native",own)):
                image=Image.open(artifacts/f"{backend}-selection-ink-{identity}.png").convert("RGB")
                baseline=Image.open(artifacts/f"{backend}-selection-ink-{style}-{mode}-none.png").convert("RGB")
                changed=outside_changes(baseline,image,item["selection_rects"])
                if changed:failures.append(f"{identity}: {backend} changed {changed} pixels outside the selected range")
                selected_pixels=samples(image,item["box"],item["selection_rects"])
                if BACKGROUND not in selected_pixels:failures.append(f"{identity}: {backend} missing selection background")
                original_pixels=samples(baseline,item["box"],item["selection_rects"])
                increase=max(after[0]-before[0] for before,after in zip(original_pixels,selected_pixels))
                images[backend]={"pixels":selected_pixels,"outside_changes":changed,"red_increase":increase}
            foreground=spec["foreground"]
            target=spec["ink"] if foreground is None else foreground[:3]
            peaks={name:extrema(value["pixels"],target) for name,value in images.items()}
            if case["id"]=="partial":
                # Absolute AA coverage differs between font rasterizers. The source must prove
                # visible changed ink; native must change that ink only inside its actual range.
                for name,value in images.items():
                    # Adding blue background alone cannot increase red ink. Compare the same
                    # pixels before/after so an unchanged white gap never counts as painted ink.
                    if value["red_increase"]<=2:failures.append(f"{identity}: {name} did not apply the explicit foreground")
            elif foreground is not None and foreground[3]==0:
                for name,value in images.items():
                    error=max(abs(channel-base) for p in value["pixels"] for channel,base in zip(p,BACKGROUND))
                    if error>1:failures.append(f"{identity}: {name} retained original ink under transparent foreground ({error})")
            else:
                # These full-label samples have opaque glyph interiors. Verify the source's
                # own target first, rather than accepting a threshold that hides weak evidence.
                for name,peak in peaks.items():
                    error=max(abs(actual-expected) for actual,expected in zip(peak,target))
                    if error>2:failures.append(f"{identity}: {name} foreground {peak} differs from {target}")
            readings.append({"case":identity,"foreground_extrema":peaks,
                "outside_changes":{name:data["outside_changes"] for name,data in images.items()}})
    return {"schema":1,"scope":"foreground colors and range locality; not complete glyph raster parity",
            "cases":readings,"failures":failures}

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifacts",type=Path,default=ROOT/"artifacts")
    parser.add_argument("--output",type=Path,default=ROOT/"artifacts/selection-ink-comparison.json")
    args=parser.parse_args()
    result=compare(args.artifacts)
    write_json(args.output,result)
    print(f"{len(result['cases'])} source/native selections; {len(result['failures'])} failures")
    if result["failures"]:raise SystemExit("\n".join(result["failures"]))
