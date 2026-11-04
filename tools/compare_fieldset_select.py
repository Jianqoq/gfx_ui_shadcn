"""Compare actual native FieldSet/select values, constraints and real Core capabilities."""
import argparse
import hashlib
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/fieldset-select-browser.json"


def wanted(state):
    controls = []
    for control in state["controls"]:
        control = {key: value for key, value in control.items() if key not in {"opacity", "box"}}
        control["nativeDisabled"] = control["effectiveDisabled"]
        control["nativeFocusable"] = not control["effectiveDisabled"]
        controls.append(control)
    return {**state, "controls": controls}


def arrow_contrast(initial, disabled, initial_box, disabled_box):
    """Measure the same actual chevron stroke before/after compositing, independent of its raster."""
    def origin(box):
        # The pinned 16px chevron occupies the control's right decoration area.
        return round(box["x"] + box["width"] - 26), round(box["y"] + box["height"] / 2 - 8)
    with Image.open(ROOT/initial).convert("RGB") as before, Image.open(ROOT/disabled).convert("RGB") as after:
        before_origin, after_origin = origin(initial_box), origin(disabled_box)
        bg_before = before.getpixel((before_origin[0] + 8, before_origin[1] + 1))
        bg_after = after.getpixel((after_origin[0] + 8, after_origin[1] + 1))
        old_ink = new_ink = 0
        for dy in range(2,14):
            for dx in range(16):
                pixel=before.getpixel((before_origin[0] + dx, before_origin[1] + dy))
                contrast=sum(abs(x-y) for x,y in zip(pixel,bg_before))/3
                if contrast>20:
                    old_ink += contrast
                    pixel=after.getpixel((after_origin[0] + dx, after_origin[1] + dy))
                    new_ink += sum(abs(x-y) for x,y in zip(pixel,bg_after))/3
        if old_ink < 20:
            raise ValueError("No actual chevron stroke found in native/source control bounds")
        return new_ink / old_ink


def compare(paths, complete):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    for path, expected in source["sources"].items():
        if hashlib.sha256((ROOT/path).read_bytes()).hexdigest() != expected:
            raise ValueError(f"official source changed: {path}")
    reference_hash = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases = {(r["style"], r["mode"], r["name"]): r for r in source["reports"]}
    seen, differences, states, frames, opacity_checks = set(), [], 0, 0, 0
    for path in paths:
        native = json.loads(Path(path).read_text(encoding="utf-8"))
        key = (native["style"], native["mode"], native["name"])
        if key in seen:
            raise ValueError(f"duplicate native report: {key}")
        seen.add(key)
        expected = cases[key]
        if not native.get("capture_completed") or native.get("reference_sha256") != reference_hash:
            raise ValueError(f"incomplete or stale native capture: {path}")
        if [p["op"] for p in native["phases"]] != [p["op"] for p in expected["phases"]]:
            raise ValueError(f"native phase sequence differs: {key}")
        for actual, browser in zip(native["phases"], expected["phases"], strict=True):
            target = wanted(browser["state"])
            if actual["state"] != target:
                for field in sorted(set(target) | set(actual["state"])):
                    if actual["state"].get(field) != target.get(field):
                        differences.append({"case": key, "phase": actual["op"], "field": field,
                                            "native": actual["state"].get(field), "official": target.get(field)})
            if browser.get("frame"):
                if not actual.get("frame"):
                    raise ValueError(f"missing native frame: {key}/{actual['op']}")
                for frame in [browser["frame"], actual["frame"]]:
                    with Image.open(ROOT/frame) as image:
                        if image.convert("RGBA").getchannel("A").getextrema() != (255,255):
                            raise ValueError(f"capture does not paint its complete canvas: {frame}")
                        if image.size != (600,600):
                            raise ValueError(f"wrong capture size: {frame}")
                frames += 1
            states += 1
        if native["name"] == "single-selected":
            initial=next(p for p in native["phases"] if p["op"]=="initial")
            source_initial=next(p for p in expected["phases"] if p["op"]=="initial")
            for actual,browser in zip(native["phases"],expected["phases"],strict=True):
                if actual["op"] not in {"inner-disabled","outer-disabled"}:continue
                for name in ["legend","body"]:
                    control=next(c for c in browser["state"]["controls"] if c["name"]==name)
                    if not control["effectiveDisabled"]:continue
                    first=next(c for c in source_initial["state"]["controls"] if c["name"]==name)
                    source_ratio=arrow_contrast(source_initial["frame"],browser["frame"],first["box"],control["box"])
                    native_ratio=arrow_contrast(initial["frame"],actual["frame"],initial["boxes"][name],actual["boxes"][name])
                    if abs(source_ratio-0.5)>0.08:
                        raise ValueError(f"source no longer has the authored half-opacity chevron: {key}/{actual['op']}/{name}")
                    if abs(native_ratio-source_ratio)>0.08:
                        differences.append({"case":key,"phase":actual["op"],"field":f"{name} disabled chevron opacity",
                                            "native":native_ratio,"official":source_ratio})
                    opacity_checks+=1
    if complete and seen != set(cases):
        raise ValueError(f"native matrix incomplete; missing={sorted(set(cases)-seen)} extra={sorted(seen-set(cases))}")
    return {"native_scenes":len(seen),"native_states":states,"source_scenes":len(cases),
            "full_matrix_complete":seen==set(cases),"recorded_scope_differences":len(differences),
            "differences":differences,"frame_pairs":frames,"disabled_chevron_checks":opacity_checks,"reference_sha256":reference_hash,
            "full_component_parity":False,
            "scope":["native selectedness and programmatic setters/reset","own versus inherited disability",
                     "real Core disabled/focus capabilities","form entries/constraints","input/change callbacks","disabled chevron pixel contrast"],
            "not_compared":["full raster equality","wrapper geometry/baseline","native popup interactions","portal ancestry boundaries"]}


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures",nargs="+")
    parser.add_argument("--complete",action="store_true")
    parser.add_argument("--output")
    args=parser.parse_args()
    report=compare(args.captures,args.complete)
    data=json.dumps(report,ensure_ascii=False,indent=2)
    if args.output:Path(args.output).write_text(data+"\n",encoding="utf-8")
    print(data)
    raise SystemExit(bool(report["differences"]))
