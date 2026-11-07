"""Compare live Alert direction and source-slot changes in Chromium and native DX12."""
import json
import math
from pathlib import Path

from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1] / "artifacts"
PARTS = ("root", "icon", "title", "description", "action")
PHASES = ("ltr", "rtl", "hidden", "unmarked", "custom", "removed")


def load_report(origin, scene):
    return json.loads((ROOT / f"{origin}-{scene}.json").read_text(encoding="utf-8"))


def text_left(image, frame, part):
    _, pixel = read_png(image)
    origin_x, origin_y = frame["origin"]
    x, y, width, height = frame[part]
    left, top = math.ceil(origin_x + x), math.ceil(origin_y + y)
    right, bottom = math.floor(origin_x + x + width), math.floor(origin_y + y + height)
    background = pixel(right - 2, top + 1)[:3]
    for column in range(left, right):
        for row in range(top + 1, bottom - 1):
            color = pixel(column, row)[:3]
            if max(abs(a - b) for a, b in zip(color, background)) >= 72:
                return column
    raise AssertionError(("missing text", image, part))


boxes = 0
maximum = 0.0
for style in ("nova", "vega"):
    for mode in ("light", "dark"):
        scene = f"alert-layout-{style}-{mode}"
        browser, native = (load_report(origin, scene) for origin in ("browser", "native"))
        assert set(browser) == set(native) == set(PHASES), scene
        for phase in PHASES:
            expected, actual = browser[phase], native[phase]
            assert expected["origin"] == actual["origin"], (scene, phase, "origin")
            for part in PARTS:
                source, measured = expected[part], actual[part]
                if source is None:
                    assert measured is None, (scene, phase, part, measured)
                    continue
                assert measured is not None, (scene, phase, part)
                delta = max(abs(a - b) for a, b in zip(source, measured))
                assert delta <= 0.03, (scene, phase, part, source, measured)
                maximum = max(maximum, delta)
                boxes += 1
        # Geometry alone cannot distinguish left-aligned glyphs in a wide RTL text box.
        for part in ("title", "description"):
            expected = text_left(ROOT / f"browser-{scene}-rtl.png", browser["rtl"], part)
            actual = text_left(ROOT / f"native-{scene}-rtl.png", native["rtl"], part)
            assert abs(expected - actual) <= 1, (scene, part, expected, actual)

print(f"{boxes} native/browser boxes (max {maximum:.6f}px) and RTL text alignment match")
