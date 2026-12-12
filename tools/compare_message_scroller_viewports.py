"""Check native viewport and floating-button evidence against the pinned official browser."""
from pathlib import Path
import argparse
import hashlib
import json
import shutil

from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
DOCUMENT = ROOT / "docs/message-scroller-viewport-native.json"
SOURCE = ROOT / "tests/fixtures/message-scroller-browser.json"
BUTTON_SOURCE = ROOT / "tests/fixtures/message-scroller-button-browser.json"
HORIZONTAL_SOURCE = ROOT / "tests/fixtures/message-scroller-horizontal-browser.json"
REGISTRATION_SOURCE = ROOT / "tests/fixtures/message-scroller-registration-browser.json"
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
        assert document["horizontal_fixture_sha256"] == sha(HORIZONTAL_SOURCE), "Browser horizontal oracle changed"
        assert document["registration_fixture_sha256"] == sha(REGISTRATION_SOURCE), "Browser registration oracle changed"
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


def check_fade(native, browser, label, distances):
    source_frame = ROOT / browser["frame"]
    assert sha(source_frame) == browser["sha256"], f"{label}: changed source PNG"
    _, source = read_png(source_frame)
    _, actual = read_png(ROOT / native["frame"])
    viewport = next(box for box in browser["snapshot"]["boxes"] if box["name"] == "viewport")
    left = int(viewport["x"])
    bottom = int(viewport["y"] + viewport["height"])
    # Use interior row fill samples and one point outside the viewport's mask.
    points = [(left + 166, bottom - distance) for distance in distances]
    points.append((left - 4, bottom - 5))
    for x, y in points:
        found, expected = actual(x, y), source(x, y)
        error = max(abs(a - b) for a, b in zip(found, expected, strict=True))
        assert error <= 2, f"{label}: fade pixel {(x, y)}: {found} != {expected}"
    return len(points)


def check_pending(phase, label):
    snapshot = phase["snapshot"]
    assert snapshot["scrollTop"] == 0, f"{label}: pending viewport scrolled too early"
    boxes = {box["name"]: box for box in snapshot["boxes"]}
    _, pixel = read_png(ROOT / phase["frame"])
    backdrop = pixel(int(boxes["viewport"]["x"]) - 4, int(boxes["viewport"]["y"]) + 8)
    for name in ("row-m1", "row-m2", "row-m3"):
        row = boxes[name]
        assert row["width"] > 0 and row["height"] > 0, f"{label}: pending layout was removed"
        x = int(row["x"] + row["width"] / 2)
        y = int(row["y"] + row["height"] / 2)
        assert pixel(x, y) == backdrop, f"{label}: {name} painted before the opening scroll"
    return 3


def check_registration(steps, browser):
    # The window uses the full transcript. Match the number of visible occurrences
    # of its repeated ID with the corresponding transitions in the smaller browser case.
    expected = {s["phase"]: s["visibleMessageIds"].count("shared") for s in browser["live"]}
    actions = [("start", 0, "initial"), ("repeat-first-id", 0, "register"),
               ("wheel", 40, "partial"), ("end", 552, "end")]
    for step, (action, top, phase) in zip(steps, actions, strict=True):
        assert (step["action"], step["position"]) == (action, top), step
        assert step["visible"].count("m1") == expected[phase], step
        if expected[phase] == 2:
            assert step["visible"][0] == step["visible"][-1] == "m1", step
    return len(steps)


