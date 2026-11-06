"""Compare pinned cmdk interactions, geometry, scoring and stable painted surfaces."""
import argparse
import json
from pathlib import Path
import shutil

from compare_dropdown_menu import BOX_FIELDS, load, sha
from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
SCREENSHOTS = {
    "inline": ("initial", "focus", "filter", "empty"),
    "policy": ("forced-with-empty",),
    "scroll": ("end",),
    "dialog": ("open", "search"),
}
POLICY_SCROLL = {"manual-filter", "pointer-disabled", "vim-disabled", "rejected-query"}


def compare_scene(browser, native, scene, kind):
    states = []
    matched = 0
    maximum = 0.0
    previous_events = 0
    for web, own in zip(browser, native, strict=True):
        phase = web["phase"]
        for field in ("phase", "focus", "visible", "selected", "query",
                      "label", "description", "events"):
            assert web[field] == own[field], (scene, phase, field, web[field], own[field])
        assert {"true": True, "false": False, None: None}[web["expanded"]] == own["expanded"], (scene, phase)
        assert own["active"] == own["selected"], (scene, phase, own["active"], own["selected"])
        assert own["controls"] == ("list" if own["query"] is not None else None), (scene, phase)
        if kind == "dialog" and phase != "closed":
            assert own["modal"], (scene, phase, "missing modal accessibility semantics")
        expected = {n["id"]: n for n in web["nodes"] if n["id"] != "list-sizer"}
        if kind == "dialog" and phase != "closed":
            # Background nodes are omitted from the native modal accessibility domain.
            expected.pop("open")
        actual = {n["id"]: n for n in own["nodes"]}
        assert expected.keys() == actual.keys(), (scene, phase, expected.keys() ^ actual.keys())
        delta = 0
        if kind == "policy" and phase in POLICY_SCROLL:
            # cmdk can scroll the stale active descendant from the previous controlled query.
            # Native reveal follows the newly highlighted Calendar instead.
            assert own["scroll"] == 0 and web["scroll"] == 9, (scene, phase, "policy scroll")
            delta = web["scroll"]
        else:
            assert web["scroll"] == own["scroll"], (scene, phase, web["scroll"], own["scroll"])
        for name, node in expected.items():
            other = actual[name]
            if node["role"] in {"dialog", "combobox", "listbox", "option", "separator"}:
                assert node["role"] == other["role"], (scene, phase, name, "role")
            if node["role"] == "option":
                for field in ("selected", "disabled"):
                    assert (node[field] == "true") == other[field], (scene, phase, name, field)
            for field in BOX_FIELDS:
                browser_value = node["box"][field]
                if field == "y" and name in {"actions", "settings", "shortcut", "separator", "empty", *web["visible"]}:
                    browser_value += delta
                error = abs(browser_value - other["box"][field])
                assert error < 0.04, (scene, phase, name, field, browser_value, other["box"][field])
                maximum = max(maximum, error)
            matched += 1
        states.append({
            "phase": phase, "focus": own["focus"], "visible": own["visible"],
            "selected": own["selected"], "scroll": own["scroll"],
            "events": own["events"][previous_events:],
            **({"browser_scroll": web["scroll"]} if delta else {}),
            **({"browser_active": web["active"]} if web["active"] != own["active"] else {}),
        })
        previous_events = len(own["events"])
    return {"scene": scene, "states": states, "matched_bounds": matched,
            "maximum_geometry_error_px": round(maximum, 6)}


def screenshot_pair(scene, phase, freeze):
    style, mode, kind = (scene[key] for key in ("style", "mode", "kind"))
    stem = f"command-{style}-{mode}-{kind}-{phase}.png"
    paths = [ARTIFACTS / f"{renderer}-{stem}" for renderer in ("browser", "native")]
    state = next(s for s in scene["phases"] if s["phase"] == phase)
    boxes = {node["id"]: node["box"] for node in state["nodes"]}
    root, control, list_box = (boxes[name] for name in ("command", "input-group", "list"))
    points = [(640, 580), (round(root["x"] + root["width"] - 30), round(root["y"] + 3)),
              (round(control["x"] + control["width"] - 35), round(control["y"] + 5)),
              (round(control["x"] + control["width"] - 35), round(control["y"]))]
    if state["selected"]:
        row = boxes[state["selected"]]
        y = round(row["y"] + 5)
        if list_box["y"] <= y < list_box["y"] + list_box["height"]:
            points.append((round(row["x"] + row["width"] - 65), y))
    colors = []
    for path in paths:
        size, pixel = read_png(path)
        assert size == (680, 660), (path, size)
        colors.append([pixel(*point)[:3] for point in points])
        if freeze:
            shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
    delta = max(abs(a - b) for web, own in zip(*colors) for a, b in zip(web, own))
    assert delta <= 3, (stem, points, colors)
    return {"style": style, "mode": mode, "kind": kind, "phase": phase,
            "files": {p.name: sha(p) for p in paths}, "sample_points": points,
            "maximum_color_channel_delta": delta}


def compare(freeze):
    reference = load(ARTIFACTS / "browser-command.json")
    scores = load(ARTIFACTS / "native-command-scores.json")
    assert scores["count"] == len(reference["scores"]) == 375
    assert scores["maximum_absolute_error"] < 1e-12
    assert len(reference["scenes"]) == 16
    assert {
        (s["style"], s["mode"], s["kind"]) for s in reference["scenes"]
    } == {(s, m, k) for s in ("nova", "vega") for m in ("light", "dark") for k in SCREENSHOTS}
    result = {"chromium": reference["browser"], "scores": scores, "scenes": [], "screenshots": []}
    for scene in reference["scenes"]:
        key = "-".join(scene[k] for k in ("style", "mode", "kind"))
        native = load(ARTIFACTS / f"native-command-{key}.json")
        outcome = compare_scene(scene["phases"], native, key, scene["kind"])
        result["scenes"].append(outcome)
        print(f"{key}: {len(outcome['states'])} states, {outcome['matched_bounds']} bounds")
        for phase in SCREENSHOTS[scene["kind"]]:
            result["screenshots"].append(screenshot_pair(scene, phase, freeze))
    if freeze:
        sources = [
            p.relative_to(ROOT).as_posix() for directory in ("src/command", "examples/command")
            for p in (ROOT / directory).rglob("*.rs")
        ]
        sources += [
            "Cargo.lock", "src/command.rs", "src/dialog/content/skin.rs", "src/dialog/presentation.rs",
            "src/input_group/group.rs", "src/scroll_area/area.rs", "src/text_field/view.rs",
            "examples/command.rs", "tools/compare_command.py", "reference/command.html",
            "reference/command.tsx", "reference/capture-command.mjs", "reference/package-lock.json",
            "reference/command-deps/package-lock.json", "assets/MIT-cmdk.txt",
            "upstream/base/command.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
        ]
        result["sources"] = {name: sha(ROOT / name) for name in sorted(sources)}
        (ROOT / "docs/command-native.json").write_text(
            json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    compare(parser.parse_args().freeze)
