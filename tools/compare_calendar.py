"""Compare the pinned Calendar's date projection, actions, geometry and painted surfaces."""
import argparse
import json
import re
import shutil

from compare_dropdown_menu import ARTIFACTS, BOX_FIELDS, ROOT, load, sha
from png_pixels import read_png

SCREENSHOTS = {
    "single": ("initial", "select", "next-month-key"),
    "range": ("initial", "complete"),
    "rtl": ("initial", "max-resets"),
    "dropdown": ("initial", "year", "limit"),
    "static": ("initial", "next"),
}
DATE_ID = re.compile(r"(month-\d+)\.(\d{4}-\d\d-\d\d)(\.button)?")


def native_id(id):
    if id is None:
        return None
    if match := DATE_ID.fullmatch(id):
        return f"{match[1]}.{'day' if match[3] else 'cell'}-{match[2]}"
    if match := re.fullmatch(r"(month-\d+)\.week-number-(\d+)", id):
        return f"{match[1]}.week-{match[2]}.number"
    return "calendar-footer" if id == "footer" else id


def compare_scene(scene, native, key):
    bounds = 0
    maximum = 0.0
    static_cell_geometry = 0.0
    states = []
    before = None
    last_events = 0
    kind = scene["kind"]
    for web, own in zip(scene["phases"], native, strict=True):
        phase = web["phase"]
        assert phase == own["phase"], (key, phase, own["phase"])
        assert web["events"] == own["state"]["events"], (key, phase, "events", web["events"], own["state"]["events"])
        expected = {native_id(n["id"]): n for n in web["nodes"] if not n["hidden"]}
        actual = {n["id"]: n for n in own["nodes"]}
        assert expected.keys() == actual.keys(), (key, phase, expected.keys() ^ actual.keys())
        for id, node in expected.items():
            other = actual[id]
            if node.get("name"):
                assert node["name"] == other["name"], (key, phase, id, "name", node["name"], other["name"])
            if ".cell-" in id:
                assert node["selected"] == other["selected"], (key, phase, id, "selected")
            if ".day-" in id or id in {"previous", "next"} or id.endswith("-dropdown"):
                assert node["disabled"] == other["disabled"], (key, phase, id, "disabled")
            if id.endswith("-dropdown"):
                label = next(label for value, label, _ in node["options"] if value == node["value"])
                assert other["value"] == label, (key, phase, id, "value", other["value"], label)
            for field in BOX_FIELDS:
                delta = abs(node["box"][field] - other["box"][field])
                if kind == "static" and ".cell-" in id:
                    # Allow intrinsic width and rounding differences in the passive cells.
                    assert delta < 0.30, (key, phase, id, "static cell", field, delta)
                    static_cell_geometry = max(static_cell_geometry, delta)
                else:
                    assert delta < 0.04, (key, phase, id, field, node["box"][field], other["box"][field])
                    maximum = max(maximum, delta)
            bounds += 1
        if kind == "dropdown" and phase in {"year", "month"}:
            dropdown = "year" if phase == "year" else "month"
            options = before[f"month-0.{dropdown}-dropdown"]["options"]
            assert own["optionsBefore"] == [[label, disabled] for _, label, disabled in options], (key, phase, "options", own["optionsBefore"], options)
        browser_dom = native_id(web["focus"])
        logical = [native_id(n["id"] + ".button") for n in web["nodes"] if n.get("logicalFocus")]
        assert len(logical) <= 1, (key, phase, logical)
        if browser_dom in {"previous", "next"}:
            native_focus = None if expected[browser_dom]["disabled"] else browser_dom
        elif kind == "dropdown" and phase in {"year", "month"}:
            native_focus = f"month-0.{phase}-dropdown"
        else:
            native_focus = logical[0] if logical else browser_dom
        assert own["focus"] == native_focus, (key, phase, "focus", own["focus"], native_focus)
        state = own["state"]
        expected_day_focus = native_focus if native_focus and ".day-" in native_focus else None
        assert state["logicalFocus"] == expected_day_focus, (key, phase, state["logicalFocus"], expected_day_focus)
        tab = state["tab"]
        if tab:
            assert tab in actual and not actual[tab]["disabled"], (key, phase, "tab target", tab)
        if expected_day_focus:
            assert tab == expected_day_focus, (key, phase, "roving focus", tab)
        states.append({
            "phase": phase, "month": state["month"], "selection": state["selected"],
            "focus": own["focus"], "tab": tab,
            "browser_dom_focus": browser_dom, "browser_day_focus": next(iter(logical), None),
            "events": state["events"][last_events:],
        })
        before = expected
        last_events = len(state["events"])
    return {
        "scene": key, "states": states, "compared_bounds": bounds,
        "maximum_geometry_error_px": round(maximum, 6),
        "maximum_static_cell_geometry_delta_px": round(static_cell_geometry, 6),
    }


