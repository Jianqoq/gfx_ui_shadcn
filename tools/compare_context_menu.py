"""Compare the pinned browser with native DX12 Context Menu interaction and placement."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import shutil

from compare_dropdown_menu import BOX_FIELDS, ROLES, aria_bool, ink_extent, load, sha
from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
CAPTURES = ("submenu", "edge-open", "child-shift-f10")


def effective_events(events):
    result, open_menu = [], False
    for event in events:
        # Base's one-shot document mouseup listener can report cancel-open on the next
        # click after Escape. An already-closed menu has no new state transition.
        if event == "root:false:cancel-open" and not open_menu:
            continue
        if event.startswith("root:"):
            open_menu = event.startswith("root:true:")
        result.append(event)
    return result


def compare_scene(web, native, name):
    matches, box_count, geometry_delta = [], 0, 0.0
    previous = 0
    for expected, actual in zip(web, native, strict=True):
        phase = expected["phase"]
        assert actual["phase"] == phase, (name, phase, actual["phase"])
        assert expected["focus"] == actual["focus"], (name, phase, expected["focus"], actual["focus"])
        events = effective_events(expected["events"])
        assert events == actual["events"], (name, phase, events, actual["events"])
        reference = {
            node["id"]: node for node in expected["nodes"] if not node["hidden"] and node["id"] != "shortcut"
        }
        snapshot = {node["id"]: node for node in actual["nodes"] if node["visible"]}
        assert snapshot.keys() == reference.keys(), (name, phase, snapshot.keys() ^ reference.keys())
        for part, node in reference.items():
            native_node = snapshot[part]
            if node["role"] in ROLES:
                assert native_node["role"] == ROLES[node["role"]], (name, phase, part, native_node["role"])
            for field in ("checked", "expanded"):
                value = aria_bool(node[field])
                if value is not None:
                    assert native_node[field] == value, (name, phase, part, field)
            assert native_node["labelledBy"] == node["labelledBy"], (name, phase, part, "labelledBy")
            assert native_node["disabled"] == (node["disabled"] == "true"), (name, phase, part, "disabled")
            if native_node["disabled"]:
                assert native_node["focusable"] and not native_node["invokable"] and not native_node["clickable"], (name, phase, part)
            for field in BOX_FIELDS:
                delta = abs(native_node["box"][field] - node["box"][field])
                assert delta < 0.03, (name, phase, part, field, node["box"][field], native_node["box"][field])
                geometry_delta = max(delta, geometry_delta)
            box_count += 1
        matches.append({"phase": phase, "focus": actual["focus"], "events": events[previous:]})
        previous = len(events)
    return {
        "scene": name, "matched_states": len(matches), "matched_bounds": box_count,
        "maximum_geometry_error_px": round(geometry_delta, 5), "states": matches,
    }


def evidence_images(theme, phases, freeze):
    result = []
    for phase in CAPTURES:
        pair = [
            ARTIFACTS / f"{engine}-context-menu-{theme}-{phase}.png"
            for engine in ("browser", "native")
        ]
        parts = {
            n["id"]: n["box"] for p in phases if p["phase"] == phase for n in p["nodes"]
        }
        browser_ink, native_ink = [ink_extent(path, parts["copy"], parts["shortcut"]) for path in pair]
        assert max(abs(a - b) for a, b in zip(browser_ink, native_ink)) <= 2, (theme, phase, browser_ink, native_ink)
        submenu_trigger_background = None
        if phase == "submenu":
            submenu_trigger_background = []
            for path in pair:
                _, pixel = read_png(path)
                colors = [
                    pixel(round(box["x"] + box["width"] / 2), round(box["y"] + box["height"] / 2))
                    for box in (parts["copy"], parts["more"])
                ]
                # Base emits data-popup-open here, while the Context wrapper only styles focus.
                # Sample the empty middle of each row to detect a wrongly retained accent.
                delta = max(abs(a - b) for a, b in zip(*colors))
                assert delta <= 2, (theme, path.name, colors)
                submenu_trigger_background.append(colors[1])
        if freeze:
            for path in pair:
                shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
        result.append({
            "theme": theme, "phase": phase, "browser_shortcut_ink_x": browser_ink,
            "native_shortcut_ink_x": native_ink, "files": {path.name: sha(path) for path in pair},
            "submenu_trigger_background_rgb": submenu_trigger_background,
        })
    return result


def compare(freeze):
    reference = load(ARTIFACTS / "browser-context-menu.json")
    summary = {"chromium": reference["browser"], "scenes": [], "screenshots": [], "browser_touch": []}
    assert {(r["style"], r["mode"]) for r in reference["reports"]} == {
        (style, mode) for style in ("nova", "vega") for mode in ("light", "dark")
    }
    for report in reference["reports"]:
        theme = f"{report['style']}-{report['mode']}"
        assert {s["direction"] for s in report["scenes"]} == {"ltr", "rtl"}
        for scene in report["scenes"]:
            name = f"{theme}-{scene['direction']}"
            native = load(ARTIFACTS / f"native-context-menu-{name}.json")
            result = compare_scene(scene["phases"], native, name)
            summary["scenes"].append(result)
            print(f"{name}: {result['matched_states']} states, {result['matched_bounds']} bounds")
            if scene["direction"] == "ltr":
                summary["screenshots"].extend(evidence_images(theme, scene["phases"], freeze))
    for state in reference["longPress"]:
        menus = [node["box"] for node in state["nodes"] if node["id"] == "menu"]
        summary["browser_touch"].append({"phase": state["phase"], "focus": state["focus"], "menus": menus})
    touch = {phase["phase"]: phase["menus"] for phase in summary["browser_touch"]}
    assert {name: len(boxes) for name, boxes in touch.items()} == {
        "before-long-press": 0, "long-press": 1, "long-press-released": 1, "after-move": 0,
        "after-short-tap": 0, "diagonal-within-limit": 1, "overlapping-contact": 1,
    }
    assert touch["long-press"] == touch["long-press-released"] == touch["diagonal-within-limit"]
    assert touch["long-press"][0]["x"] == 115 and touch["long-press"][0]["y"] == 68
    if freeze:
        sources = [p.relative_to(ROOT).as_posix() for p in (ROOT / "src/dropdown_menu").rglob("*.rs")]
        sources += [
            "src/context_menu.rs", "src/context_menu/trigger.rs", "src/context_menu/trigger/touch.rs",
            "src/context_menu/trigger/keyboard.rs",
            "src/anchored_view.rs",
            "src/anchored/placement.rs", "src/dialog/dismiss.rs", "src/dialog/lifecycle.rs",
            "src/dialog/model.rs", "src/dialog/root.rs", "examples/context_menu.rs",
            "examples/context_menu/capture.rs", "examples/context_menu/scene.rs",
            "reference/context-menu.tsx", "reference/capture-context-menu.mjs",
            "reference/package-lock.json", "upstream/base/context-menu.tsx",
            "Cargo.toml", "Cargo.lock", "tools/compare_context_menu.py",
        ]
        summary["sources"] = {
            name: sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
            for name in sorted(sources)
        }
        (ROOT / "docs/context-menu-native.json").write_text(
            json.dumps(summary, indent=2) + "\n", encoding="utf-8", newline="\n",
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    compare(parser.parse_args().freeze)
