"""Compare actual presented pixels inside the source thumb's outside ring, excluding text/track.

This narrow interior-ring check is not a whole raster or animation proof. Two RGB levels allow
8-bit compositing/rounding; samples stay inside the halo, away from anti-aliased boundaries.
Run with the acceptance Python environment containing Pillow.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path
from PIL import Image
from compare_slider_paint import ROOT

SOURCE = ROOT / "tests/fixtures/slider-press-browser.json"

def compare(paths, complete=False):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    for path, sha in source["sources"].items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != sha:
            raise ValueError(f"official source changed: {path}")
    sha = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases = {(r["style"], r["mode"], r["name"]):r for r in source["reports"]}
    differences, samples, seen = [], 0, set()
    for path in paths:
        native = json.loads(Path(path).read_text(encoding="utf-8"))
        key = native["style"], native["mode"], native["name"]
        if key not in cases or key in seen or not native.get("capture_completed") or native.get("reference_sha256") != sha:
            raise ValueError(f"duplicate, incomplete or stale native scene: {key}")
        seen.add(key)
        phases = cases[key]["phases"]
        if [p["op"] for p in native["phases"]] != [p["op"] for p in phases]:
            raise ValueError(f"native phase sequence differs: {key}")
        for actual, expected in zip(native["phases"], phases):
            source_frame = (ROOT / expected["frame"]).resolve()
            native_frame = (ROOT / actual["frame"]).resolve()
            if source_frame == native_frame:
                raise ValueError("native framebuffer must be independent of the source image")
            with Image.open(source_frame) as expected_image, Image.open(native_frame) as actual_image:
                expected_image, actual_image = expected_image.convert("RGB"), actual_image.convert("RGB")
                if expected_image.size != (600,400) or actual_image.size != (600,400):
                    raise ValueError("this scale-one pixel oracle requires an actual 600x400 framebuffer")
                for index, thumb in enumerate(expected["state"]["thumbs"]):
                    b = thumb["box"]
                    x, y = math.floor(b["x"]+b["width"]/2), math.floor(b["y"])-2
                    for dx in [-1,0,1]:
                        target, current = expected_image.getpixel((x+dx,y)), actual_image.getpixel((x+dx,y))
                        error = max(abs(a-b) for a,b in zip(target,current))
                        if error > 2:
                            differences.append({"case":key,"phase":actual["op"],"thumb":index,"xy":[x+dx,y],"source_rgb":target,"native_rgb":current,"max_error":error})
                        samples += 1
    if complete and seen != set(cases):
        raise ValueError(f"native pixel matrix incomplete: missing={sorted(set(cases)-seen)}")
    return {"native_scenes":len(seen),"source_scenes":len(cases),"full_matrix_complete":seen == set(cases),
            "samples":samples,"differences":differences,
            "difference_count":len(differences),"reference_sha256":sha,"full_component_parity":False,
            "scope":"actual scale-one pixels inside the outside ring; does not prove full raster, complete shadows or motion"}

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures",nargs="+")
    parser.add_argument("--output")
    parser.add_argument("--complete", action="store_true")
    args = parser.parse_args()
    result = compare(args.captures, args.complete)
    if args.output:
        Path(args.output).write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8",newline="\n")
    print(json.dumps({k:v for k,v in result.items() if k!="differences"},indent=2))
    raise SystemExit(int(bool(result["differences"])))
