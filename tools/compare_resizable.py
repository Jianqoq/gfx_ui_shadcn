"""Compare the pinned browser's pane geometry, splitter semantics, and real drag traces."""
import argparse
import json
from pathlib import Path
import shutil

from compare_dropdown_menu import BOX_FIELDS, load, sha
from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
CASES = {
    ("ltr", "horizontal", False), ("ltr", "vertical", False),
    ("rtl", "horizontal", False), ("ltr", "horizontal", True),
}


def compare_scene(browser, native, scene):
    rows = []
    geometry_error = 0.0
    range_error = 0.0
    matched = 0
    previous_events = 0
    for web, own in zip(browser, native, strict=True):
        phase = web["phase"]
        for field in ("phase", "focus", "layout", "events", "primary", "collapsed", "scrollKeys"):
            assert web[field] == own[field], (scene, phase, field, web[field], own[field])
        expected = {n["id"]: n for n in web["nodes"]}
        grip = expected.get("first", {}).get("grip")
        if grip:
            expected["grip"] = {"id": "grip", "box": grip}
        actual = {n["id"]: n for n in own["nodes"]}
        assert expected.keys() == actual.keys(), (scene, phase, expected.keys() ^ actual.keys())
        for name, node in expected.items():
            other = actual[name]
            for key in ("role", "orientation", "controls", "value"):
                assert node.get(key) == other.get(key), (scene, phase, name, key, node.get(key), other.get(key))
            assert other["focusable"] == (node.get("tab") == 0), (scene, phase, name, "Tab")
            for key in ("min", "max"):
                if node.get(key) is None:
                    assert other[key] is None, (scene, phase, name, key, other[key])
                else:
                    error = abs(node[key] - other[key])
                    # Re-registering panes can alter the browser's integer offsetWidth sum
                    # by one pixel during its provisional flex layout. Stable states are exact.
                    tolerance = 0.031 if phase == "restored" else 0.001
                    assert error <= tolerance, (scene, phase, name, key, node[key], other[key])
                    range_error = max(range_error, error)
            for field in BOX_FIELDS:
                error = abs(node["box"][field] - other["box"][field])
                assert error <= 0.04, (scene, phase, name, field, node["box"][field], other["box"][field])
                geometry_error = max(geometry_error, error)
            matched += 1
        rows.append({
            "phase": phase, "focus": own["focus"], "layout": own["layout"],
            "events": own["events"][previous_events:],
            "scrollKeys": own["scrollKeys"],
        })
        previous_events = len(own["events"])
    return {
        "scene": scene, "states": rows, "matched_bounds": matched,
        "maximum_geometry_error_px": round(geometry_error, 6),
        "maximum_range_error_percentage_points": round(range_error, 6),
    }


def screenshot_pair(scene, phase, freeze):
    style, mode, axis = scene["style"], scene["mode"], scene["orientation"]
    stem = f"resizable-{style}-{mode}-{axis}-{phase}.png"
    paths = [ARTIFACTS / f"{backend}-{stem}" for backend in ("browser", "native")]
    state = next(s for s in scene["phases"] if s["phase"] == phase)
    handle = next(n for n in state["nodes"] if n["id"] == "first")
    box = handle["box"]
    grip = handle["grip"]
    x, y = round(box["x"]), round(box["y"])
    # Read both sides of the 1px line as well as the grip center, canvas and pane.
    axis_samples = [(x + d, 46) for d in range(-3, 4)] if axis == "horizontal" else [
        (72, y + d) for d in range(-3, 4)
    ]
    points = [(80, 40), (310, 325), *axis_samples,
              (round(grip["x"] + grip["width"] / 2), round(grip["y"] + grip["height"] / 2))]
    colors = []
    for path in paths:
        dimensions, pixel = read_png(path)
        assert dimensions == (640, 360), (path, dimensions)
        colors.append([pixel(*point)[:3] for point in points])
        if freeze:
            shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
    delta = max(abs(a - b) for web, own in zip(*colors) for a, b in zip(web, own))
    assert delta <= 2, (stem, colors)
    return {
        "style": style, "mode": mode, "orientation": axis, "phase": phase,
        "files": {p.name: sha(p) for p in paths},
        "sample_points": points, "maximum_color_channel_delta": delta,
    }


def compare(freeze):
    reference = load(ARTIFACTS / "browser-resizable.json")
    result = {"chromium": reference["browser"], "scenes": [], "screenshots": []}
    assert len(reference["scenes"]) == 16
    assert {
        (scene["style"], scene["mode"], (scene["direction"], scene["orientation"], bool(scene.get("edges"))))
        for scene in reference["scenes"]
    } == {(style, mode, case) for style in ("nova", "vega") for mode in ("light", "dark") for case in CASES}
    for scene in reference["scenes"]:
        key = "-".join(scene[k] for k in ("style", "mode", "direction", "orientation"))
        edge = bool(scene.get("edges"))
        if edge:
            key += "-edges"
        outcome = compare_scene(scene["phases"], load(ARTIFACTS / f"native-resizable-{key}.json"), key)
        result["scenes"].append(outcome)
        print(f"{key}: {len(outcome['states'])} states, {outcome['matched_bounds']} bounds")
        if scene["direction"] == "ltr" and not edge:
            for phase in ("initial", "tab"):
                result["screenshots"].append(screenshot_pair(scene, phase, freeze))
    if freeze:
        sources = [
            p.relative_to(ROOT).as_posix()
            for directory in ("src/resizable", "examples/resizable")
            for p in (ROOT / directory).rglob("*.rs")
        ]
        sources += [
            "Cargo.lock", "src/resizable.rs", "examples/resizable.rs", "tools/compare_resizable.py",
            "reference/resizable.html", "reference/resizable.tsx", "reference/capture-resizable.mjs",
            "reference/package-lock.json", "reference/resizable-deps/package-lock.json",
            "assets/MIT-React-Resizable-Panels.txt", "upstream/base/resizable.tsx",
            "upstream/styles/nova.css", "upstream/styles/vega.css",
        ]
        result["sources"] = {name: sha(ROOT / name) for name in sorted(sources)}
        (ROOT / "docs/resizable-native.json").write_text(
            json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    compare(parser.parse_args().freeze)
