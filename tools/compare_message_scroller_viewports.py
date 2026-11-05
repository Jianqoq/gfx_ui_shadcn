"""Compare actual native viewport output with the pinned official browser; never certify Button/fade parity."""
from pathlib import Path
import argparse
import hashlib
import json
import shutil

ROOT = Path(__file__).resolve().parents[1]
DOCUMENT = ROOT / "docs/message-scroller-viewport-native.json"
SOURCE = ROOT / "tests/fixtures/message-scroller-browser.json"
PAIRS = {"default": "default", "start": "start", "middle": "middle", "nearest": "nearest",
         "prepend": "prepend", "end": "end", "append": "append-no-follow"}
INPUT = {"wheel-up": 288, "keyboard-home": 0, "keyboard-end": 480, "thumb-end": 480, "thumb-interrupted": 0}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def captures(freeze, binary):
    if not freeze:
        document = json.loads(DOCUMENT.read_text(encoding="utf-8"))
        assert document["source_fixture_sha256"] == sha(SOURCE), "Browser oracle changed"
        for relative, digest in document["native_sources"].items():
            assert sha(ROOT / relative) == digest, f"Native source changed: {relative}"
        return document["reports"]
    reports = []
    for style in ["nova", "vega"]:
        for mode in ["light", "dark"]:
            report = json.loads((ROOT / f"artifacts/native-message-scroller-{style}-{mode}.json").read_text(encoding="utf-8"))
            assert report["capture_completed"] and report["binary_sha256"] == sha(binary), "Rebuild and recapture all four windows"
            for phase in report["phases"]:
                original = ROOT / phase["frame"]
                assert sha(original) == phase["sha256"], f"Native PNG changed: {original}"
                target = ROOT / "docs/screenshots" / original.name
                shutil.copyfile(original, target)
                phase["frame"] = target.relative_to(ROOT).as_posix()
            reports.append(report)
    return reports


def compare(reports):
    oracle = json.loads(SOURCE.read_text(encoding="utf-8"))
    browsers = {(report["style"], report["mode"]): report for report in oracle["reports"]}
    assert len(reports) == 4 and {(r["style"], r["mode"]) for r in reports} == set(browsers)
    boxes, comparisons, input_phases = 0, 0, 0
    for report in reports:
        expected = {p["name"]: p["snapshot"] for p in browsers[(report["style"], report["mode"])]["phases"]}
        actual = {p["name"]: p for p in report["phases"]}
        assert 0 < report["interrupted_at"] < 480, "No observed native Motion intermediate frame"
        assert set(actual) >= set(PAIRS) | set(INPUT) | {"smooth-end"}, "Incomplete native input scenario"
        assert actual["smooth-end"]["snapshot"]["scrollTop"] == 480, "Native Motion completion regressed"
        for phase in actual.values():
            assert sha(ROOT / phase["frame"]) == phase["sha256"], f"Changed native PNG: {phase['frame']}"
        for native_name, browser_name in PAIRS.items():
            native, browser = actual[native_name]["snapshot"], expected[browser_name]
            for key in ["scrollTop", "scrollHeight", "clientHeight", "scrollable", "visibility"]:
                assert native[key] == browser[key], f"{report['style']}/{report['mode']}/{native_name}/{key}: {native[key]} != {browser[key]}"
            native_boxes = {b["name"]: b for b in native["boxes"]}
            for box in browser["boxes"]:
                name = box["name"]
                if name.startswith("button-"):
                    continue  # Floating Button is explicitly outside this viewport checkpoint.
                assert name in native_boxes, f"Missing actual native box: {name}"
                for key in ["x", "y", "width", "height"]:
                    assert abs(native_boxes[name][key] - box[key]) <= .025, f"{native_name}/{name}/{key}: {native_boxes[name][key]} != {box[key]}"
                boxes += 1
            comparisons += 1
        for name, position in INPUT.items():
            assert actual[name]["snapshot"]["scrollTop"] == position, f"Native input regression: {name}"
            input_phases += 1
    return {"browser_comparisons": comparisons, "compared_boxes": boxes, "native_input_phases": input_phases, "native_motion_completions": len(reports)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    parser.add_argument("--binary", type=Path)
    args = parser.parse_args()
    assert not args.freeze or args.binary, "--freeze requires the final built --binary"
    reports = captures(args.freeze, args.binary)
    result = compare(reports)
    if args.freeze:
        files = [ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "src/theme.rs", ROOT / "src/message_scroller.rs", ROOT / "src/data.rs", ROOT / "src/bindings.rs", ROOT / "src/native_alias.rs"]
        files += sorted(p for p in (ROOT / "src/message_scroller").rglob("*.rs") if p.name != "tests.rs" and not p.name.endswith("_tests.rs"))
        files += [ROOT / "examples/message_scroller.rs", ROOT / "examples/message_scroller/capture.rs", ROOT / "examples/support/message_scroller_fixture.rs"]
        document = {"full_component_parity": False,
                    "scope": "Native viewport geometry, scrolling, prepend, edge/visibility state and actual wheel/Home/End/thumb input and Motion interruption. Floating Button, bottom fade, horizontal overflow, pending-paint policy and full public subscriptions remain unaccepted.",
                    "source_fixture_sha256": sha(SOURCE), "native_sources": {p.relative_to(ROOT).as_posix(): sha(p) for p in files},
                    "comparison": result, "reports": reports}
        DOCUMENT.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(json.dumps(result))


if __name__ == "__main__":
    main()
