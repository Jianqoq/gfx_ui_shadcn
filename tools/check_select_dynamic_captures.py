"""Compare completed native dynamic-list sequences and paint with the pinned official browser."""
import json
from pathlib import Path
from PIL import Image

root = Path(__file__).resolve().parents[1]
source = json.loads((root / "tests/fixtures/select-dynamic-browser.json").read_text(encoding="utf-8"))
axes = ["x", "popupY", "width", "height", "groupHeight", "scroll"]
states = rows = arrows = paints = 0
reports = []

def compare(actual, expected):
    global states, rows
    assert all(abs(actual[key] - expected[key]) < 0.05 for key in axes), (actual, expected)
    assert actual["focused"] == expected["focused"]
    if expected.get("rows") is not None:
        assert len(actual["rows"]) == len(expected["rows"])
        for a, b in zip(actual["rows"], expected["rows"], strict=True):
            assert a["id"] == b["id"]
            assert all(abs(a[key] - b[key]) < 0.05 for key in ["top", "height"]), (a, b)
            rows += 1
    states += 1

for spec in source:
    suffix = f'select-dynamic-{spec["style"]}-{str(spec["aligned"]).lower()}'
    report = json.loads((root / f"artifacts/native-{suffix}.json").read_text(encoding="utf-8"))
    assert report["all_assertions_completed"] is True
    assert len(report["phases"]) == len(spec["phases"]) == 6
    for actual, expected in zip(report["phases"], spec["phases"], strict=True):
        assert actual["op"] == expected["op"]
        compare(actual["changed"], expected["changed"])
        for a, b in zip(actual["navigation"], expected["navigation"], strict=True):
            compare(a, b)
        if expected["steps"]:
            compare(actual["last_arrow_step"], expected["steps"][-1])
        else:
            assert actual["last_arrow_step"] is None
    final = spec["phases"][-1]["navigation"][-1]
    assert final["down"] is None
    images = [Image.open(root / f"artifacts/{kind}-{suffix}.png").convert("RGB")
              for kind in ["browser", "native"]]
    assert all(image.size == (1040, 360) for image in images)
    # After the count changes, the official auto-height Popup scrolls while List is natural.
    # Its scroll-arrow glyphs disappear; this pixel check catches a stale native List mode.
    x = round(final["x"] + final["width"] / 2)
    for offset in [12, final["height"] - 12]:
        y = round(final["popupY"] + offset)
        for image in images:
            assert not any(max(image.getpixel((px, py))) < 200
                           for px in range(x - 8, x + 8) for py in range(y - 8, y + 8)), (suffix, offset)
        arrows += 1
    point = (round(final["x"] + final["width"] - 12), round(final["popupY"] + 12))
    colors = [image.getpixel(point) for image in images]
    assert max(abs(a - b) for a, b in zip(*colors)) <= 1, (suffix, point, colors)
    paints += 1
    reports.append(report)

(root / "artifacts/native-select-dynamic-interactions.json").write_text(
    json.dumps(reports, indent=2) + "\n", encoding="utf-8")
print(f"{len(reports)} completed dynamic sequences: {states} states, {rows} row identities/geometries, {arrows} arrow-absence checks, {paints} paint samples match")
