"""Compare MarkerContent underline and hover ink in actual DX12 and Chromium frames."""
import json
from pathlib import Path

from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "artifacts/marker-content-links"


def ink(image, box):
    (width, height), pixel = image
    scale = width / 360
    x0, y0, x1, y1 = map(round, (
        box["x"] * scale, box["y"] * scale,
        (box["x"] + box["width"]) * scale, (box["y"] + box["height"]) * scale,
    ))
    background = pixel(width - 2, height - 2)

    def contrast(color):
        return sum(abs(a - b) for a, b in zip(color, background, strict=True))

    rows = [[pixel(x, y) for x in range(x0, x1)] for y in range(y0, y1)]
    color = max((color for row in rows for color in row), key=contrast)
    assert contrast(color) > 90, box
    # All captions are descender-free. A dense row near the bottom is painted decoration.
    underline = any(
        sum(contrast(color) > 90 for color in row) >= (x1 - x0) * 0.75
        for row in rows[len(rows) * 3 // 4:]
    )
    return color, underline


def main():
    source = json.loads((ROOT / "tests/fixtures/marker-content-links-browser.json").read_text())
    paints, dimensions = [], []
    for profile in source["profiles"]:
        name = f"{profile['style']}-{profile['mode']}"
        native = json.loads((OUTPUT / f"native-{name}.json").read_text())
        for observed, expected in zip(native, profile["frames"], strict=True):
            phase = expected["phase"]
            assert observed["phase"] == phase
            images = [read_png(OUTPUT / f"{engine}-{name}-{phase}.png")
                      for engine in ("native", "browser")]
            assert observed["boxes"].keys() == expected["parts"].keys()
            for id, part in expected["parts"].items():
                n, b = observed["boxes"][id], part["box"]
                delta = max(abs(n[key] - b[key]) for key in ("width", "height"))
                dimensions.append((delta, name, phase, id))
                native_ink, native_line = ink(images[0], n)
                browser_ink, browser_line = ink(images[1], b)
                assert native_line == browser_line == (part["decoration"] == "underline"), (
                    name, phase, id, native_line, browser_line, part["decoration"],
                )
                diff = max(abs(a - b) for a, b in zip(native_ink, browser_ink, strict=True))
                paints.append((diff, name, phase, id, native_ink, browser_ink))
    assert len(paints) == len(dimensions) == 48
    worst_box, worst_paint = max(dimensions), max(paints)
    assert worst_box[0] <= 0.06, worst_box
    assert worst_paint[0] <= 2, worst_paint
    print(f"48 link paint checks, maximum RGB channel difference {worst_paint[0]}")
    print(f"48 link dimensions, maximum difference {worst_box[0]:.6f}px")


if __name__ == "__main__":
    main()
