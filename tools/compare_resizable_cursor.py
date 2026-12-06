"""Bind Chromium and native cursor, layout, and interaction evidence for Resizable."""

import argparse
import json
import re
from pathlib import Path

from compare_resizable import ARTIFACTS, CASES, ROOT, compare_scene, load, screenshot_pair, sha


def key(scene):
    name = "-".join(scene[field] for field in ("style", "mode", "direction", "orientation"))
    return name + ("-edges" if scene.get("edges") else "")


def cursor_check(scene, native):
    error = 0.0
    states = []
    for chrome, own in zip(scene["phases"], native["phases"], strict=True):
        assert chrome["phase"] == own["phase"] and chrome["cursor"] == own["cursor"], (chrome, own)
        assert chrome["layout"].keys() == own["layout"].keys(), (chrome, own)
        largest = max(abs(value - own["layout"][id]) for id, value in chrome["layout"].items())
        assert largest <= 0.05, (chrome, own, largest)
        error = max(error, largest)
        states.append({"phase": own["phase"], "cursor": own["cursor"]})
    return {"scene": key(scene), "maximum_layout_delta_percentage_points": error, "states": states}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", required=True, type=Path)
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()

    browser_path = ARTIFACTS / "browser-resizable-cursor.json"
    browser = load(browser_path)
    for name, expected in browser["sources"].items():
        assert sha(ROOT / name) == expected, name
    assert {(scene["style"], scene["mode"], (scene["direction"], scene["orientation"], scene["edges"]))
            for scene in browser["scenes"]} == {
        (style, mode, case) for style in ("nova", "vega") for mode in ("light", "dark") for case in CASES
    }

    cursor_reports = []
    native_hashes = {}
    for scene in browser["scenes"]:
        native_path = ARTIFACTS / f"native-resizable-cursor-{key(scene)}.json"
        cursor_reports.append(cursor_check(scene, load(native_path)))
        native_hashes[native_path.name] = sha(native_path)

    regression_path = ARTIFACTS / "browser-resizable.json"
    regression = load(regression_path)
    layout_reports = []
    paint = []
    for scene in regression["scenes"]:
        native_path = ARTIFACTS / f"native-resizable-{key(scene)}.json"
        report = compare_scene(scene["phases"], load(native_path), key(scene))
        report["states"] = len(report["states"])
        layout_reports.append(report)
        native_hashes[native_path.name] = sha(native_path)
        if scene["direction"] == "ltr" and not scene.get("edges"):
            paint.extend(screenshot_pair(scene, phase, False) for phase in ("initial", "tab"))

    sources = ["Cargo.lock", "examples/resizable.rs", "examples/resizable/cursor.rs", "examples/resizable/scene.rs",
               "src/resizable/group.rs", "src/resizable/model.rs", "src/resizable/model/resize.rs",
               "tools/compare_resizable_cursor.py"]
    report = {
        "chromium": browser["browser"],
        "renderer_revision": re.search(r'gfx_ui = .+rev = "([a-f0-9]{40})"', (ROOT / "Cargo.toml").read_text())[1],
        "executable_sha256": sha(args.exe),
        "source_sha256": {**browser["sources"], **{name: sha(ROOT / name) for name in sources}},
        "browser_capture_sha256": {path.name: sha(path) for path in (browser_path, regression_path)},
        "native_capture_sha256": native_hashes,
        "cursor_profiles": cursor_reports,
        "existing_layout_profiles": layout_reports,
        "existing_screenshots": {"pairs": len(paint), "maximum_color_channel_delta": max(frame["maximum_color_channel_delta"] for frame in paint)},
    }
    target = ROOT / "docs/screenshots" if args.freeze else ARTIFACTS
    (target / "resizable-cursor-comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8", newline="\n")
    count = sum(len(scene["states"]) for scene in cursor_reports)
    existing = sum(scene["states"] for scene in layout_reports)
    print(f"Matched {count} cursor states and {existing} existing layout states")


if __name__ == "__main__":
    main()
