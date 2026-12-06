"""Compare native Label association and actual pointer/Tab behavior to the pinned browser."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/label-order-browser.json"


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
    expected_profiles = {(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")}
    if len(source["reports"]) != 4 or set(cases) != expected_profiles:
        raise ValueError("Incomplete source profile matrix")
    differences, states, pointer_sequences, selections = [], 0, 0, 0
    for (style, mode), expected in cases.items():
        path = Path(directory) / f"native-label-order-{style}-{mode}.json"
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
        timing_cases = ("caption", "already-focused", "release-away", "descendant", "disabled-caption", "disabled-after-tab")
        if tuple(row["phase"] for row in expected["pointer_timing"]) != timing_cases:
            raise ValueError("Incomplete pointer timing matrix")
        for actual, browser in zip(native["pointer_timing"], expected["pointer_timing"], strict=True):
            if actual != browser:
                differences.append({"profile": [style, mode], "native": actual, "official": browser})
            pointer_sequences += 1
        selection_cases = ("default-drag", "text-drag", "text-click", "text-release-away", "disabled-text-drag")
        if tuple(row["phase"] for row in expected["selection_activation"]) != selection_cases:
            raise ValueError("Incomplete selection and activation matrix")
        for actual, browser in zip(native["selection_activation"], expected["selection_activation"], strict=True):
            if actual != browser:
                differences.append({"profile": [style, mode], "native": actual, "official": browser})
            selections += 1
    return {
        "profiles": len(cases),
        "association_and_focus_states": states,
        "pointer_focus_sequences": pointer_sequences,
        "selection_activation_sequences": selections,
        "differences": differences,
        "reference_sha256": reference,
        "full_component_parity": False,
        "scope": [
            "current implicit label target after retained reorder/insertion/removal",
            "direct descendant click, caption click and authored Tab order",
            "disabled first control keeps association without forwarding to the second",
            "focus while the caption is held and after release over the label or outside",
            "authored caption selection, routed activation count, and focus",
        ],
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
