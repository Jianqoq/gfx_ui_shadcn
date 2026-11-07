"""Compare actual native Badge geometry, input, and paint with the installed browser source."""
import json
import math
import sys
from pathlib import Path

from png_pixels import read_png


ROOT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("artifacts")
ORACLE = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("tests/fixtures/badge-browser.json")
VARIANTS = ("default", "secondary", "destructive", "outline", "ghost", "link")
HOVER_FRAMES = ("span-ghost", "link-default", "span-link")


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def box_delta(actual, reference):
    return max(abs(actual[key] - value) for key, value in reference.items())


def image_pair(stem):
    native_size, native = read_png(ROOT / f"native-badges-{stem}.png")
    browser_size, browser = read_png(ROOT / f"browser-badges-{stem}.png")
    assert native_size == browser_size == (860, 360), stem
    return native, browser


def check_pixels(stem, points):
    native, browser = image_pair(stem)
    for x, y in points:
        left, right = native(x, y), browser(x, y)
        assert max(abs(a - b) for a, b in zip(left, right)) <= 2, (stem, x, y, left, right)
    return len(points)


def center(box):
    return round(box["x"] + box["width"] / 2), round(box["y"] + box["height"] / 2)


def underline(stem, box):
    """A hovered Link has an added near-full-width stroke below its shaped text."""
    rest = image_pair(stem)
    hovered = image_pair(f"{stem}-span-link-hover")
    rows = []
    x = round(box["x"])
    width = round(box["width"])
    y = round(box["y"])
    for before, after in zip(rest, hovered, strict=True):
        changed = [
            sum(before(col, row) != after(col, row) for col in range(x, x + width))
            for row in range(y, y + round(box["height"]) + 2)
        ]
        assert max(changed) >= width - 2, (stem, changed)
        rows.append(changed.index(max(changed)))
    assert abs(rows[0] - rows[1]) <= 1, (stem, rows)


def scoped_decoration(stem, reference, actual):
    rest = image_pair(stem)
    hovered = image_pair(f"{stem}-decoration-hover")
    released = image_pair(f"{stem}-live")
    for label, decorated in (("direct", True), ("nested", True), ("blockified", True),
                             ("atomic", False), ("absolute", False)):
        identifier = f"decoration-{label}"
        strokes = []
        for before, after, idle_again, box in zip(
            rest, hovered, released, (actual[identifier]["box"], reference[identifier]), strict=True
        ):
            left, right = math.ceil(box["x"]), math.floor(box["x"] + box["width"])
            y = round(box["y"])
            rows = range(y, math.ceil(box["y"] + box["height"] + 2))
            changes = [
                [after(x, row) for x in range(left, right) if before(x, row) != after(x, row)]
                for row in rows
            ]
            assert all(
                idle_again(x, row) == before(x, row) for row in rows for x in range(left, right)
            ), (stem, identifier, "underline outlived hover")
            row = max(changes, key=len)
            if not decorated:
                assert not row, (stem, identifier, "unexpected inherited underline")
                continue
            assert len(row) >= right - left - 2, (stem, identifier, "missing underline")
            strokes.append((changes.index(row), row[len(row) // 2]))
        if decorated:
            (native_y, native), (browser_y, browser) = strokes
            assert abs(native_y - browser_y) <= 1, (stem, identifier, strokes)
            assert max(abs(a - b) for a, b in zip(native, browser)) <= 2, (stem, identifier, strokes)


def literal_layout(stem, expected, actual):
    identifier = expected["id"]
    assert len(expected["textBounds"]) <= 1, (stem, identifier, "browser label wrapped")
    delta = [box_delta(actual[identifier]["box"], expected["box"])]
    for suffix, box in (("icon", expected["icon"]),
                        ("label", next(iter(expected["textBounds"]), None))):
        node = actual.get(f"{identifier}-{suffix}")
        if box is None:
            assert node is None, (stem, identifier, suffix, "unexpected layout item")
        else:
            assert node is not None, (stem, identifier, suffix, "missing layout item")
            if suffix == "label":
                assert node["box"]["height"] == 16, (stem, identifier, "native label wrapped")
            delta.append(box_delta(node["box"], box))
    assert max(delta) < 0.08, (stem, identifier, delta, expected)
    return delta


maximum = 0.0
boxes = samples = tabs = literals = 0
for report in read_json(ORACLE)["reports"]:
    stem = f"{report['style']}-{report['mode']}"
    reference = {row["id"]: row["box"] for row in report["initial"]}
    actual = {row["id"]: row for row in read_json(ROOT / f"native-badges-{stem}.json")}
    for identifier, box in reference.items():
        if box["width"] == box["height"] == 0:
            assert identifier not in actual, (stem, identifier)
            continue
        delta = box_delta(actual[identifier]["box"], box)
        assert delta < 0.08, (stem, identifier, delta, actual[identifier]["box"], box)
        maximum = max(maximum, delta)
        boxes += 1

    for expected in report["literals"]:
        delta = literal_layout(stem, expected, actual)
        maximum = max(maximum, *delta)
        boxes += len(delta)
        literals += 1

    interaction = read_json(ROOT / f"native-badges-{stem}-interaction.json")
    order = [row["id"] for row in report["focus"]]
    width = interaction.pop("transitionWidth")
    initial_width = actual["live"]["box"]["width"]
    assert initial_width < width < initial_width + 2, (stem, width)
    assert interaction == {"tab": order, "activations": 2, "sameLiveOwner": True}
    tabs += len(order)
    live = next(row["box"] for row in read_json(ROOT / f"native-badges-{stem}-live.json")
                if row["id"] == "live")
    assert box_delta(live, report["live"]["box"]) < 0.08, (stem, live, report["live"]["box"])

    points = []
    for prefix in ("span", "link"):
        for variant in VARIANTS:
            box = reference[f"{prefix}-{variant}"]
            points.append((round(box["x"] + 5), center(box)[1]))
    for identifier in ("unmarked-icon", "leading-icon", "trailing-icon", "both-start", "both-end", "rtl-icon"):
        points.append(center(reference[identifier]))
    clip = reference["clipped"]
    points.extend([(round(clip["x"] - 3), center(clip)[1]),
                   (round(clip["x"] + clip["width"] + 3), center(clip)[1])])
    for expected in report["literals"]:
        _, y = center(expected["box"])
        points.append((round(expected["box"]["x"] + 4), y))
        if expected["icon"]:
            points.append(center(expected["icon"]))
    samples += check_pixels(stem, points)
    for identifier in HOVER_FRAMES:
        box = reference[identifier]
        samples += check_pixels(f"{stem}-{identifier}-hover", [(round(box["x"] + 5), center(box)[1])])
    underline(stem, reference["span-link-label"])
    scoped_decoration(stem, reference, actual)
    focused = reference["link-outline"]
    x, y = center(focused)[0], round(focused["y"])
    samples += check_pixels(f"{stem}-focus", [(x, y + offset) for offset in (-3, -2, -1, 0)])
    x, y = round(live["x"]), round(live["y"])
    samples += check_pixels(f"{stem}-live", [(x + dx, y + dy) for dx in range(3, 9) for dy in (0, 1)])

print(f"{boxes} Badge boxes, {tabs} Tab stops, and {samples} structural paint samples match")
print(f"{literals} literal text and icon configurations match")
print(f"Maximum layout difference {maximum:.6f}px")
