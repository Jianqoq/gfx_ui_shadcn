"""Compare real Label pointer/Tab/Enter outcomes and physical portal paint inheritance."""
import argparse,hashlib,json
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
SOURCE=ROOT/"tests/fixtures/label-pointer-browser.json"
def pixel(image,box):return image.getpixel((int(box["x"]+box["width"]/2),int(box["y"]+box["height"]/2)))[:3]
def compare(paths,complete):
    source=json.loads(SOURCE.read_text(encoding="utf-8"))
    for path,expected in source["sources"].items():
        if hashlib.sha256((ROOT/path).read_bytes()).hexdigest()!=expected:raise ValueError(f"Official source changed: {path}")
    reference=hashlib.sha256(SOURCE.read_bytes()).hexdigest();cases={(r["style"],r["mode"],r["name"]):r for r in source["reports"]};seen,differences,paint,states=set(),[],[],0
    for path in paths:
        native=json.loads(Path(path).read_text(encoding="utf-8"));key=(native["style"],native["mode"],native["name"])
        if key in seen:raise ValueError(f"Duplicate case {key}")
        seen.add(key);expected=cases[key]
        if not native.get("capture_completed") or native.get("reference_sha256")!=reference:raise ValueError(f"Incomplete/stale native scene {key}")
        if [p["op"] for p in native["phases"]]!=[p["op"] for p in expected["phases"]]:raise ValueError(f"Wrong operation sequence {key}")
        for actual,browser in zip(native["phases"],expected["phases"],strict=True):
            if actual!=browser:differences.append({"case":key,"native":actual,"official":browser})
            states+=1
        if native["keyboard"]["state"]!=expected["keyboard"]["state"]:differences.append({"case":key,"native_keyboard":native["keyboard"]["state"],"official_keyboard":expected["keyboard"]["state"]})
        if native["stationary"]!=expected["stationary"]:differences.append({"case":key,"native_stationary":native["stationary"],"official_stationary":expected["stationary"]})
        source_frame=ROOT/expected["keyboard"]["frame"]
        if hashlib.sha256(source_frame.read_bytes()).hexdigest()!=expected["keyboard"]["frameSha256"]:raise ValueError(f"Stale browser frame {key}")
        with Image.open(ROOT/native["frame"]) as image,Image.open(source_frame) as browser:
            if image.size!=(700,600) or image.convert("RGBA").getchannel("A").getextrema()!=(255,255):raise ValueError(f"Incomplete native frame {key}")
            for name in ["group-swatch","portal-swatch"]:
                actual=pixel(image,native["swatches"][name]);target=pixel(browser,expected["keyboard"]["swatches"][name])
                if max(abs(a-b) for a,b in zip(actual,target,strict=True))>2:paint.append({"case":key,"part":name,"native":actual,"official":target})
    if complete and seen!=set(cases):raise ValueError(f"Incomplete matrix missing={set(cases)-seen} extra={seen-set(cases)}")
    return {"native_scenes":len(seen),"native_states":states,"native_pointer_attempts":states*4,"native_keyboard_sequences":len(seen),"native_cursor_observations":states*5+len(seen)*3,"source_scenes":len(cases),"full_matrix_complete":seen==set(cases),"differences":differences,"paint_differences":paint,"paint_samples":len(seen)*2,"reference_sha256":reference,"full_component_parity":False,"scope":["pointer-only Label groups","explicit Auto/Inherited child overrides","native disability and peer selectors","physical portal pointer and opacity domains","actual pointer/Tab/Enter","hit-target cursor declarations and stationary peer changes"],"not_compared":["full raster equality","arbitrary custom Label content"]}
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("captures",nargs="+");p.add_argument("--complete",action="store_true");p.add_argument("--output");a=p.parse_args();r=compare(a.captures,a.complete);text=json.dumps(r,indent=2)
    if a.output:Path(a.output).write_text(text+"\n",encoding="utf-8")
    print(text);raise SystemExit(bool(r["differences"] or r["paint_differences"]))
