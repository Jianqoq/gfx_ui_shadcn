"""Compare painted borders, fill, radius, and authored SVGs in the installed Alert scene."""
import json
from pathlib import Path

from png_pixels import read_png

ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts"
CORNER = 10
ICON_OFFSET = 2
ICON_CONTRAST = 35


def color_distance(a, b):
    return max(abs(left - right) for left, right in zip(a[:3], b[:3], strict=True))


def box(record):
    return tuple(round(record[key]) for key in ("x", "y", "width", "height"))


def compare_surface(source, target, bounds, label):
    x, y, width, height = bounds
    mid_x, mid_y = x + width // 2, y + height // 2
    edges_and_fill = [
        (mid_x, y), (mid_x, y + 1),
        (mid_x, y + height - 1), (mid_x, y + height - 2),
        (x, mid_y), (x + width - 1, mid_y),
    ]
    for point in edges_and_fill:
        assert source(*point)[:3] == target(*point)[:3], (label, point)
    delta = max(
        color_distance(source(col, row), target(col, row))
        for left in (x, x + width - CORNER)
        for top in (y, y + height - CORNER)
        for col in range(left, left + CORNER)
        for row in range(top, top + CORNER)
    )
    assert delta <= 6, (label, "rounded corner", delta)
    return delta


def icon_ink(pixel, bounds, icon):
    x, y, width, _ = bounds
    left, top, icon_width, icon_height = box(icon)
    background = pixel(x + width // 2, y + 2)[:3]
    colors = {
        (col, row): pixel(x + left + col, y + top + ICON_OFFSET + row)[:3]
        for col in range(icon_width)
        for row in range(icon_height)
    }
    ink = {point for point, color in colors.items() if color_distance(color, background) >= ICON_CONTRAST}
    solid = max(colors.values(), key=lambda color: sum(abs(a - b) for a, b in zip(color, background)))
    return ink, solid


def main():
    surfaces = icons = maximum = 0
    minimum_overlap = 1.0
    for style, suffix in (("nova", ""), ("vega", "-vega")):
        metrics = ARTIFACTS / f"browser-alerts-{style}-metrics.json"
        cases = json.loads(metrics.read_text(encoding="utf-8"))
        assert len(cases) == 14 and len({case["id"] for case in cases}) == 14
        (source_size, source), (target_size, target) = (
            read_png(ARTIFACTS / f"{engine}-alerts{suffix}.png")
            for engine in ("browser", "native")
        )
        assert source_size == target_size == (1040, 740)
        for case in cases:
            label = (style, case["id"])
            bounds = box(case["bounds"])
            maximum = max(maximum, compare_surface(source, target, bounds, label))
            surfaces += 1
            icon = next((part for part in case["parts"] if part["slot"].lower() == "svg"), None)
            if icon is None:
                continue
            expected, native = (icon_ink(pixel, bounds, icon) for pixel in (source, target))
            assert expected[1] == native[1], (label, "inherited SVG color", expected[1], native[1])
            overlap = len(expected[0] & native[0]) / len(expected[0] | native[0])
            assert overlap >= 0.94, (label, "SVG ink overlap", overlap)
            minimum_overlap = min(minimum_overlap, overlap)
            icons += 1
    assert surfaces == 28 and icons == 16
    print(f"Alert: {surfaces} painted surfaces, corner RGB delta at most {maximum}, "
          f"{icons} icons with identical solid color and at least {minimum_overlap:.1%} ink overlap")


if __name__ == "__main__":
    main()
