"""Compare the painted Alert description across the installed responsive wrap states."""
import json
from itertools import product
from pathlib import Path

from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1] / "artifacts"
LINE_HEIGHT = 20
INK_THRESHOLD = 32


def line_bounds(path, expected_size, line_count):
    size, pixel = read_png(path)
    assert size == tuple(expected_size), (path, size, expected_size)
    width, height = size
    assert height == line_count * LINE_HEIGHT, (path, height, line_count)
    background = pixel(0, 0)[:3]
    lines = []
    for top in range(0, height, LINE_HEIGHT):
        ink = [
            (x, y)
            for y in range(top, top + LINE_HEIGHT)
            for x in range(width)
            if max(abs(a - b) for a, b in zip(pixel(x, y)[:3], background)) >= INK_THRESHOLD
        ]
        assert ink, (path, top)
        xs, ys = zip(*ink)
        lines.append((min(xs), min(ys), max(xs) + 1, max(ys) + 1))
    return lines


def main():
    states = json.loads((ROOT / "browser-alert-wrap.json").read_text(encoding="utf-8"))
    keys = set(product(("nova", "vega"), ("light", "dark"), ("balance", "pretty", "restored")))
    assert len(states) == len(keys)
    pairs, maximum = 0, 0
    for state in states:
        key = state["style"], state["mode"], state["phase"]
        keys.remove(key)
        suffix = "-".join(key)
        browser, native = (ROOT / f"{engine}-alert-wrap-{suffix}.png" for engine in ("browser", "native"))
        if key[2] == "restored":
            for image in (browser, native):
                baseline = image.with_name(image.name.replace("-restored.png", "-balance.png"))
                assert image.read_bytes() == baseline.read_bytes(), (image, "restored frame changed")
        source, target = (
            line_bounds(image, state["size"], len(state["lines"])) for image in (browser, native)
        )
        for expected, actual in zip(source, target, strict=True):
            difference = max(abs(a - b) for a, b in zip(expected, actual))
            assert difference <= 1, (key, expected, actual, difference)
            maximum = max(maximum, difference)
            pairs += 1
    print(f"Alert: {len(states)} paired frames, {pairs} paired text lines, maximum edge delta {maximum}px")


if __name__ == "__main__":
    main()
