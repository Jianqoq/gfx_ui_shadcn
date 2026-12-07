"""Compare native Code Block with the pinned shadcn browser fixtures."""
import argparse
import json
import shutil

from compare_dropdown_menu import ARTIFACTS, BOX_FIELDS, ROOT, load, sha
from png_pixels import read_png

KINDS = ("plain", "sectioned", "diff", "vertical", "rtl", "empty")
BOX_EPSILON = 0.06
SCROLL_EPSILON = 0.51


def compare_box(web, native, context, fields=BOX_FIELDS):
    error = max(abs(web[field] - native[field]) for field in fields)
    assert error <= BOX_EPSILON, (*context, web, native, error)
    return error


def compare_scene(scene, native):
    key = "-".join(scene[field] for field in ("style", "mode", "kind"))
    shots = []
    checked = 0
    largest = 0.
    scroll_delta = 0.
    summary = []
    for web, own in zip(scene["phases"], native, strict=True):
        phase = web["phase"]
        assert phase == own["phase"], (key, phase, own["phase"])
        a, b = web["state"], own["state"]
        for field in ("wrap", "numbered", "focus", "copy", "copyAnnouncement", "selected"):
            assert a.get(field) == b[field], (key, phase, field, a.get(field), b[field])
        for field in ("scroll", "maximum"):
            delta = max(abs(x - y) for x, y in zip(a[field], b[field], strict=True))
            assert delta <= SCROLL_EPSILON, (key, phase, field, a[field], b[field])
            scroll_delta = max(scroll_delta, delta)
        for name, box in a["nodes"].items():
            if name == "code":
                # The DOM grid fills the content width even if its only text line is narrow.
                # The native Source Text's measured line positions are independent of that fill.
                box = a["rows"][0]["text"] if a["rows"] else box
                fields = ("x", "y")
                n = b["nodes"]["source"]
                # CSSOM reports rounded scroll positions. Measure text layout in
                # document coordinates and test the independent scroll difference above.
                box = {**box, "x": box["x"] + a["scroll"][0], "y": box["y"] + a["scroll"][1]}
                n = {**n, "x": n["x"] + b["scroll"][0], "y": n["y"] + b["scroll"][1]}
                if not a["rows"]:
                    fields += ("height",)
            else:
                n, fields = b["nodes"][name], BOX_FIELDS
            largest = max(largest, compare_box(box, n, (key, phase, name), fields))
            checked += 1
        view = a["nodes"]["content"]
        client = [view["width"] - a["scrollbar"][0], view["height"] - a["scrollbar"][1]]
        assert max(abs(x-y) for x,y in zip(client, b["viewport"])) <= BOX_EPSILON, (key, phase, client, b["viewport"])
        summary.append({"phase": phase, "focus": b["focus"], "copy": b["copy"], "selection": b["selected"],
                        "scroll": b["scroll"], "maximum": b["maximum"], "viewport": b["viewport"]})
        web_image = ARTIFACTS / f"browser-code-block-{key}-{phase}.png"
        native_image = ARTIFACTS / f"native-code-block-{key}-{phase}.png"
        if web_image.exists():
            shots.append((phase, a, web_image, native_image))
    return ({"scene": key, "states": summary, "compared_bounds": checked,
             "maximum_geometry_delta_px": round(largest, 6), "maximum_scroll_delta_px": round(scroll_delta, 6)}, shots)


def capture(phase, state, paths, freeze):
    root = state["nodes"]["block"]
    view = state["nodes"]["content"]
    points = [(518, 388), (round(root["x"] + 22), round(root["y"] + 4))]
    if state["rows"] and any(r["variant"] != "default" for r in state["rows"]):
        points.extend((round(view["x"] + 2), round(r["box"]["y"] + 4))
                      for r in state["rows"] if r["variant"] != "default")
    colors = []
    for path in paths:
        size, pixel = read_png(path)
        assert size == (520, 390), (path, size)
        colors.append([pixel(*p)[:3] for p in points])
        if freeze:
            shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
    delta = max(abs(a-b) for web, native in zip(*colors) for a,b in zip(web,native))
    assert delta <= 4, (paths[0].name, phase, points, colors, delta)
    return {"phase": phase, "sample_points": points, "maximum_color_channel_delta": delta,
            "sha256": {p.name: sha(p) for p in paths}}


