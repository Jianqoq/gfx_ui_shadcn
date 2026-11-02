"""Verify completed native removal sequences and final raster against the untouched official Select."""
import json
from pathlib import Path
from PIL import Image

root = Path(__file__).resolve().parents[1]
source = json.loads((root / "tests/fixtures/select-removals-browser.json").read_text(encoding="utf-8"))
reports = []
states = options = paints = 0


def events(value):
    return [{**event, "reason": event["reason"].replace("-", "").lower()} for event in value]


def ink(image, box):
    # Include antialias coverage of 50%-opacity disabled text; dark-core masks trim its edges.
    points = [(x, y) for y in range(box[1], box[3]) for x in range(box[0], box[2])
              if max(image.getpixel((x, y))) < 240]
    assert points, box
    return (min(x for x, _ in points), min(y for _, y in points),
            max(x for x, _ in points), max(y for _, y in points))


for spec in source:
    suffix = f'select-removal-{spec["style"]}-{str(spec["aligned"]).lower()}-{spec["name"]}'
    report = json.loads((root / f"artifacts/native-{suffix}.json").read_text(encoding="utf-8"))
    assert report["all_assertions_completed"] is True
    assert len(report["phases"]) == len(spec["phases"])
    for native, browser in zip(report["phases"], spec["phases"], strict=True):
        assert native["op"] == browser["op"]
        actual, expected = native["state"], browser["state"]
        for key in ["value", "open", "focused", "options"]:
            assert actual[key] == expected[key], (suffix, native["op"], key, actual[key], expected[key])
        # Native AX exposes an empty ComboBox value while the browser Value paints a placeholder.
        empty = expected["value"] is None or expected["value"] == []
        assert actual["semanticValue"] == ("" if empty else expected["display"])
        assert events(actual["events"]) == events(expected["events"])
        if expected["popup"] is None:
            assert actual["popup"] is None
        else:
            assert all(abs(actual["popup"][axis] - expected["popup"][axis]) < 0.05
                       for axis in ["x", "y", "width", "height"])
        states += 1
        options += len(expected["options"])
    images = [Image.open(root / f"artifacts/{kind}-{suffix}.png").convert("RGB")
              for kind in ["browser", "native"]]
    assert all(image.size == (1040, 360) for image in images)
    final = spec["phases"][-1]["state"]
    popup = final["popup"]
    count = len(final["options"])
    if final["visual"]["popupOutline"]["style"] == "auto":
        for offset in [-1, 0]:
            point = (round(popup["x"] + popup["width"] / 2), round(popup["y"]) + offset)
            colors = [image.getpixel(point) for image in images]
            assert max(abs(a - b) for a, b in zip(*colors)) <= 1, (suffix, "popup focus outline", point, colors)
            paints += 1
    for index in range(count):
        point = (round(popup["x"] + popup["width"] / 2),
                 round(popup["y"] + popup["height"] * (index + .5) / count))
        colors = [image.getpixel(point) for image in images]
        assert max(abs(a - b) for a, b in zip(*colors)) <= 1, (suffix, point, colors)
        paints += 1
    # Cases ending with null/missing values exercise visible placeholder/retained-label ink,
    # independently of AX's deliberately empty value. Exclude any aligned popup overlap.
    if not spec["aligned"]:
        boxes = [ink(image, (34, 53, 154, 77)) for image in images]
        assert all(abs(a - b) <= 1 for a, b in zip(*boxes)), (suffix, boxes)
        paints += 1
    reports.append(report)

(root / "artifacts/native-select-removal-interactions.json").write_text(
    json.dumps(reports, indent=2) + "\n", encoding="utf-8")
print(f"{len(reports)} complete source/native sequences: {states} states, {options} option states and {paints} final paint/ink comparisons match")
