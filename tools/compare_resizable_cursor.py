"""Bind Chromium and native cursor, layout, and interaction evidence for Resizable."""

import argparse
import json
import re
import shutil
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
    assert regression["browser"] == browser["browser"]
    assert len(regression["scenes"]) == len(browser["scenes"]) == 16
    assert {key(scene) for scene in regression["scenes"]} == {key(scene) for scene in browser["scenes"]}
    layout_reports = []
    keyboard = {}
    paint = []
    for scene in regression["scenes"]:
        native_path = ARTIFACTS / f"native-resizable-{key(scene)}.json"
        report = compare_scene(scene["phases"], load(native_path), key(scene))
        if not scene.get("edges"):
            rows = {row["phase"]: row for row in report["states"]}
            initial = rows["tab"]
            for phase in ("parent-navigation", "veto-end", "veto-enter", "veto-f6"):
                row = rows[phase]
                assert row["focus"] == initial["focus"] == "first"
                assert row["layout"] == initial["layout"] and not row["events"]
            observed = {
                "focus_after_veto": rows["veto-f6"]["focus"],
                "layout_after_veto": rows["veto-f6"]["layout"],
                "parent_navigation": rows["parent-navigation"]["scrollKeys"],
                "disabled_navigation": rows["disabled"]["scrollKeys"],
            }
            profile = f'{scene["direction"]}-{scene["orientation"]}'
            previous = keyboard.setdefault(profile, observed)
            assert previous == observed, (profile, previous, observed)
        report["states"] = len(report["states"])
        layout_reports.append(report)
        native_hashes[native_path.name] = sha(native_path)
        if scene["direction"] == "ltr" and not scene.get("edges"):
            paint.extend(screenshot_pair(scene, phase, False) for phase in ("initial", "tab"))

    sources = ["Cargo.lock", "examples/resizable.rs", "src/resizable.rs", "reference/capture-resizable.mjs",
               "tools/compare_resizable.py", "tools/compare_resizable_cursor.py"]
    for folder in ("examples/resizable", "src/resizable"):
        sources.extend(p.relative_to(ROOT).as_posix() for p in sorted((ROOT / folder).rglob("*.rs")))
    report = {
        "chromium": browser["browser"],
        "renderer_revision": re.search(r'gfx_ui = .+rev = "([a-f0-9]{40})"', (ROOT / "Cargo.toml").read_text())[1],
        "executable_sha256": sha(args.exe),
        "native_windows": len(native_hashes),
        "source_sha256": {**browser["sources"], **{name: sha(ROOT / name) for name in sources}},
        "browser_capture_sha256": {path.name: sha(path) for path in (browser_path, regression_path)},
        "native_capture_sha256": native_hashes,
        "cursor_profiles": cursor_reports,
        "keyboard_by_direction_and_axis": keyboard,
        "existing_layout_profiles": layout_reports,
        "existing_screenshots": {"pairs": len(paint), "maximum_color_channel_delta": max(frame["maximum_color_channel_delta"] for frame in paint)},
    }
    sample = next(frame for frame in paint if frame["style"] == "nova" and frame["mode"] == "light"
                  and frame["orientation"] == "horizontal" and frame["phase"] == "tab")
    report["samples"] = sample["files"]
    path = ARTIFACTS / "resizable-cursor-comparison.json"
    if args.freeze:
        path = ROOT / "docs/screenshots/resizable-windows/evidence.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        for name in report["samples"]:
            shutil.copyfile(ARTIFACTS / name, path.parent / name)
    path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8", newline="\n")
    count = sum(len(scene["states"]) for scene in cursor_reports)
    existing = sum(scene["states"] for scene in layout_reports)
    print(f"Matched {count} cursor states and {existing} existing layout states")


if __name__ == "__main__":
    main()