def main(freeze):
    reference = load(ARTIFACTS / "browser-code-block.json")
    expected = {(style, mode, kind) for style in ("nova", "vega")
                for mode in ("light", "dark") for kind in KINDS}
    reports, images = [], []
    for scene in reference["scenes"]:
        key = (scene["style"], scene["mode"], scene["kind"])
        expected.remove(key)
        report, shots = compare_scene(scene, load(ARTIFACTS / ("native-code-block-" + "-".join(key) + ".json")))
        reports.append(report)
        images.extend(capture(phase, state, (web, native), freeze) for phase, state, web, native in shots)
    assert not expected, expected
    max_geometry = max(r["maximum_geometry_delta_px"] for r in reports)
    max_scroll = max(r["maximum_scroll_delta_px"] for r in reports)
    max_color = max(r["maximum_color_channel_delta"] for r in images)
    print(f'{len(reports)} scenes, {sum(len(r["states"]) for r in reports)} states, '
          f'{sum(r["compared_bounds"] for r in reports)} bounds, {len(images)} image pairs; '
          f'geometry {max_geometry} px, scroll {max_scroll} px, sampled RGB {max_color}')
    if freeze:
        paths = [p.relative_to(ROOT).as_posix() for prefix in ("src/code_block", "examples/code_block")
                 for p in (ROOT / prefix).rglob("*.rs")]
        paths += [
            "src/code_block.rs", "src/scroll_area/area.rs", "src/scroll_area/bar.rs", "src/scroll_area/bar/thin.rs",
            "src/scroll_area/bar/thin/hold.rs",
            "src/scroll_area/bar/layout.rs", "src/scroll_area/bar/tests.rs",
            "src/scroll_area/nesting.rs",
            "src/button.rs", "src/button/appearance.rs", "src/theme.rs", "src/theme/typography.rs",
            "Cargo.lock", "examples/code_block.rs",
            "reference/code-block.html", "reference/code-block.tsx", "reference/capture-code-block.mjs",
            "reference/code-block-nested.mjs",
            "reference/package-lock.json", "upstream/base/code-block.tsx", "upstream/styles/nova.css",
            "upstream/styles/vega.css", "upstream/build/shadcn-tailwind-4.23.0.css", "tools/compare_code_block.py",
        ]
        output = {"browser": reference["browser"], "scenes": reports, "screenshots": images,
                  "sources": {p: sha(ROOT / p) for p in sorted(paths)}}
        (ROOT / "docs/code-block-native.json").write_text(
            json.dumps(output, indent=2) + "\n", encoding="utf-8", newline="\n")


def compare_drag():
    reference = load(ARTIFACTS / "browser-code-block-drag.json")
    expected = {(style, mode, kind) for style in ("nova", "vega")
                for mode in ("light", "dark") for kind in ("plain", "vertical")}
    phases = ("center", "near-edge", "reentered", "reentered-held", "edge-held",
              "reverse", "released", "released-held")
    count = 0
    for scene in reference["scenes"]:
        key = (scene["style"], scene["mode"], scene["kind"])
        expected.remove(key)
        native = load(ARTIFACTS / ("native-code-block-drag-" + "-".join(key) + ".json"))
        web = scene["phases"]
        assert tuple(state["phase"] for state in web) == tuple(state["phase"] for state in native) == phases, key
        for states in (web, native):
            d = {entry["phase"]: entry["state"] for entry in states}
            assert d["center"]["offset"] == 0 and d["center"]["selected"], (key, d["center"])
            assert d["near-edge"]["offset"] > 0, (key, d["near-edge"])
            assert d["reentered"] == d["reentered-held"], (key, d["reentered-held"])
            assert d["edge-held"]["offset"] == d["edge-held"]["maximum"], (key, d["edge-held"])
            assert 0 < d["reverse"]["offset"] < d["edge-held"]["offset"], (key, d["reverse"])
            assert d["released"] == d["released-held"], (key, d["released-held"])
        for a, b in zip(web, native, strict=True):
            assert abs(a["state"]["maximum"] - b["state"]["maximum"]) <= SCROLL_EPSILON, (key, a, b)
            if a["phase"] in ("center", "edge-held"):
                # Interior and terminal geometry are fixed. Intermediate offsets depend on the
                # number of presented frames between pointer events and harness observations.
                assert a["state"]["selected"] == b["state"]["selected"], (key, a, b)
        count += len(phases)
    assert not expected, expected
    print(f"{len(reference['scenes'])} selection drag scenes, {count} states, exact interior and terminal ranges")


