"""Compare actual FieldLabel actions, native disability, focus and wrapped focus paint."""
import argparse
import hashlib
import json
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
SOURCE=ROOT/"tests/fixtures/field-label-browser.json"

def samples(image,box):
    x=round(box["x"]+box["width"]/2)
    y=round(box["y"])
    return {"border":image.getpixel((x,y))[:3],"ring":image.getpixel((x,y-2))[:3]}

def compare(paths,complete):
    source=json.loads(SOURCE.read_text(encoding="utf-8"))
    for path,expected in source["sources"].items():
        if hashlib.sha256((ROOT/path).read_bytes()).hexdigest()!=expected:raise ValueError(f"Official source changed: {path}")
    reference=hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases={(r["style"],r["mode"],r["name"]):r for r in source["reports"]}
    seen,differences,pixels,states=set(),[],[],0
    for path in paths:
        native=json.loads(Path(path).read_text(encoding="utf-8"));key=(native["style"],native["mode"],native["name"])
        if key in seen:raise ValueError(f"Duplicate native case: {key}")
        seen.add(key);expected=cases[key]
        if not native.get("capture_completed") or native.get("reference_sha256")!=reference:raise ValueError(f"Incomplete/stale native capture: {key}")
        if [p["op"] for p in native["phases"]]!=[p["op"] for p in expected["phases"]]:raise ValueError(f"Wrong native FieldLabel sequence: {key}")
        for actual,browser in zip(native["phases"],expected["phases"],strict=True):
            if actual!=browser:differences.append({"case":key,"native":actual,"official":browser})
            states+=1
        if native["keyboard"]["state"]!=expected["keyboard"]["state"]:differences.append({"case":key,"native_keyboard":native["keyboard"]["state"],"official_keyboard":expected["keyboard"]["state"]})
        with Image.open(ROOT/native["frame"]) as image:
            if image.size!=(600,600) or image.convert("RGBA").getchannel("A").getextrema()!=(255,255):raise ValueError(f"Incomplete frame {key}")
            if key[2]=="wrapped":
                frame=ROOT/expected["keyboard"]["frame"]
                if hashlib.sha256(frame.read_bytes()).hexdigest()!=expected["keyboard"]["frameSha256"]:raise ValueError(f"Stale source frame {key}")
                with Image.open(frame) as browser:
                    actual=samples(image,native["labelBox"]);target=samples(browser,expected["keyboard"]["labelBox"])
                    for part in target:
                        if max(abs(a-b) for a,b in zip(actual[part],target[part],strict=True))>2:pixels.append({"case":key,"part":part,"native":actual[part],"official":target[part]})
    if complete and seen!=set(cases):raise ValueError(f"Incomplete matrix: missing={set(cases)-seen} extra={seen-set(cases)}")
    return {"native_scenes":len(seen),"native_states":states,"native_pointer_attempts":states*2,"native_keyboard_sequences":len(seen),"source_scenes":len(cases),"full_matrix_complete":seen==set(cases),"differences":differences,"focus_paint_differences":pixels,"focus_paint_samples":sum(key[2]=="wrapped" for key in seen)*2,"reference_sha256":reference,"full_component_parity":False,"scope":["direct/content/wrapped FieldLabel","Field metadata vs own native disability","native FieldSet ancestry","label association, nested interactive control and Tab/Enter","wrapped focus border and ring under disabled metadata"],"not_compared":["full raster equality","wrapper geometry","generic Label pointer-events-none"]}

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("captures",nargs="+");p.add_argument("--complete",action="store_true");p.add_argument("--output");a=p.parse_args();report=compare(a.captures,a.complete);text=json.dumps(report,indent=2)
    if a.output:Path(a.output).write_text(text+"\n",encoding="utf-8")
    print(text);raise SystemExit(bool(report["differences"] or report["focus_paint_differences"]))
