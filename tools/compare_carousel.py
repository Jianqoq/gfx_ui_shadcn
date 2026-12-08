"""Check native layout and real input against the pinned shadcn/Embla runtime."""
import argparse
import json
import shutil

from compare_dropdown_menu import ARTIFACTS, BOX_FIELDS, ROOT, load, sha
from png_pixels import read_png

SHOTS = {
    "horizontal": ("initial", "next", "drag"),
    "grouped": ("initial", "next", "resize"),
    "vertical": ("initial", "next"),
    "rtl-loop": ("initial", "wrapped"),
    "one": ("initial",),
}
EXACT = ("selected", "previous", "canPrevious", "canNext", "visible", "loop", "events")
EPSILON = 0.02


def assert_close(left, right, context):
    delta = abs(left - right)
    assert delta < EPSILON, (*context, left, right)
    return delta


def compare_scene(web_scene, native, key):
    compared_boxes = 0
    geometry_delta = 0
    offset_delta = 0
    states = []
    for web, own in zip(web_scene["phases"], native, strict=True):
        assert web["phase"] == own["phase"], (key, web["phase"], own["phase"])
        phase = web["phase"]
        left, right = web["state"], own["state"]
        for field in EXACT:
            assert left[field] == right[field], (key, phase, field, left[field], right[field])
        offset_delta = max(offset_delta, assert_close(left["offset"], right["offset"], (key, phase, "offset")))
        assert_close(left["progress"], right["progress"], (key, phase, "progress"))
        for a, b in zip(left["snaps"], right["snaps"], strict=True):
            assert_close(a, b, (key, phase, "snap"))
        boxes = [(left["viewport"], right["viewport"])]
        boxes += list(zip(left["slideBoxes"], right["slideBoxes"], strict=True))
        for a, b in zip(left["controls"], right["controls"], strict=True):
            for field in ("part", "disabled", "focused"):
                assert a[field] == b[field], (key, phase, a["part"], field, a[field], b[field])
            boxes.append((a["box"], b["box"]))
        for i, (a, b) in enumerate(boxes):
            for field in BOX_FIELDS:
                geometry_delta = max(geometry_delta, assert_close(a[field], b[field], (key, phase, i, field)))
        compared_boxes += len(boxes)
        states.append({"phase": phase, **{field: right[field] for field in EXACT},
                       "offset": right["offset"], "snaps": right["snaps"]})
    return {
        "scene": key, "states": states, "compared_boxes": compared_boxes,
        "maximum_geometry_delta_px": round(geometry_delta, 6),
        "maximum_offset_delta_px": round(offset_delta, 6),
    }


def arrow_direction(pixel, bounds, vertical):
    x = round(bounds["x"] + bounds["width"] / 2)
    y = round(bounds["y"] + bounds["height"] / 2)
    base = pixel(x + 8, y)[0]
    def contrast(points):
        return sum(abs(pixel(x + (cross if vertical else main),
                             y + (main if vertical else cross))[0] - base)
                   for main in points for cross in range(-5, 6))
    # The two ends of the chevron are on the side opposite the tip.
    return contrast(range(1, 6)) > contrast(range(-5, 0))


def screenshot_pair(scene, key, phase, freeze):
    paths = [ARTIFACTS / f"{renderer}-carousel-{key}-{phase}.png" for renderer in ("browser", "native")]
    state = next(p["state"] for p in scene["phases"] if p["phase"] == phase)
    vertical = scene["kind"] == "vertical"
    viewport = state["viewport"]
    points = [(558, 468)]
    for bounds in state["slideBoxes"]:
        x = max(viewport["x"], bounds["x"] + (0 if vertical else 16)) + 14
        y = max(viewport["y"], bounds["y"] + (16 if vertical else 0)) + 9
        if (x < min(viewport["x"] + viewport["width"], bounds["x"] + bounds["width"]) - 14
                and y < min(viewport["y"] + viewport["height"], bounds["y"] + bounds["height"]) - 4):
            points.append((round(x), round(y)))
    assert len(points) > 1, (key, phase, "slide paint sample missing")
    colors = []
    arrows = []
    for path in paths:
        size, pixel = read_png(path)
        assert size == (560, 470), (path, size)
        colors.append([pixel(*point)[:3] for point in points])
        if phase == "initial":
            arrows.append([arrow_direction(pixel, c["box"], vertical) for c in state["controls"]])
        if freeze:
            shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
    if arrows:
        assert arrows[0] == arrows[1], (key, "arrow direction", arrows)
    delta = max(abs(a - b) for left, right in zip(*colors) for a, b in zip(left, right))
    assert delta <= 3, (key, phase, delta, points, colors)
    return {"scene": key, "phase": phase, "sample_points": points,
            "maximum_color_channel_delta": delta, "sha256": {p.name: sha(p) for p in paths}}


