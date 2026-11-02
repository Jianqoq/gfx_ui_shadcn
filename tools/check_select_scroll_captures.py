"""Validate completed native scroll sequences and actual arrow/option paint against the browser."""
import json
from pathlib import Path
from PIL import Image

root = Path(__file__).resolve().parents[1]
source = json.loads((root / "tests/fixtures/select-scroll-browser.json").read_text(encoding="utf-8"))
states = icons = paints = 0
reports = []
axes = ["scroll", "height", "popupY", "groupHeight", "x", "width"]

def compare(actual, expected):
    global states
    assert all(abs(actual[key] - expected[key]) < 0.05 for key in axes), (actual, expected)
    states += 1

def icon_bounds(image, state, up):
    x = round(state["x"] + state["width"] / 2)
    y = round(state["popupY"] + (12 if up else state["height"] - 12))
    points = [(px, py) for py in range(y - 8, y + 8) for px in range(x - 8, x + 8)
              if max(image.getpixel((px, py))) < 200]
    if not points:
        return None
    return tuple(op(p[axis] for p in points)
                 for axis, op in [(0, min), (1, min), (0, max), (1, max)])

for case in source:
    style, aligned, selection = case["style"], case["aligned"], case["selection"]
    suffix = f"select-scroll-{style}-{str(aligned).lower()}-{selection}"
    actual = json.loads((root / f"artifacts/native-{suffix}.json").read_text(encoding="utf-8"))
    assert actual["all_assertions_completed"] is True
    compare(actual["initial"], case["initial"])
    for a, b in zip(actual["wheels"], case["wheels"], strict=True):
        compare(a, b)
    compare(actual["reopened"], case["reopened"])
    for a, b in zip(actual["navigation"], case["navigation"], strict=True):
        compare(a, b)
    if aligned:
        compare(actual["hover"]["down"], case["steps"][-1])
        compare(actual["hover"]["up"], case["upSteps"][-1])
    images = [Image.open(root / f"artifacts/{kind}-{suffix}.png").convert("RGB")
              for kind in ["browser", "native"]]
    assert all(image.size == (1040, 360) for image in images)
    final = case["navigation"][-1]
    for up in [True, False]:
        bounds = [icon_bounds(image, final, up) for image in images]
        expected = final["up" if up else "down"] is not None
        assert all((b is not None) == expected for b in bounds), (suffix, up, bounds)
        if expected:
            assert all(abs(a - b) <= 1 for a, b in zip(*bounds)), (suffix, up, bounds)
        icons += 1
    point = (round(final["x"] + final["width"] - 12), round(final["popupY"] + 12))
    colors = [image.getpixel(point) for image in images]
    assert max(abs(a - b) for a, b in zip(*colors)) <= 1, (suffix, point, colors)
    paints += 1
    reports.append(actual)

(root / "artifacts/native-select-scroll-interactions.json").write_text(
    json.dumps(reports, indent=2) + chr(10), encoding="utf-8")
print(f"{len(reports)} native sequences, {states} geometry readings, {icons} arrow glyph checks, {paints} paint samples match")
