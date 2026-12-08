"""Compare the pinned browser and native Dropdown Menu scenes after their transitions settle."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
BOX_FIELDS = ("x", "y", "width", "height")
ROLES = {
    "menu": "Menu",
    "menuitem": "MenuItem",
    "menuitemcheckbox": "MenuItemCheckbox",
    "menuitemradio": "MenuItemRadio",
    "separator": "Separator",
}
CASES = {("ltr", True), ("ltr", False), ("rtl", True)}


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def source_hashes(paths):
    return {
        path.relative_to(ROOT).as_posix():
        hashlib.sha256(path.read_bytes().replace(b"\r\n", b"\n")).hexdigest()
        for path in paths
    }


def aria_bool(value):
    return None if value is None else value == "true"


def committed_events(phase, events):
    # Base broadcasts to a submenu before and after its ancestor's state update. The
    # native submenu reports the one committed item close and retires its hover timer.
    if phase == "submenu-activate" and "sub:false:item-press" in events:
        first = events.index("sub:false:item-press") + 1
        return events[:first] + [
            event for event in events[first:]
            if event not in {"sub:false:item-press", "sub:false:trigger-hover"}
        ]
    return events


def compare_scene(web, native, name):
    previous_web, previous_native = 0, 0
    delta, geometry, states = 0.0, 0, []
    for expected, actual in zip(web, native, strict=True):
        phase = expected["phase"]
        assert actual["phase"] == phase, (name, phase, actual["phase"])
        assert expected["focus"] == actual["focus"], (name, phase, expected["focus"], actual["focus"])
        events = expected["events"][previous_web:]
        native_events = actual["events"][previous_native:]
        previous_web, previous_native = len(expected["events"]), len(actual["events"])
        assert committed_events(phase, events) == native_events, (name, phase, events, native_events)

        web_nodes = {node["id"]: node for node in expected["nodes"] if node["id"] != "shortcut"}
        native_nodes = {node["id"]: node for node in actual["nodes"] if node["visible"]}
        assert web_nodes.keys() == native_nodes.keys(), (name, phase, web_nodes.keys() ^ native_nodes.keys())
        for part, node in web_nodes.items():
            got = native_nodes[part]
            if node["role"] in ROLES:
                assert got["role"] == ROLES[node["role"]], (name, phase, part, got["role"])
            for key in ("checked", "expanded"):
                value = aria_bool(node[key])
                if value is not None:
                    assert got[key] == value, (name, phase, part, key, value, got[key])
            assert got["disabled"] == (node["disabled"] == "true"), (name, phase, part, "disabled")
            assert got["labelledBy"] == node["labelledBy"], (name, phase, part, "labelledBy")
            if got["disabled"]:
                assert got["focusable"] and not got["clickable"] and not got["invokable"], (name, phase, part)
            for key in BOX_FIELDS:
                error = abs(got["box"][key] - node["box"][key])
                assert error < 0.02, (name, phase, part, key, error)
                delta = max(delta, error)
            geometry += 1
        states.append({"phase": phase, "focus": actual["focus"], "events": native_events})
    return {
        "name": name, "matched_states": len(states), "matched_bounds": geometry,
        "maximum_geometry_error_px": round(delta, 5), "states": states,
    }


def ink_extent(image, copy_box, shortcut_box):
    dimensions, pixel = read_png(image)
    assert dimensions == (640, 420), (image, dimensions)
    left = round(copy_box["x"] + 44)
    right = round(copy_box["x"] + copy_box["width"] - 4)
    top = round(shortcut_box["y"])
    bottom = round(shortcut_box["y"] + shortcut_box["height"])
    ink = []
    # The local color behind each column can differ across a translucent popup.
    for x in range(left, right):
        background = pixel(x, top)
        if any(max(abs(a - b) for a, b in zip(pixel(x, y), background)) > 45 for y in range(top, bottom)):
            ink.append(x)
    assert ink, image
    return min(ink), max(ink)


def compare_capture(theme, phases, freeze):
    web = next(state for state in phases if state["phase"] == "submenu-key")
    parts = {node["id"]: node["box"] for node in web["nodes"]}
    browser, native = [
        ARTIFACTS / f"{backend}-dropdown-menu-{theme}-submenu-key.png"
        for backend in ("browser", "native")
    ]
    web_ink, native_ink = [
        ink_extent(path, parts["copy"], parts["shortcut"]) for path in (browser, native)
    ]
    # Capture the tracking unit regression independently of semantic layout boxes.
    assert max(abs(a - b) for a, b in zip(web_ink, native_ink)) <= 2, (theme, web_ink, native_ink)
    if freeze:
        for path in (browser, native):
            shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
    return {
        "theme": theme, "browser_shortcut_ink_x": web_ink, "native_shortcut_ink_x": native_ink,
        "files": {path.name: sha(path) for path in (browser, native)},
    }


def compare(freeze):
    web = load(ARTIFACTS / "browser-dropdown-menu.json")
    summary = {"chromium": web["browser"], "scenes": [], "screenshots": []}
    themes = {(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")}
    assert {(report["style"], report["mode"]) for report in web["reports"]} == themes
    for report in web["reports"]:
        theme = f"{report['style']}-{report['mode']}"
        assert {(scene["direction"], scene["modal"]) for scene in report["scenes"]} == CASES
        for scene in report["scenes"]:
            modal, direction = scene["modal"], scene["direction"]
            name = f"{theme}-{direction}-{'modal' if modal else 'nonmodal'}"
            native = load(ARTIFACTS / f"native-dropdown-menu-{name}.json")
            evidence = compare_scene(scene["phases"], native, name)
            summary["scenes"].append(evidence)
            print(f"{name}: {evidence['matched_states']} states, {evidence['matched_bounds']} bounds")
            if modal and direction == "ltr":
                summary["screenshots"].append(compare_capture(theme, scene["phases"], freeze))
    if freeze:
        paths = sorted((ROOT / "src/dropdown_menu").rglob("*.rs"))
        paths += sorted((ROOT / "examples/dropdown_menu").glob("*.rs"))
        paths += [ROOT / path for path in (
            "src/dropdown_menu.rs", "src/anchored_view.rs", "src/dialog/dismiss.rs",
            "src/dialog/lifecycle.rs", "src/dialog/model.rs", "examples/dropdown_menu.rs",
            "reference/capture-dropdown-menu.mjs", "reference/dropdown-menu.tsx",
            "reference/package-lock.json", "upstream/base/dropdown-menu.tsx",
        )]
        summary["sources"] = source_hashes(paths)
        (ROOT / "docs/dropdown-menu-native.json").write_text(
            json.dumps(summary, indent=2) + "\n", encoding="utf-8", newline="\n",
        )


def compare_touch(freeze):
    native = load(ARTIFACTS / "native-dropdown-menu-touch.json")
    browser = load(ARTIFACTS / "browser-dropdown-menu-touch.json")
    assert native["group_checked"], "The capture must check the Windows group name"
    assert len(native["executable"]) == 64
    expected = {
        (style, mode, direction, modal)
        for style in ("nova", "vega") for mode in ("light", "dark")
        for direction, modal in CASES
    }
    keys = ("style", "mode", "direction", "modal")
    assert {tuple(case[key] for key in keys) for case in browser["profiles"]} == expected
    pairs = list(zip(browser["profiles"], native["profiles"], strict=True))
    assert len(pairs) == len(expected)
    for web, desktop in pairs:
        assert all(web[key] == desktop[key] for key in keys), (web, desktop)
        states = [{key: value for key, value in state.items() if key != "events"} for state in web["states"]]
        assert states == desktop["states"], (web, desktop)
    report = {
        "chromium": browser["chromium"],
        "executable": native["executable"],
        "profiles": len(pairs),
        "matched_states": sum(len(case["states"]) for case in native["profiles"]),
        "named_windows_groups": len(native["profiles"]),
    }
    print(json.dumps(report))
    if freeze:
        paths = [
            ROOT / path for path in (
                "Cargo.toml", "Cargo.lock", "src/dropdown_menu.rs", "src/dropdown_menu/group_name.rs",
                "src/dropdown_menu/parts.rs", "tests/dropdown_menu.rs", "examples/dropdown_menu.rs",
                "examples/dropdown_menu/scene.rs", "examples/dropdown_menu/capture.rs",
                "reference/capture-dropdown-menu-touch.mjs",
                "reference/dropdown-menu.tsx", "tools/capture_dropdown_menu_touch.ps1",
                "tools/compare_dropdown_menu.py", "tools/windows_touch.cs", "upstream/base/dropdown-menu.tsx",
            )
        ]
        report["sources"] = source_hashes(paths)
        report["cases"] = native["profiles"]
        (ROOT / "docs/dropdown-menu-touch.json").write_text(
            json.dumps(report, indent=2) + "\n", encoding="utf-8", newline="\n",
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    parser.add_argument("--touch", action="store_true")
    args = parser.parse_args()
    if args.touch:
        compare_touch(args.freeze)
    else:
        compare(args.freeze)