def compare(freeze):
    reference = load(ARTIFACTS / "browser-carousel.json")
    expected = {(style, mode, kind) for style in ("nova", "vega")
                for mode in ("light", "dark") for kind in SHOTS}
    reports, shots = [], []
    for scene in reference["scenes"]:
        key = (scene["style"], scene["mode"], scene["kind"])
        expected.remove(key)
        name = "-".join(key)
        native = load(ARTIFACTS / f"native-carousel-{name}.json")
        reports.append(compare_scene(scene, native, name))
        shots.extend(screenshot_pair(scene, name, phase, freeze) for phase in SHOTS[key[-1]])
    assert not expected, expected
    result = {"browser": reference["browser"], "scenes": reports, "screenshots": shots}
    print(f'{len(reports)} scenes, {sum(len(r["states"]) for r in reports)} states, '
          f'{sum(r["compared_boxes"] for r in reports)} bounds, {len(shots)} screenshot pairs; '
          f'maximum geometry delta {max(r["maximum_geometry_delta_px"] for r in reports)} px, '
          f'maximum offset delta {max(r["maximum_offset_delta_px"] for r in reports)} px')
    if freeze:
        sources = [p.relative_to(ROOT).as_posix()
                   for directory in ("src/carousel", "examples/carousel")
                   for p in (ROOT / directory).rglob("*.rs")]
        sources += [
            "Cargo.lock", "src/carousel.rs", "src/button.rs", "src/button/appearance.rs",
            "examples/carousel.rs", "tools/compare_carousel.py", "assets/MIT-Embla-Carousel.txt",
            "reference/carousel.html", "reference/carousel.tsx", "reference/capture-carousel.mjs",
            "reference/carousel-deps/package-lock.json", "reference/package-lock.json",
            "upstream/base/carousel.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
        ]
        result["sources"] = {p: sha(ROOT / p) for p in sorted(sources)}
        (ROOT / "docs/carousel-native.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n")


def compare_touch(freeze):
    browser = load(ARTIFACTS / "browser-carousel-touch.json")
    native = load(ARTIFACTS / "native-carousel-touch.json")
    expected = {(style, mode, kind) for style in ("nova", "vega")
                for mode in ("light", "dark") for kind in ("horizontal", "vertical", "editable")}

    def by_scene(report):
        scenes = {(s["style"], s["mode"], s["kind"]): s["phases"] for s in report["scenes"]}
        assert set(scenes) == expected and len(report["scenes"]) == len(expected)
        return scenes

    web_scenes = by_scene(browser)
    native_scenes = by_scene(native)
    assert web_scenes == native_scenes, (web_scenes, native_scenes)
    for (_, _, kind), phases in native_scenes.items():
        assert [p["phase"] for p in phases] == (["editable"] if kind == "editable"
                                                 else ["main", "cross-first", "overlap"])
        for phase in phases:
            assert phase["state"]["advanced"] == (phase["phase"] == "main")
            assert phase["state"]["roles"] == ["carousel", "slide"]
    count = sum(map(len, native_scenes.values()))
    print(f"{len(native_scenes)} touch scenes, {count} matching gestures and Windows UIA role descriptions")
    if freeze:
        sources = (
            "Cargo.lock", "src/carousel/dynamics.rs", "src/carousel/model/input.rs",
            "examples/carousel/scene.rs", "tools/capture_carousel_touch.ps1",
            "tools/compare_carousel.py", "tools/windows_touch.cs",
            "reference/capture-carousel.mjs", "reference/carousel.tsx",
            "reference/carousel-deps/package-lock.json", "upstream/base/carousel.tsx",
        )
        result = {"browser": browser["browser"], "windows": "Win32 InjectTouchInput and UI Automation",
                  "scenes": native["scenes"], "sources": {p: sha(ROOT / p) for p in sorted(sources)}}
        (ROOT / "docs/carousel-touch.json").write_text(json.dumps(result, indent=2) + "\n",
                                                       encoding="utf-8", newline="\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    parser.add_argument("--touch", action="store_true")
    args = parser.parse_args()
    (compare_touch if args.touch else compare)(args.freeze)