def chevron_points(pixel, bounds):
    # Compare the dark/light contrast around the middle of the stroke.
    # The arrow tip supplies more contrast on the side it points toward.
    x = round(bounds["x"] + bounds["width"] / 2)
    y = round(bounds["y"] + bounds["height"] / 2)
    background = pixel(x - 7, y)[0]
    def weight(columns):
        return sum(abs(pixel(i, j)[0] - background)
                   for i in columns for j in range(y - 1, y + 2))
    return weight(range(x, x + 4)) > weight(range(x - 4, x))


def screenshot_pair(scene, key, phase, freeze):
    paths = [ARTIFACTS / f"{renderer}-calendar-{key}-{phase}.png"
             for renderer in ("browser", "native")]
    state = next(s for s in scene["phases"] if s["phase"] == phase)
    points = [(scene["width"] - 3, 637)]
    for node in state["nodes"]:
        id = native_id(node["id"])
        if scene["kind"] != "static" and ".cell-" in id and (node.get("selected") or node.get("today")) and not node["hidden"]:
            box = node["box"]
            points.append((round(box["x"] + box["width"] / 2), round(box["y"] + 4)))
    samples = []
    chevrons = []
    for path in paths:
        size, pixel = read_png(path)
        assert size == (scene["width"], 640), (path, size)
        samples.append([pixel(*point)[:3] for point in points])
        if phase == "initial":
            chevrons.append([chevron_points(pixel, n["box"]) for n in state["nodes"]
                             if n["id"] in {"previous", "next"} and not n["disabled"]])
        if freeze:
            shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
    if chevrons:
        assert chevrons[0] == chevrons[1], (key, "chevron direction", chevrons)
    delta = max(abs(a - b) for web, own in zip(*samples) for a, b in zip(web, own))
    assert delta <= 3, (key, phase, delta, points, samples)
    return {"scene": key, "phase": phase, "sha256": {p.name: sha(p) for p in paths},
            "sample_points": points, "maximum_color_channel_delta": delta}


def compare(freeze):
    reference = load(ARTIFACTS / "browser-calendar.json")
    keys = {(s, m, k) for s in ("nova", "vega") for m in ("light", "dark") for k in SCREENSHOTS}
    assert len(reference["scenes"]) == len(keys)
    assert {(s["style"], s["mode"], s["kind"]) for s in reference["scenes"]} == keys
    result = {"chromium": reference["browser"], "scenes": [], "screenshots": []}
    for scene in reference["scenes"]:
        key = "-".join(scene[f] for f in ("style", "mode", "kind"))
        native = load(ARTIFACTS / f"native-calendar-{key}.json")
        outcome = compare_scene(scene, native, key)
        result["scenes"].append(outcome)
        for phase in SCREENSHOTS[scene["kind"]]:
            result["screenshots"].append(screenshot_pair(scene, key, phase, freeze))
        print(f"{key}: {len(outcome['states'])} states, {outcome['compared_bounds']} bounds")
    if freeze:
        sources = [
            p.relative_to(ROOT).as_posix() for directory in ("src/calendar", "examples/calendar")
            for p in (ROOT / directory).rglob("*.rs")
        ]
        sources += [
            "Cargo.lock", "src/calendar.rs", "src/button.rs", "src/button/appearance.rs",
            "src/native_select/root.rs", "examples/calendar.rs", "tools/compare_calendar.py",
            "reference/calendar.html", "reference/calendar.tsx", "reference/capture-calendar.mjs",
            "reference/calendar-deps/package-lock.json", "assets/MIT-React-Day-Picker.txt",
            "reference/package-lock.json", "upstream/base/calendar.tsx", "upstream/styles/nova.css",
            "upstream/styles/vega.css",
        ]
        result["sources"] = {p: sha(ROOT / p) for p in sorted(sources)}
        (ROOT / "docs/calendar-native.json").write_text(
            json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    compare(parser.parse_args().freeze)
