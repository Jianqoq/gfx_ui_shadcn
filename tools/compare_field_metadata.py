"""Compare effective control disability, Tab traversal and actual pointer/Enter outcomes."""
import argparse
import hashlib
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/field-metadata-browser.json"


def compare(paths, complete):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    for path, expected in source["sources"].items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != expected:
            raise ValueError(f"Official source changed: {path}")
    reference = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases = {(r["style"], r["mode"], r["name"]): r for r in source["reports"]}
    seen, differences, states = set(), [], 0
    for path in paths:
        native = json.loads(Path(path).read_text(encoding="utf-8"))
        key = (native["style"], native["mode"], native["name"])
        if key in seen:
            raise ValueError(f"Duplicate native case: {key}")
        seen.add(key)
        expected = cases[key]
        if not native.get("capture_completed") or native.get("reference_sha256") != reference:
            raise ValueError(f"Incomplete/stale capture: {path}")
        if [p["op"] for p in native["phases"]] != [p["op"] for p in expected["phases"]]:
            raise ValueError(f"Wrong Field sequence: {key}")
        for actual, browser in zip(native["phases"], expected["phases"], strict=True):
            if actual != browser:
                differences.append({"case": key, "native": actual, "official": browser})
            states += 1
        if native["keyboard"] != expected["keyboard"]:
            differences.append({"case": key, "native_keyboard": native["keyboard"], "official_keyboard": expected["keyboard"]})
        with Image.open(ROOT / native["frame"]) as image:
            if image.size != (600, 600) or image.convert("RGBA").getchannel("A").getextrema() != (255, 255):
                raise ValueError(f"Incomplete frame: {key}")
    if complete and seen != set(cases):
        raise ValueError(f"Incomplete matrix: missing={set(cases)-seen}, extra={seen-set(cases)}")
    return {"native_scenes": len(seen), "native_states": states, "native_pointer_attempts": states*3,
            "native_keyboard_sequences": len(seen), "source_scenes": len(cases),
            "full_matrix_complete": seen == set(cases), "differences": differences,
            "reference_sha256": reference, "full_component_parity": False,
            "scope": ["Field data-disabled styling metadata", "independent and nested controls", "explicit context-bound input", "actual FieldSet native ancestry", "actual pointer/Tab/Enter"],
            "not_compared": ["Label pointer-events-none", "full raster equality", "Field geometry"]}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", nargs="+")
    parser.add_argument("--complete", action="store_true")
    parser.add_argument("--output")
    args = parser.parse_args()
    report = compare(args.captures, args.complete)
    data = json.dumps(report, indent=2)
    if args.output:
        Path(args.output).write_text(data+"\n", encoding="utf-8")
    print(data)
    raise SystemExit(bool(report["differences"]))
