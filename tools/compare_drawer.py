"""Compare measured Windows Drawer states with the pinned Chromium fixture."""
import argparse
import hashlib
import json
import math
import shutil

from compare_dropdown_menu import ARTIFACTS, BOX_FIELDS, ROOT, load, sha
from png_pixels import read_png

CASES = ("down", "up", "left", "right", "trap", "snap", "nested")
EPSILON = 0.04


def point(box, dx, dy):
    return math.floor(box["x"] + dx), math.floor(box["y"] + dy)


def pixels(scene, phase, browser, native, size, boxes):
    nested = phase == "nested"
    prefix = "nested-" if nested else ""
    popup = boxes[prefix + "popup"]
    body = boxes[prefix + "body"]
    points = {"surface": point(body, body["width"] / 2, 12)}
    handle = boxes.get(prefix + "swipe-handle")
    if handle:
        x, y = handle["width"] / 2, handle["height"] / 2
        if scene == "left":
            x = 2
        elif scene == "right":
            x = handle["width"] - 2
        elif scene == "up":
            y = 2
        else:
            y = handle["height"] - 2
        points["handle"] = point(handle, x, y)
    if nested:
        points["rear-layer"] = point(popup, popup["width"] / 2, -8)
    else:
        width, height = size
        for x, y in ((width // 2, height // 2), (width * 3 // 4, 10), (width * 3 // 4, height - 10)):
            if not (popup["x"] <= x < popup["x"] + popup["width"]
                    and popup["y"] <= y < popup["y"] + popup["height"]):
                points["surround"] = (x, y)
                break
    actual = []
    for file in (browser, native):
        extent, pixel = read_png(file)
        assert extent == tuple(size), (file, extent, size)
        actual.append({name: pixel(*coord)[:3] for name, coord in points.items()})
    deltas = {
        name: max(abs(a - b) for a, b in zip(actual[0][name], actual[1][name], strict=True))
        for name in points
    }
    assert max(deltas.values()) <= 4, (scene, phase, points, actual, deltas)
    return deltas


def compare(case):
    key, size = case["key"], case["size"]
    scene = key.split("-")[-1]
    native_states = load(ARTIFACTS / f"native-drawer-{key}.json")
    states, captures = [], []
    for browser, native in zip(case["states"], native_states, strict=True):
        phase = browser["phase"]
        assert phase == native["phase"], (key, phase, native["phase"])
        for field in ("expanded", "focus"):
            assert browser[field] == native[field], (key, phase, field, browser[field], native[field])
        for field in ("open", "actions", "reasons"):
            assert browser["values"][field] == native["values"][field], (key, phase, field)
        b, n = browser["values"]["snap"], native["values"]["snap"]
        same_stop = b == n if b is None or n is None else math.isclose(b, n, abs_tol=1e-6)
        assert same_stop, (key, phase, b, n)
        assert set(browser["boxes"]) == set(native["boxes"]), (key, phase, set(browser["boxes"]) ^ set(native["boxes"]))
        if browser["expanded"] and phase != "nested":
            assert browser["label"] and native["label"] and browser["description"] and native["description"], (key, phase)
        errors = {}
        for name, box in browser["boxes"].items():
            # The active modal isolates the rear Drawer from the native accessibility tree.
            # Compare the front popup and its parts here and sample the rear layer in the image.
            if phase == "nested" and not name.startswith("nested-"):
                continue
            if phase == "nested" and name not in native["painted"]:
                continue
            target = native["painted"].get(name, native["boxes"][name])
            delta = max(abs(box[field] - target[field]) for field in BOX_FIELDS)
            assert delta <= EPSILON, (key, phase, name, delta, box, target)
            errors[name] = delta
        state = {"phase": phase, "boxes": len(errors), "max_layout_delta_px": max(errors.values()),
                 "focus": native["focus"], "values": native["values"]}
        if "frame" in browser:
            original = ROOT / browser["frame"]["file"]
            rendered = ARTIFACTS / f"native-drawer-{key}-{phase}.png"
            assert sha(original) == browser["frame"]["sha256"], original
            state["sampled_color_deltas"] = pixels(scene, phase, original, rendered, size, browser["boxes"])
            state["sha256"] = {p.name: sha(p) for p in (original, rendered)}
            captures.append((original, rendered))
        states.append(state)
    return {"scene": key, "viewport": size, "states": states}, captures


def compare_touch(document):
    browser = load(ARTIFACTS / "browser-drawer-touch.json")
    native = load(ARTIFACTS / "native-drawer-touch.json")
    assert len(native["executable"]) == 64
    expected = {
        f"{style}-{mode}-{case}"
        for style in ("nova", "vega") for mode in ("light", "dark")
        for case in CASES if case != "trap"
    }
    pairs = list(zip(browser, native["profiles"], strict=True))
    assert len(pairs) == len(expected)
    assert {case["profile"] for case in browser} == expected
    for web, desktop in pairs:
        assert web["profile"] == desktop["profile"], (web, desktop)
        assert web["states"] == desktop["states"], (web, desktop)
        assert desktop["interrupted"] == desktop["profile"].endswith("-down"), desktop
    counts = {
        "profiles": len(pairs),
        "matched_states": sum(len(web["states"]) for web, _ in pairs),
        "native_contact_interruptions": sum(desktop["interrupted"] for _, desktop in pairs),
    }
    if document:
        paths = (
            "Cargo.lock", "Cargo.toml", "examples/drawer.rs", "examples/drawer/scene.rs",
            "reference/capture-drawer-touch.mjs", "reference/drawer.tsx",
            "src/drawer.rs", "src/drawer/content.rs", "src/drawer/swipe.rs",
            "tools/capture_drawer_touch.ps1", "tools/compare_drawer.py", "tools/windows_touch.cs",
            "upstream/base/drawer.tsx",
        )
        sources = {
            name: hashlib.sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
            for name in paths
        }
        report = {**counts, "executable": native["executable"], "sources": sources, "cases": native["profiles"]}
        (ROOT / "docs/drawer-touch.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(counts))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--document", action="store_true")
    parser.add_argument("--touch", action="store_true")
    args = parser.parse_args()
    if args.touch:
        compare_touch(args.document)
        return
    browser = load(ARTIFACTS / "browser-drawer.json")
    assert {case["key"] for case in browser} == {
        f"{style}-{mode}-{case}"
        for style in ("nova", "vega") for mode in ("light", "dark") for case in CASES
    }
    reports, captures = [], []
    for case in browser:
        result, frames = compare(case)
        reports.append(result)
        captures.extend(frames)
    states = [state for report in reports for state in report["states"]]
    report = {
        "scenes": len(reports),
        "states": len(states),
        "compared_bounds": sum(state["boxes"] for state in states),
        "maximum_layout_delta_px": max(state["max_layout_delta_px"] for state in states),
        "maximum_sampled_color_channel_delta": max(
            value for state in states for value in state.get("sampled_color_deltas", {}).values()
        ),
        "reports": reports,
    }
    (ARTIFACTS / "drawer-comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    if args.document:
        examples = ("nova-light-down-open", "nova-light-nested-nested", "vega-dark-snap-snap")
        for original, rendered in captures:
            for path in (original, rendered):
                if any(path.name.endswith(key + ".png") for key in examples):
                    shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
    print(json.dumps({key: value for key, value in report.items() if key != "reports"}))


if __name__ == "__main__":
    main()
