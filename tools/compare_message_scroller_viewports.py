"""Check native viewport and floating-button evidence against the pinned official browser."""
from pathlib import Path
import argparse
import hashlib
import json
import shutil

ROOT = Path(__file__).resolve().parents[1]
DOCUMENT = ROOT / "docs/message-scroller-viewport-native.json"
SOURCE = ROOT / "tests/fixtures/message-scroller-browser.json"
BUTTON_SOURCE = ROOT / "tests/fixtures/message-scroller-button-browser.json"
BOX_FIELDS = ("x", "y", "width", "height")
PAIRS = {"default": "default", "start": "start", "middle": "middle", "nearest": "nearest",
         "prepend": "prepend", "end": "end", "append": "append-no-follow"}
BUTTON_PAIRS = {
    "default": "initial",
    "button-hover": "hover",
    "button-pressed": "pressed",
    "button-clicked": "clicked",
    "button-keyboard": "keyboard",
    "button-space": "afterSpace",
}
INPUT = {"wheel-up": 288, "keyboard-home": 0, "keyboard-end": 480, "thumb-end": 480,
         "thumb-interrupted": 0, "button-veto": 352}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def captures(freeze, binary):
    if not freeze:
        document = json.loads(DOCUMENT.read_text(encoding="utf-8"))
        assert document["source_fixture_sha256"] == sha(SOURCE), "Browser viewport oracle changed"
        assert document["button_fixture_sha256"] == sha(BUTTON_SOURCE), "Browser button oracle changed"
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


def check_box(native_boxes, name, expected, phase):
    assert name in native_boxes, f"{phase}: missing native box {name}"
    for key, value in zip(BOX_FIELDS, expected, strict=True):
        actual = native_boxes[name][key]
        assert abs(actual - value) <= .025, f"{phase}/{name}/{key}: {actual} != {value}"


def compare(reports):
    oracle = json.loads(SOURCE.read_text(encoding="utf-8"))
    button_oracle = json.loads(BUTTON_SOURCE.read_text(encoding="utf-8"))
    for relative, digest in button_oracle["sources"].items():
        assert sha(ROOT / relative) == digest, f"Browser button source changed: {relative}"
    browsers = {(report["style"], report["mode"]): report for report in oracle["reports"]}
    buttons = {(report["style"], report["mode"]): report for report in button_oracle["reports"]}
    assert len(reports) == 4 and {(r["style"], r["mode"]) for r in reports} == set(browsers) == set(buttons)
    boxes, comparisons, input_phases = 0, 0, 0
    button_boxes, button_comparisons = 0, 0
    for report in reports:
        style_mode = report["style"], report["mode"]
        expected = {p["name"]: p["snapshot"] for p in browsers[style_mode]["phases"]}
        actual = {p["name"]: p for p in report["phases"]}
        assert 0 < report["interrupted_at"] < 480, "No observed native Motion intermediate frame"
        assert set(actual) >= set(PAIRS) | set(BUTTON_PAIRS) | set(INPUT) | {"smooth-end"}, (
            "Incomplete native input scenario"
        )
        assert actual["smooth-end"]["snapshot"]["scrollTop"] == 480, "Native Motion completion regressed"
        for phase in actual.values():
            assert sha(ROOT / phase["frame"]) == phase["sha256"], f"Changed native PNG: {phase['frame']}"
        for native_name, browser_name in PAIRS.items():
            native, browser = actual[native_name]["snapshot"], expected[browser_name]
            for key in ["scrollTop", "scrollHeight", "clientHeight", "scrollable", "visibility"]:
                assert native[key] == browser[key], f"{report['style']}/{report['mode']}/{native_name}/{key}: {native[key]} != {browser[key]}"
            native_boxes = {b["name"]: b for b in native["boxes"]}
            for box in browser["boxes"]:
                check_box(native_boxes, box["name"], (box[field] for field in BOX_FIELDS), native_name)
                boxes += 1
            comparisons += 1
        for native_name, browser_name in BUTTON_PAIRS.items():
            native = actual[native_name]["snapshot"]
            browser = buttons[style_mode][browser_name]
            assert native["scrollTop"] == browser["position"], f"{native_name}: button scroll mismatch"
            native_boxes = {box["name"]: box for box in native["boxes"]}
            for direction in ("start", "end"):
                name = f"button-{direction}"
                check_box(native_boxes, name, browser[direction]["box"], native_name)
                check_box(native_boxes, name + "-glyph", browser[direction]["glyph"], native_name)
                button_boxes += 2
            button_comparisons += 1
        for name, position in INPUT.items():
            assert actual[name]["snapshot"]["scrollTop"] == position, f"Native input regression: {name}"
            input_phases += 1
    return {"browser_comparisons": comparisons, "compared_boxes": boxes,
            "button_comparisons": button_comparisons, "button_compared_boxes": button_boxes,
            "native_input_phases": input_phases, "native_motion_completions": len(reports)}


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
        files += [ROOT / "src/button.rs", ROOT / "src/interaction.rs", ROOT / "src/motion.rs"]
        files += sorted(p for p in (ROOT / "src/message_scroller").rglob("*.rs") if p.name != "tests.rs" and not p.name.endswith("_tests.rs"))
        files += [ROOT / "examples/message_scroller.rs", ROOT / "examples/message_scroller/capture.rs", ROOT / "examples/support/message_scroller_fixture.rs"]
        document = {"full_component_parity": False,
                    "scope": "Native viewport geometry, edge and visibility state, scroll and Motion input, and floating button bounds, keyboard and click behavior. Full raster, bottom fade, horizontal overflow, pending paint and long transcript performance remain open.",
                    "source_fixture_sha256": sha(SOURCE), "button_fixture_sha256": sha(BUTTON_SOURCE),
                    "native_sources": {p.relative_to(ROOT).as_posix(): sha(p) for p in files},
                    "comparison": result, "reports": reports}
        DOCUMENT.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(json.dumps(result))


if __name__ == "__main__":
    main()
