"""Compare native multiple-label relationships and real pointer/typing/Tab outcomes."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/label-multiple-browser.json"


def compare(directory):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    manifest = json.loads((ROOT / "upstream/manifest.json").read_text(encoding="utf-8"))
    if source["commit"] != manifest["commit"]:
        raise ValueError("Browser reference uses another upstream revision")
    for path, expected in source["sources"].items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != expected:
            raise ValueError(f"Official source changed: {path}")
    reference = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases = {(report["style"], report["mode"]): report for report in source["reports"]}
    profiles = {(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")}
    if len(source["reports"]) != 4 or set(cases) != profiles:
        raise ValueError("Incomplete source profile matrix")
    differences, names, boxes, states = [], [], [], 0
    for (style, mode), expected in cases.items():
        path = Path(directory) / f"native-label-multiple-{style}-{mode}.json"
        native = json.loads(path.read_text(encoding="utf-8"))
        if (native["style"], native["mode"]) != (style, mode):
            raise ValueError(f"Wrong native profile in {path}")
        if not native.get("capture_completed") or native.get("reference_sha256") != reference:
            raise ValueError(f"Incomplete or stale native capture: {path}")
        if [p["phase"] for p in native["phases"]] != [p["phase"] for p in expected["phases"]]:
            raise ValueError(f"Wrong operation sequence: {path}")
        for actual, browser in zip(native["phases"], expected["phases"], strict=True):
            if actual != browser:
                differences.append({"profile": [style, mode], "native": actual, "official": browser})
            states += 1
        native_box = native["wrapped_input_box"]
        source_box = expected["wrapped_input_box"]
        if len(native_box) != 4 or len(source_box) != 4:
            raise ValueError(f"Invalid wrapped input bounds in {path}")
        maximum_error = max(abs(a - b) for a, b in zip(native_box, source_box, strict=True))
        box = {"profile": [style, mode], "native": native_box, "official": source_box,
               "maximum_error": maximum_error}
        boxes.append(box)
        # Compare the pixel-fitted native bounds with Chromium's fractional CSS coordinates.
        if maximum_error > 1.0:
            differences.append({"wrapped_input_box": box})
        names.append({
            "profile": [style, mode],
            "browser_computed_name": expected["browser_computed_name"],
            "native_declared_name": native["native_declared_name"],
        })
    return {
        "profiles": len(cases),
        "association_pointer_typing_tab_states": states,
        "differences": differences,
        "reference_sha256": reference,
        "name_boundary_observations": names,
        "wrapped_input_boxes": boxes,
        "max_wrapped_input_box_error": max(box["maximum_error"] for box in boxes),
        "full_component_parity": False,
        "scope": ["ordered label IDs and their names", "actual pointer/typing/Tab outcomes",
                  "retained input and edited value", "actual responsive input font size",
                  "wrapped input layout bounds"],
        "not_compared": ["platform-computed accessible names: native declared name is a different field",
                         "full raster equality", "arbitrary content and portal association"],
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = compare(args.directory)
    text = json.dumps(report, indent=2)
    if args.output:
        args.output.write_text(text + "\n", encoding="utf-8")
    print(text)
    raise SystemExit(bool(report["differences"]))
