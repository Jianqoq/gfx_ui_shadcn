"""Compare settled native Navigation Menu geometry and the pinned browser behavior."""
import argparse
import json
from pathlib import Path
import shutil

from compare_dropdown_menu import BOX_FIELDS, aria_bool, load, sha
from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
TOP_LEVEL = {"before", "nav", "list", "explore-item", "explore", "guides-item", "guides",
             "disabled-item", "disabled", "docs-item", "docs", "after", "positioner"}
ROLES = {"nav": "Navigation", "ul": "List", "li": "ListItem", "button": "Button", "a": "Link"}
CASES = {
    ("ltr", "horizontal", False), ("rtl", "horizontal", False),
    ("ltr", "vertical", False), ("ltr", "horizontal", True),
}


def compare_scene(browser, native, name):
    rows, bounds, largest = [], 0, 0.0
    previous_events = 0
    for web, own in zip(browser, native, strict=True):
        phase = web["phase"]
        assert own["phase"] == phase, (name, phase, own["phase"])
        assert own["focus"] == web["focus"], (name, phase, web["focus"], own["focus"])
        assert own["events"] == web["events"], (name, phase, web["events"], own["events"])
        # The triangle is aria-hidden in Base and deliberately absent in native semantics.
        expected = {node["id"]: node for node in web["nodes"] if node["visible"] and node["id"] != "indicator"}
        actual = {node["id"]: node for node in own["nodes"] if node["visible"]}
        assert expected.keys() == actual.keys(), (name, phase, expected.keys() ^ actual.keys())
        for part, node in expected.items():
            got = actual[part]
            if node["tag"] in ROLES:
                assert got["role"] == ROLES[node["tag"]], (name, phase, part, got["role"])
            assert got["expanded"] == aria_bool(node["expanded"]), (name, phase, part, got["expanded"])
            assert got["disabled"] == node["disabled"], (name, phase, part, got["disabled"])
            assert (got["controls"] == "popup") == node["controls"], (name, phase, part, got["controls"])
            assert (got["current"] is True) == (node["current"] == "page"), (name, phase, part, got["current"])
            if node["disabled"] and node["tag"] == "button":
                assert got["focusable"] and not got["invokable"], (name, phase, part)
            # Hover-open deliberately samples the initial rest interval before patient-click.
            # Browser scale is in flight there. The remaining popup measurements are settled.
            if phase == "hover-open" and part not in TOP_LEVEL:
                continue
            for field in BOX_FIELDS:
                delta = abs(got["box"][field] - node["box"][field])
                assert delta < 0.07, (name, phase, part, field, node["box"][field], got["box"][field])
                largest = max(largest, delta)
            bounds += 1
        rows.append({"phase": phase, "focus": own["focus"], "events": own["events"][previous_events:]})
        previous_events = len(own["events"])
    return {"scene": name, "states": rows, "matched_bounds": bounds, "maximum_geometry_error_px": round(largest, 5)}


def screenshot_pair(theme, phase, web, freeze):
    paths = [ARTIFACTS / f"{backend}-navigation-menu-{theme}-{phase}.png" for backend in ("browser", "native")]
    state = next(s for s in web if s["phase"] == phase)
    node = next(n for n in state["nodes"] if n["id"] == ("overview" if phase == "keyboard-open" else "start"))
    box = node["box"]
    # Check the trailing end of the highlighted row. Intrinsic-width hover fills missed it.
    point = (round(box["x"] + box["width"] - 12), round(box["y"] + box["height"] / 2))
    colors, disabled_contrast = [], []
    disabled = next(n["box"] for n in state["nodes"] if n["id"] == "disabled")
    x, y = round(disabled["x"]), round(disabled["y"])
    for path in paths:
        dimensions, pixel = read_png(path)
        assert dimensions == (640, 420), (path, dimensions)
        colors.append(pixel(*point))
        background = pixel(x + 2, y + 3)
        disabled_contrast.append(max(
            abs(channel - base)
            for px in range(x + 8, round(disabled["x"] + disabled["width"]) - 17)
            for py in range(y + 7, y + 29)
            for channel, base in zip(pixel(px, py), background)
        ))
        if freeze:
            shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
    delta = max(abs(a - b) for a, b in zip(*colors))
    assert delta <= 6, (theme, phase, point, colors)
    assert abs(disabled_contrast[0] - disabled_contrast[1]) <= 4, (theme, phase, disabled_contrast)
    return {"theme": theme, "phase": phase, "files": {p.name: sha(p) for p in paths},
            "highlight_sample": {"point": point, "browser": colors[0], "native": colors[1]},
            "disabled_ink_contrast": disabled_contrast}


def compare(freeze):
    reference = load(ARTIFACTS / "browser-navigation-menu.json")
    result = {"chromium": reference["browser"], "scenes": [], "screenshots": []}
    assert {(report["variant"], report["mode"]) for report in reference["reports"]} == {
        (style, mode) for style in ("nova", "vega") for mode in ("light", "dark")
    }
    for report in reference["reports"]:
        theme = f"{report['variant']}-{report['mode']}"
        assert {(s["direction"], s["orientation"], bool(s.get("edge"))) for s in report["scenes"]} == CASES
        for scene in report["scenes"]:
            direction, axis, edge = scene["direction"], scene["orientation"], bool(scene.get("edge"))
            key = f"{theme}-{direction}-{axis}" + ("-edge" if edge else "")
            native = load(ARTIFACTS / f"native-navigation-menu-{key}.json")
            outcome = compare_scene(scene["phases"], native, key)
            result["scenes"].append(outcome)
            print(f"{key}: {len(outcome['states'])} states, {outcome['matched_bounds']} bounds")
            if (direction, axis, edge) == ("ltr", "horizontal", False):
                for phase in ("keyboard-open", "hover-switch"):
                    result["screenshots"].append(screenshot_pair(theme, phase, scene["phases"], freeze))
    if freeze:
        sources = [
            p.relative_to(ROOT).as_posix()
            for directory in ("src/navigation_menu", "examples/navigation_menu")
            for p in (ROOT / directory).rglob("*.rs")
        ]
        sources += [
            "Cargo.lock", "src/navigation_menu.rs", "src/hover_corridor.rs",
            "examples/navigation_menu.rs", "tests/navigation_menu.rs", "tools/compare_navigation_menu.py",
            "reference/navigation-menu.html", "reference/navigation-menu.tsx",
            "reference/capture-navigation-menu.mjs", "reference/package-lock.json",
            "upstream/base/navigation-menu.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
        ]
        result["sources"] = {name: sha(ROOT / name) for name in sorted(sources)}
        (ROOT / "docs/navigation-menu-native.json").write_text(
            json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    compare(parser.parse_args().freeze)
