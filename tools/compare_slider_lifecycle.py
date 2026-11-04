"""Compare actual native dynamic Slider geometry/visibility to independent browser measurements."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/slider-lifecycle-browser.json"


def compare(paths, complete):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    for path, expected in source["sources"].items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != expected:
            raise ValueError(f"official source changed: {path}")
    reference_hash = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases = {(r["style"], r["mode"], r["name"]): r for r in source["reports"]}
    seen, differences, states = set(), [], 0

    def box(label, actual, expected):
        for key in ["x", "y", "width", "height"]:
            if abs(actual[key]-expected[key]) > 0.025:
                differences.append(f"{label}.{key}: native={actual[key]}, official={expected[key]}")

    for path in paths:
        native = json.loads(Path(path).read_text(encoding="utf-8"))
        key = native["style"], native["mode"], native["name"]
        if key in seen:
            raise ValueError(f"duplicate native scene: {key}")
        seen.add(key)
        if not native.get("capture_completed") or native.get("reference_sha256") != reference_hash:
            raise ValueError(f"incomplete or stale native scene: {path}")
        phases = cases[key]["phases"]
        if [p["op"] for p in native["phases"]] != [p["op"] for p in phases]:
            raise ValueError(f"native phase sequence differs: {key}")
        for actual, phase in zip(native["phases"], phases):
            label = f"{key}/{actual['op']}"
            current, expected = actual["state"], phase["state"]
            for part in ["root", "control", "track", "range"]:
                box(f"{label}/{part}", current[part], expected[part])
            thumbs = [t for t in expected["thumbs"] if t["visibility"] != "hidden"]
            if len(current["thumbs"]) != len(thumbs):
                differences.append(f"{label}: visible thumb count {len(current['thumbs'])} vs {len(thumbs)}")
            for index, (thumb, wanted) in enumerate(zip(current["thumbs"], thumbs)):
                box(f"{label}/thumb{index}", thumb["box"], wanted["box"])
                if thumb["now"] != wanted["now"]:
                    differences.append(f"{label}/thumb{index}: value {thumb['now']} vs {wanted['now']}")
            states += 1
    if complete and seen != set(cases):
        raise ValueError(f"native matrix incomplete: missing={sorted(set(cases)-seen)}")
    return {"native_scenes": len(seen), "native_states": states, "source_scenes": len(cases),
            "full_matrix_complete": seen == set(cases), "recorded_scope_differences": len(differences),
            "differences": differences, "full_component_parity": False,
            "reference_sha256": reference_hash,
            "scope": ["Root/Control/Track/Indicator boxes", "visible thumb boxes and numeric semantics",
                      "late mounts/remounts", "zero-size reveal and orientation/size changes"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", nargs="+")
    parser.add_argument("--complete", action="store_true")
    parser.add_argument("--output")
    args = parser.parse_args()
    report = compare(args.captures, args.complete)
    text = json.dumps(report, ensure_ascii=False, indent=2)
    if args.output:
        Path(args.output).write_text(text+"\n", encoding="utf-8")
    print(text)
    return int(bool(report["differences"]))


if __name__ == "__main__":
    raise SystemExit(main())
