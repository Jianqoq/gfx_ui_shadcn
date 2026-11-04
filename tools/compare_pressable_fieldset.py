"""Compare native button capability scopes independently of whole-subtree ancestor gates."""
import argparse
import hashlib
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/pressable-fieldset-browser.json"


def wanted(state):
    controls = [{"name": c["name"], "effectiveDisabled": c["effectiveDisabled"],
                 "nativeDisabled": c["effectiveDisabled"] or c["ariaDisabled"],
                 "nativeFocusable": c["focusable"]} for c in state["controls"]]
    return {"state": state["state"], "controls": controls}


def compare(paths, complete):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    for path, expected in source["sources"].items():
        if hashlib.sha256((ROOT/path).read_bytes()).hexdigest() != expected:
            raise ValueError(f"Official source changed: {path}")
    reference_hash = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases = {(r["style"], r["mode"], r["name"]): r for r in source["reports"]}
    seen, differences, states, keyboard = set(), [], 0, 0
    for path in paths:
        native = json.loads(Path(path).read_text(encoding="utf-8"))
        key = (native["style"], native["mode"], native["name"])
        if key in seen:
            raise ValueError(f"Duplicate native capture: {key}")
        seen.add(key)
        expected = cases[key]
        if not native.get("capture_completed") or native.get("reference_sha256") != reference_hash:
            raise ValueError(f"Incomplete/stale native capture: {path}")
        if [p["op"] for p in native["phases"]] != [p["op"] for p in expected["phases"]]:
            raise ValueError(f"Different native phase sequence: {key}")
        for actual, browser in zip(native["phases"], expected["phases"], strict=True):
            target = wanted(browser["state"])
            if actual["state"] != target:
                differences.append({"case": key, "op": actual["op"], "native": actual["state"], "official": target})
            states += 1
        if native["keyboard"] != expected["keyboard"]:
            differences.append({"case": key, "native": native["keyboard"], "official": expected["keyboard"]})
        keyboard += 1
        with Image.open(ROOT/native["frame"]) as image:
            if image.size != (600,700) or image.convert("RGBA").getchannel("A").getextrema() != (255,255):
                raise ValueError(f"Incomplete native frame: {native['frame']}")
    if complete and seen != set(cases):
        raise ValueError(f"Incomplete native matrix: missing={set(cases)-seen} extra={seen-set(cases)}")
    return {"native_scenes":len(seen),"native_states":states,"native_button_readings":states*8,
            "keyboard_sequences":keyboard,"source_scenes":len(cases),"full_matrix_complete":seen==set(cases),
            "differences":differences,"recorded_scope_differences":len(differences),"reference_sha256":reference_hash,
            "full_component_parity":False,"scope":["own versus inherited native disability","first legend and nested FieldSet",
            "independent native interaction handles","real disabled/focus semantics","native pointer focus and keyboard Tab"],
            "not_compared":["full raster equality","wrapper geometry","non-native render props","portal boundaries",
            "native callback UI events; accepted callbacks have separate source and Rust unit regressions"]}


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures",nargs="+")
    parser.add_argument("--complete",action="store_true")
    parser.add_argument("--output")
    args=parser.parse_args()
    report=compare(args.captures,args.complete)
    data=json.dumps(report,indent=2)
    if args.output:Path(args.output).write_text(data+"\n",encoding="utf-8")
    print(data)
    raise SystemExit(bool(report["differences"]))
