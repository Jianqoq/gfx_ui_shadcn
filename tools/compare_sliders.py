#!/usr/bin/env python3
"""Strict comparison of the explicitly recorded native Slider interaction scope."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
STATE_KEYS = ("events", "controlled", "css", "context", "orientation", "disabled", "dragging", "root", "control")
THUMB_KEYS = ("box", "now", "disabled", "focused")
OPERATIONS = ("initial", "right", "large-up", "end", "home-last", "track", "drag", "context", "css", "resize", "disabled", "blocked-track", "external")

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def project(state):
    result = {key: state[key] for key in STATE_KEYS}
    result.update({key: {"box": state[key]["box"]} for key in ("track", "range")})
    result["thumbs"] = [{key: thumb[key] for key in THUMB_KEYS} for thumb in state["thumbs"]]
    return result

def compare(expected, actual, path, differences):
    if isinstance(expected, dict):
        if not isinstance(actual, dict):
            differences.append({"path": path, "expected": expected, "actual": actual})
            return
        for key in sorted(expected.keys() | actual.keys()):
            if key not in expected or key not in actual:
                differences.append({"path": f"{path}.{key}", "expected": expected.get(key), "actual": actual.get(key), "missing": True})
            else:
                compare(expected[key], actual[key], f"{path}.{key}", differences)
    elif isinstance(expected, list):
        if not isinstance(actual, list):
            differences.append({"path": path, "expected": expected, "actual": actual})
            return
        if len(expected) != len(actual):
            differences.append({"path": path + ".length", "expected": len(expected), "actual": len(actual)})
        for i, (left, right) in enumerate(zip(expected, actual)):
            compare(left, right, f"{path}[{i}]", differences)
    elif isinstance(expected, (int, float)) and not isinstance(expected, bool):
        numeric = isinstance(actual, (int, float)) and not isinstance(actual, bool)
        tolerance = 0.025 if path.rsplit(".", 1)[-1] in ("x", "y", "width", "height") else 0
        # NaN makes an ordinary tolerance comparison false and could silently accept bad evidence.
        if not numeric or not math.isfinite(actual) or abs(expected - actual) > tolerance:
            differences.append({"path": path, "expected": expected, "actual": actual})
    elif type(expected) is not type(actual) or expected != actual:
        differences.append({"path": path, "expected": expected, "actual": actual})

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="*", type=Path)
    parser.add_argument("--expected-scenes", type=int, default=100)
    args = parser.parse_args()
    reference_path = ROOT / "tests/fixtures/slider-window-browser.json"
    reference = json.loads(reference_path.read_text(encoding="utf8"))
    for name, digest in reference["sources"].items():
        if sha(ROOT / name) != digest:
            raise ValueError(f"Official source changed: {name}")
    expected = {(r["style"], r["mode"], r["name"]): r for r in reference["reports"]}
    # Exact source identities keep independent form/lifecycle packets out of this matrix.
    # A broad prefix both parsed unrelated schemas and could count them as missing-case evidence.
    files = args.files or [ROOT / "artifacts" / f"native-slider-{style}-{mode}-{name}.json"
                           for style, mode, name in expected]
    differences = []
    seen = set()
    states = 0
    for file in files:
        report = json.loads(file.read_text(encoding="utf8"))
        key = tuple(report[k] for k in ("style", "mode", "name"))
        if key in seen or key not in expected:
            raise ValueError(f"Duplicate or unknown scene: {key}")
        seen.add(key)
        if not report["capture_completed"] or report["reference_sha256"] != sha(reference_path):
            raise ValueError(f"Incomplete or stale capture: {file}")
        if tuple(p["op"] for p in report["phases"]) != OPERATIONS:
            raise ValueError(f"Missing/reordered operations: {file}")
        for phase, source in zip(report["phases"], expected[key]["phases"]):
            compare(project(source["state"]), project(phase["state"]), "/".join(key) + "/" + phase["op"], differences)
            states += 1
    coverage = len(seen) == args.expected_scenes
    output = {"scenes": len(seen), "states": states, "expected_scenes": args.expected_scenes, "coverage_matches": coverage, "difference_count": len(differences), "differences": differences, "full_component_parity": False, "scope": "Root/control/track/range/thumb boxes; raw numeric semantics; disabled/focus/dragging/direction; controlled property and callback order. Excludes form/reset, hidden input, locale, paint, motion and high DPI."}
    (ROOT / "artifacts/slider-native-differences.json").write_text(json.dumps(output, indent=2) + "\n", encoding="utf8")
    print(f"Native Slider: {len(seen)} scenes / {states} states / {len(differences)} differences in recorded scope")
    if not coverage:
        print(f"Expected {args.expected_scenes} scenes", file=sys.stderr)
    for difference in differences[:24]:
        print(json.dumps(difference))
    return 0 if coverage and not differences else 1

if __name__ == "__main__":
    sys.exit(main())
