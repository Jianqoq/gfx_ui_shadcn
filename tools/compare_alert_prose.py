"""Compare real Chromium and DX12 Alert prose geometry and rendered underlines."""
import json
import math
from collections import Counter
from pathlib import Path

from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1] / "artifacts"
LINKS = ("title-link", "description-link")


def report(origin, scene):
    return json.loads((ROOT / f"{origin}-{scene}.json").read_text(encoding="utf-8"))


def underline(pixels, box):
    columns = range(math.ceil(box["x"]) + 2, math.floor(box["x"] + box["width"]) - 2)
    background = pixels(columns.start, math.floor(box["y"]) - 1)[:3]
    rows = []
    for y in range(math.floor(box["y"] + box["height"] * 0.75),
                   math.ceil(box["y"] + box["height"]) + 1):
        colors = Counter(pixels(x, y)[:3] for x in columns)
        colors.pop(background, None)
        if colors:
            color, count = colors.most_common(1)[0]
            if count >= len(columns) * 0.8:
                rows.append((y, color))
    assert len(rows) == 1, ("expected one underline row", box, rows)
    return rows[0]


max_delta = 0.0
boxes = bars = 0
for style in ("nova", "vega"):
    for mode in ("light", "dark"):
        scene = f"alert-prose-{style}-{mode}"
        browser, native = (report(origin, scene) for origin in ("browser", "native"))
        for id, source in browser["idle"].items():
            actual = native["idle"][id]
            delta = max(abs(actual["box"][key] - value) for key, value in source["box"].items())
            assert delta <= 0.02, (scene, id, source["box"], actual["box"])
            assert actual["href"] == source["href"], (scene, id, "destination")
            if id in LINKS:
                assert actual["focusable"] and actual["invokable"], (scene, id, "link semantics")
            assert native["hover"][id] == native["normal"][id] == actual, (scene, id, "stable box")
            max_delta = max(max_delta, delta)
            boxes += 1
        for phase, targets in (("", LINKS), ("-hover", ("description-link",))):
            _, reference_pixels = read_png(ROOT / f"browser-{scene}{phase}.png")
            _, native_pixels = read_png(ROOT / f"native-{scene}{phase}.png")
            for id in targets:
                box = browser["idle"][id]["box"]
                expected_y, expected_rgb = underline(reference_pixels, box)
                actual_y, actual_rgb = underline(native_pixels, box)
                assert expected_y == actual_y, (scene, id, phase, expected_y, actual_y)
                assert max(abs(a - b) for a, b in zip(expected_rgb, actual_rgb)) <= 2, (
                    scene, id, phase, expected_rgb, actual_rgb)
                bars += 1

print(f"{boxes} native/browser boxes (max {max_delta:.6f}px) and {bars} rendered underline samples match")
