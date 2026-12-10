"""Compare the installed Chromium tooltip shortcut with four real native windows."""
from hashlib import sha256
import json
from pathlib import Path

from png_pixels import read_png


ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "artifacts/kbd-tooltip"


def local_box(box, popup):
    x, y, w, h = box
    return (x - popup[0], y - popup[1], w, h)


def color(image, box, dx, dy):
    (width, _), pixel = read_png(image)
    scale = width / 360
    return pixel(int((box[0] + dx) * scale), int((box[1] + dy) * scale))


def main():
    oracle = json.loads((ROOT / "tests/fixtures/kbd-tooltip-browser.json").read_text())
    for file, expected in oracle["sources"].items():
        assert sha256((ROOT / file).read_bytes()).hexdigest() == expected, file
    geometry, colors = [], []
    assert len(oracle["profiles"]) == 4
    for profile in oracle["profiles"]:
        name = f"{profile['style']}-{profile['mode']}"
        actual = json.loads((OUTPUT / f"native-{name}.json").read_text())
        assert actual[0]["boxes"] == actual[2]["boxes"], name
        for native, browser in zip(actual, profile["states"], strict=True):
            phase = browser["phase"]
            assert native["phase"] == phase
            n, b = native["boxes"], browser["boxes"]
            assert n.keys() == b.keys()
            right = n["popup"][0] + n["popup"][2] - n["key"][0] - n["key"][2]
            assert abs(right - browser["rightPadding"]) <= 0.05, (name, phase, right)
            assert abs(n["popup"][0] + n["popup"][2] / 2 - 172) <= 0.51
            for part in b:
                error = max(
                    abs(a - c) for a, c in zip(
                        local_box(n[part], n["popup"]),
                        local_box(b[part], b["popup"]),
                        strict=True,
                    )
                )
                geometry.append((error, name, phase, part))
            # Stay inside the flat parts of the key and popup, outside the text and rounded corners.
            for part, dx, dy in [("key", 4, 5), ("popup", 9, 6)]:
                a = color(OUTPUT / f"native-{name}-{phase}.png", n[part], dx, dy)
                c = color(OUTPUT / f"browser-{name}-{phase}.png", b[part], dx, dy)
                assert a == color(OUTPUT / f"native-{name}-{phase}.png", n[part], dx, dy + 1)
                colors.append((max(abs(x - y) for x, y in zip(a, c, strict=True)),
                               name, phase, part, a, c))
    assert len(geometry) == 48 and len(colors) == 24
    worst_box, worst_color = max(geometry), max(colors)
    assert worst_box[0] <= 0.05, worst_box
    assert worst_color[0] <= 2, worst_color
    print(f"48 local boxes, maximum difference {worst_box[0]:.6f}px")
    print(f"24 flat paint samples, maximum RGB channel difference {worst_color[0]}")


if __name__ == "__main__":
    main()
