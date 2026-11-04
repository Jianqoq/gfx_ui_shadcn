"""Compare actual native Slider focus and pointer proposals to independent browser measurements."""
import argparse
import hashlib
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/slider-paint-browser.json"


def finite_number(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def compare(paths, complete, source_path=SOURCE):
    source = json.loads(source_path.read_text(encoding="utf-8"))
    for path, expected in source["sources"].items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != expected:
            raise ValueError(f"official source changed: {path}")
    reference_hash = hashlib.sha256(source_path.read_bytes()).hexdigest()
    cases = {(r["style"], r["mode"], r["name"]): r for r in source["reports"]}
    seen, differences, states = set(), [], 0

    def box(label, actual, expected):
        for key in ["x", "y", "width", "height"]:
            if not finite_number(actual[key]) or abs(actual[key]-expected[key]) > 0.025:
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
            box(f"{label}/control", current["control"]["box"], expected["control"]["box"])
            thumbs = expected["thumbs"]
            if len(current["thumbs"]) != len(thumbs):
                differences.append(f"{label}: visible thumb count {len(current['thumbs'])} vs {len(thumbs)}")
            for index, (thumb, wanted) in enumerate(zip(current["thumbs"], thumbs)):
                box(f"{label}/thumb{index}", thumb["box"], wanted["box"])
                if not finite_number(thumb["now"]) or thumb["now"] != wanted["now"]:
                    differences.append(f"{label}/thumb{index}: value {thumb['now']} vs {wanted['now']}")
                if type(thumb["focused"]) is not bool or thumb["focused"] != wanted["focused"]:
                    differences.append(f"{label}/thumb{index}: focused {thumb['focused']} vs {wanted['focused']}")
            states += 1
    if complete and seen != set(cases):
        raise ValueError(f"native matrix incomplete: missing={sorted(set(cases)-seen)}")
    return {"native_scenes": len(seen), "native_states": states, "source_scenes": len(cases),
            "full_matrix_complete": seen == set(cases), "recorded_scope_differences": len(differences),
            "differences": differences, "full_component_parity": False,
            "reference_sha256": reference_hash,
            "scope": ["actual platform focus and keyboard sequence", "overlap and expanded-hit pointer proposals",
                      "Control/thumb boxes and numeric semantics"]}


def main(source_path=SOURCE):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", nargs="+")
    parser.add_argument("--complete", action="store_true")
    parser.add_argument("--output")
    args = parser.parse_args()
    report = compare(args.captures, args.complete, source_path)
    text = json.dumps(report, ensure_ascii=False, indent=2)
    if args.output:
        Path(args.output).write_text(text+"\n", encoding="utf-8")
    print(text)
    return int(bool(report["differences"]))


if __name__ == "__main__":
    raise SystemExit(main())
