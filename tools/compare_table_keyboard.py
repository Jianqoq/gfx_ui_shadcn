"""Compare real native and Chromium focus order, horizontal offsets, and focus outlines."""
import json
from math import floor
from pathlib import Path

from png_pixels import read_png


def pixels_at(path):
    try:
        from PIL import Image
    except ImportError:
        return read_png(path)[1]
    with Image.open(path) as image:
        retained = image.convert("RGB")
    return lambda x, y: retained.getpixel((x, y))


def outline_edges(get_pixel, clip):
    def snap(edge):
        return floor(edge + 0.5)

    x, y, width, height = (clip[key] for key in ("x", "y", "width", "height"))
    x_center, y_center = snap(x + width / 2), snap(y + height / 2)
    for edge in (snap(x), snap(x + width)):
        yield [get_pixel(edge + d, y_center) for d in range(-3, 4)]
    for edge in (snap(y), snap(y + height)):
        yield [get_pixel(x_center, edge + d) for d in range(-3, 4)]


artifacts = Path(__file__).resolve().parent.parent / "artifacts"
browser = json.loads((artifacts / "browser-table-keyboard.json").read_text(encoding="utf-8"))
count = 0
pixels = 0
maximum = 0.0
for style in ("nova", "vega"):
    native = json.loads((artifacts / f"native-table-keyboard-{style}.json").read_text(encoding="utf-8"))
    for mode in ("light", "dark"):
        for expected, actual in zip(browser[style][mode], native[mode], strict=True):
            assert actual["name"] == expected["name"], (style, mode, expected, actual)
            assert actual["focus"] == expected["focus"], (style, mode, expected, actual)
            # Chromium rounds scrollLeft to a CSS pixel. Native rendering keeps fractional geometry.
            delta = abs(actual["offset"] - expected["offset"])
            assert delta <= 0.51, (style, mode, expected, actual)
            maximum = max(maximum, delta)
            count += 1
            if expected["name"] == "passive-right":
                browser_image = pixels_at(artifacts / f"browser-table-keyboard-{style}-{mode}.png")
                native_image = pixels_at(artifacts / f"native-table-keyboard-{style}-{mode}.png")
                expected_edges = outline_edges(browser_image, expected["clip"])
                actual_edges = outline_edges(native_image, actual["clip"])
                for edge, (measured, reference) in enumerate(zip(actual_edges, expected_edges, strict=True)):
                    assert len(set(reference)) > 1, (style, mode, edge, "missing reference outline")
                    for a, b in zip(measured, reference, strict=True):
                        assert max(abs(x - y) for x, y in zip(a, b, strict=True)) <= 2, (
                            style, mode, edge, measured, reference
                        )
                        pixels += 1
print(f"Table keyboard: {count} focus/offset observations, maximum scroll delta {maximum:.6f}px")
print(f"Table keyboard: {pixels} focus outline samples matched (2 levels/channel tolerance)")