def compare_nested():
    reference = load(ARTIFACTS / "browser-code-block-nested.json")
    expected = {(style, mode, kind) for style in ("nova", "vega")
                for mode in ("light", "dark") for kind in ("plain", "vertical")}
    for scene in reference["scenes"]:
        key = (scene["style"], scene["mode"], scene["kind"])
        expected.remove(key)
        browser = scene["nested"]
        native = load(ARTIFACTS / ("native-code-block-nested-" + "-".join(key) + ".json"))
        for report in (browser, native):
            center, end, released = (report[phase] for phase in ("center", "end", "released"))
            assert center["inner"] == center["outer"] == 0 and center["selected"], (key, center)
            assert end["inner"] == end["innerMaximum"] > 0, (key, end)
            assert end["outer"] == end["outerMaximum"] == 200, (key, end)
            assert end == released, (key, end, released)
        for phase in ("center", "end", "released"):
            a, b = browser[phase], native[phase]
            assert abs(a["inner"] - b["inner"]) <= SCROLL_EPSILON, (key, phase, a, b)
            # Crossing from the HTML pre to the following block adds a DOM separator
            # after the source selection. The pinned fixture source has no trailing newline.
            assert a["selected"].removesuffix("\n") == b["selected"], (key, phase, a, b)
    assert not expected, expected
    print(f"{len(reference['scenes'])} nested selection scenes, exact source ranges across both scrollports")


def compare_rail():
    reference = load(ARTIFACTS / "browser-code-block-rail.json")
    expected = {(style, mode, kind) for style in ("nova", "vega")
                for mode in ("light", "dark") for kind in ("plain", "vertical")}
    largest_stop_delta = 0.
    largest_jump_delta = 0.
    for scene in reference["scenes"]:
        key = (scene["style"], scene["mode"], scene["kind"])
        expected.remove(key)
        browser = scene["hold"]
        native = load(ARTIFACTS / ("native-code-block-rail-" + "-".join(key) + ".json"))
        for hold, tolerance in ((browser, 1), (native, 0.01)):
            assert 39 <= hold["first"] <= 40, (key, hold)
            assert 100 <= hold["repeated"] <= hold["paused"], (key, hold)
            assert hold["paused"] + 60 <= hold["resumed"] <= hold["released"] == hold["settled"], (key, hold)
            assert 2 <= hold["clickInFlight"] < 39, (key, hold)
            assert 39 <= hold["clickSettled"] <= 40, (key, hold)
            assert 0 < hold["trackPage"] < hold["trackSettled"] < hold["trackMaximum"], (key, hold)
            assert hold["trackMaximum"] / 2 < hold["shiftJump"] < hold["shiftDragged"] < hold["trackMaximum"], (key, hold)
            assert hold["shiftButton"] == 40, (key, hold)
            thumb = hold["thumbSnap"]
            assert thumb["moved"] > thumb["origin"] + 10, (key, hold)
            for phase in ("near", "returned"):
                assert abs(thumb[phase] - thumb["moved"]) <= tolerance, (key, hold)
            for phase in ("snapped", "released"):
                assert abs(thumb[phase] - thumb["origin"]) <= tolerance, (key, hold)
            assert abs(hold["shiftSnapped"] - hold["shiftOrigin"]) <= tolerance, (key, hold)
            assert abs(hold["shiftReturned"] - hold["shiftDragged"]) <= tolerance, (key, hold)
            for direction, endpoint in (("forward", 80), ("reverse", 0)):
                step = hold["rapid"][direction]
                assert 10 <= step["approach"] < 40, (key, hold)
                assert abs(step["settled"] - endpoint) <= tolerance, (key, hold)
                if direction == "forward":
                    assert not step["returned"], (key, hold)
                else:
                    assert step["returned"] and step["peak"] > step["approach"] + 1, (key, hold)
        # Browser and native rails can use different thumb minimums. The native capture
        # independently checks the real thumb edge against the held pointer within one pixel.
        stop_delta = abs(browser["trackSettled"] / browser["trackMaximum"]
                         - native["trackSettled"] / native["trackMaximum"])
        largest_stop_delta = max(largest_stop_delta, stop_delta)
        jump_delta = abs(browser["shiftJump"] / browser["trackMaximum"]
                         - native["shiftJump"] / native["trackMaximum"])
        largest_jump_delta = max(largest_jump_delta, jump_delta)
    assert not expected, expected
    print(f"{len(reference['scenes'])} thin scrollbar scenes with first-step easing, rapid presses, held repeat, drag and snap-back. "
          f"Maximum track stop and Shift jump differences {largest_stop_delta:.2%} and "
          f"{largest_jump_delta:.2%} of scroll extent")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    scenario = parser.add_mutually_exclusive_group()
    scenario.add_argument("--freeze", action="store_true")
    scenario.add_argument("--drag", action="store_true")
    scenario.add_argument("--rail", action="store_true")
    scenario.add_argument("--nested", action="store_true")
    args = parser.parse_args()
    if args.drag:
        compare_drag()
    elif args.rail:
        compare_rail()
    elif args.nested:
        compare_nested()
    else:
        main(args.freeze)
