"""Compare the text-line ink bounds of the browser and DX12 Breadcrumb captures."""
import json
from itertools import product
from math import floor
from pathlib import Path

from PIL import Image, ImageChops


ROOT = Path(__file__).resolve().parents[1]


def ink_lines(path, scale):
    with Image.open(path) as source:
        image = source.convert("L")
    background = Image.new("L", image.size, image.getpixel((0, 0)))
    mask = ImageChops.difference(image, background).point(lambda value: 255 if value > 28 else 0)
    bounds = mask.getbbox()
    assert bounds is not None, path

    runs = []
    # Combining marks can leave a small vertical gap within one glyph. Merge
    # those gaps without merging adjacent 20px line boxes.
    max_gap = floor(3 * scale)
    for y in range(bounds[1], bounds[3]):
        if mask.crop((0, y, image.width, y + 1)).getbbox() is None:
            continue
        if runs and y - runs[-1][1] <= max_gap:
            start, _ = runs[-1]
            runs[-1] = start, y + 1
        else:
            runs.append((y, y + 1))
    lines = []
    for start, end in runs:
        left, _, right, _ = mask.crop((0, start, image.width, end)).getbbox()
        lines.append((left, start, right, end))
    return image.size, lines


def main():
    fixture = json.loads((ROOT / "tests/fixtures/breadcrumb-wrap-browser.json").read_text())
    state = next(state for state in fixture["states"] if state["width"] == 148)
    expected_lines = sum(len(part["rows"]) for part in state["parts"])
    pairs = 0
    maximum = 0.0
    for profile, scale in product(fixture["profiles"], (1, 1.25, 1.5, 2)):
        key = f"{profile['style']}-{profile['mode']}-{scale}"
        browser, native = (
            ink_lines(ROOT / "artifacts" / f"{engine}-breadcrumb-wrap-{key}.png", scale)
            for engine in ("browser", "native")
        )
        assert browser[0] == native[0], (key, browser[0], native[0])
        assert len(browser[1]) == len(native[1]) == expected_lines, (key, browser[1], native[1])
        for source, target in zip(browser[1], native[1], strict=True):
            delta = max(abs(a - b) for a, b in zip(source, target)) / scale
            assert delta <= 1.0, (key, source, target, delta)
            maximum = max(maximum, delta)
            pairs += 1
    print(f"Breadcrumb: {pairs} paired text lines; maximum edge difference {maximum:.2f} logical px")


if __name__ == "__main__":
    main()