def compare(reports):
    oracle = json.loads(SOURCE.read_text(encoding="utf-8"))
    button_oracle = json.loads(BUTTON_SOURCE.read_text(encoding="utf-8"))
    horizontal_oracle = json.loads(HORIZONTAL_SOURCE.read_text(encoding="utf-8"))
    registration_oracle = json.loads(REGISTRATION_SOURCE.read_text(encoding="utf-8"))
    for evidence in (button_oracle, horizontal_oracle, registration_oracle):
        for relative, digest in evidence["sources"].items():
            assert sha(ROOT / relative) == digest, f"Browser source changed: {relative}"
    browsers = {(report["style"], report["mode"]): report for report in oracle["reports"]}
    buttons = {(report["style"], report["mode"]): report for report in button_oracle["reports"]}
    horizontal = {(report["style"], report["mode"]): report for report in horizontal_oracle["reports"]}
    assert len(reports) == 4 and {(r["style"], r["mode"]) for r in reports} == set(browsers) == set(buttons) == set(horizontal)
    boxes, comparisons, input_phases, horizontal_comparisons, visibility_comparisons = 0, 0, 0, 0, 0
    button_boxes, button_comparisons, fade_pixels, pending_pixels = 0, 0, 0, 0
    registration_steps = 0
    for report in reports:
        registration_steps += check_registration(report["registration"], registration_oracle)
        style_mode = report["style"], report["mode"]
        expected = {p["name"]: p for p in browsers[style_mode]["phases"]}
        actual = {p["name"]: p for p in report["phases"]}
        assert 0 < report["interrupted_at"] < 480, "No observed native Motion intermediate frame"
        assert set(actual) >= set(PAIRS) | set(BUTTON_PAIRS) | set(INPUT) | {"pending", "smooth-end"}, (
            "Incomplete native input scenario"
        )
        assert actual["smooth-end"]["snapshot"]["scrollTop"] == 480, "Native Motion completion regressed"
        for phase in actual.values():
            assert sha(ROOT / phase["frame"]) == phase["sha256"], f"Changed native PNG: {phase['frame']}"
        for native_name, browser_name in PAIRS.items():
            native, browser = actual[native_name]["snapshot"], expected[browser_name]["snapshot"]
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
        for phase in horizontal[style_mode]["phases"]:
            name = phase["name"]
            native, browser = actual[name]["snapshot"], phase["snapshot"]
            label = f"{report['style']}/{report['mode']}/{name}"
            assert native["direction"] == browser["direction"], f"{label}: direction mismatch"
            for key in ("scrollTop", "scrollLeft", "scrollWidth", "scrollHeight", "clientLeft", "clientWidth", "clientHeight"):
                assert abs(native[key] - browser[key]) <= .025, f"{label}/{key}: {native[key]} != {browser[key]}"
            assert native["uncontainedWheel"] == 0, f"{label}: viewport leaked wheel input to its ancestor"
            check_box({box["name"]: box for box in native["boxes"]}, "row-m1", browser["row"], label)
            horizontal_comparisons += 1
        for phase in horizontal[style_mode]["visibilityPhases"]:
            name = phase["name"]
            native, browser = actual[name]["snapshot"], phase["snapshot"]
            label = f"{report['style']}/{report['mode']}/{name}"
            for key in ("scrollTop", "scrollLeft", "clientLeft", "clientWidth", "clientHeight", "visibility"):
                assert native[key] == browser[key], f"{label}/{key}: {native[key]} != {browser[key]}"
            check_box({box["name"]: box for box in native["boxes"]}, "row-" + phase["row"], browser["row"], label)
            visibility_comparisons += 1
        pending_pixels += check_pending(actual["pending"], "/".join(style_mode))
        for name, distances in (
            ("default", (40, 25, 15, 5, 1)),
            ("start", (40, 30, 29, 28, 25, 11, 8, 5, 1)),
            ("append", (40, 25, 20, 15, 1)),
        ):
            label = f"{report['style']}/{report['mode']}/{name}"
            fade_pixels += check_fade(actual[name], expected[PAIRS[name]], label, distances)
        for name, position in INPUT.items():
            assert actual[name]["snapshot"]["scrollTop"] == position, f"Native input regression: {name}"
            input_phases += 1
    return {"browser_comparisons": comparisons, "compared_boxes": boxes,
            "button_comparisons": button_comparisons, "button_compared_boxes": button_boxes,
            "horizontal_comparisons": horizontal_comparisons,
            "visibility_comparisons": visibility_comparisons,
            "native_registration_steps": registration_steps,
            "fade_pixels": fade_pixels, "pending_pixels": pending_pixels,
            "native_input_phases": input_phases,
            "native_motion_completions": len(reports)}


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
        files += [ROOT / "src/button.rs", ROOT / "src/button/appearance.rs", ROOT / "src/interaction.rs", ROOT / "src/motion.rs"]
        files += sorted(p for p in (ROOT / "src/message_scroller").rglob("*.rs") if p.name != "tests.rs" and not p.name.endswith("_tests.rs"))
        files += [ROOT / "examples/message_scroller.rs", ROOT / "examples/message_scroller/capture.rs", ROOT / "examples/support/message_scroller_fixture.rs"]
        document = {"full_component_parity": False,
                    "scope": "Native viewport geometry, edge and visibility state, scroll and Motion input, and floating button bounds, keyboard and click behavior. Full, partial and zero bottom fade and pending viewport paint are checked. Horizontal overflow, native input and resize are compared in LTR and RTL. Visibility at contact, a one-pixel gap and after horizontal reveal uses the actual browser hook. Long transcript timing has a separate Release test.",
                    "source_fixture_sha256": sha(SOURCE), "button_fixture_sha256": sha(BUTTON_SOURCE),
                    "horizontal_fixture_sha256": sha(HORIZONTAL_SOURCE),
                    "registration_fixture_sha256": sha(REGISTRATION_SOURCE),
                    "native_sources": {p.relative_to(ROOT).as_posix(): sha(p) for p in files},
                    "comparison": result, "reports": reports}
        DOCUMENT.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(json.dumps(result))


if __name__ == "__main__":
    main()
