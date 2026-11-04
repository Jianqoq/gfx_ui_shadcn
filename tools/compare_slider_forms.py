"""Compare actual native Slider/Form captures to the independently recorded official browser."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/slider-form-browser.json"


def wanted(state):
    return {
        "forms": state["forms"],
        "input_values": [i["value"] for i in state["inputs"]],
        "will_validate": any(i["willValidate"] for i in state["inputs"]),
        "thumb_values": [i["now"] for i in state["inputs"]],
        "events": state["events"],
        "controlled": state["controlled"],
        "disabled": state["props"]["disabled"],
    }


def compare(paths, complete):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    for path, expected in source["sources"].items():
        actual = hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
        if actual != expected:
            raise ValueError(f"official source changed: {path}")
    reference_hash = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases = {(r["style"], r["name"]): r for r in source["reports"]}
    seen, differences, states = set(), [], 0
    for path in paths:
        native = json.loads(Path(path).read_text(encoding="utf-8"))
        key = (native["style"], native["name"])
        if key in seen:
            raise ValueError(f"duplicate native report: {key}")
        seen.add(key)
        expected = cases[key]
        if not native.get("capture_completed") or native.get("reference_sha256") != reference_hash:
            raise ValueError(f"incomplete or stale native capture: {path}")
        if [p["op"] for p in native["phases"]] != [p["op"] for p in expected["phases"]]:
            raise ValueError(f"native phase sequence differs: {key}")
        for actual, source_phase in zip(native["phases"], expected["phases"]):
            target = wanted(source_phase["state"])
            if actual["state"] != target:
                for field in sorted(set(target) | set(actual["state"])):
                    if actual["state"].get(field) != target.get(field):
                        differences.append({"case": key, "phase": actual["op"], "field": field,
                                            "native": actual["state"].get(field), "official": target.get(field)})
            states += 1
    if complete and seen != set(cases):
        raise ValueError(f"native matrix incomplete; missing={sorted(set(cases)-seen)} extra={sorted(seen-set(cases))}")
    return {"native_scenes": len(seen), "native_states": states,
            "source_scenes": len(cases), "full_matrix_complete": seen == set(cases),
            "recorded_scope_differences": len(differences), "differences": differences,
            "full_component_parity": False, "reference_sha256": reference_hash,
            "scope": ["form entries/constraints", "input values", "raw numeric semantics",
                      "controlled value and callbacks", "native reset/owner/step changes"]}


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
