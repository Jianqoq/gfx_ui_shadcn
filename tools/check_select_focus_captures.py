"""Compare official/native option focus paint and GroupLabel glyph insets."""
import json
from math import ceil, floor
from pathlib import Path

from PIL import Image

root = Path(__file__).resolve().parents[1]


def ink_bounds(image, box):
    # The fixture label is muted text on an unbordered white surface. Read its actual
    # glyph coverage independently of the layout rectangle; matching outer boxes alone
    # missed Text painting at the border origin instead of its resolved content origin.
    points = [
        (x, y)
        for y in range(ceil(box["y"]) + 1, floor(box["y"] + box["height"]) - 1)
        for x in range(ceil(box["x"]) + 1, floor(box["x"] + box["width"]) - 1)
        if max(image.getpixel((x, y))) < 200
    ]
    assert points, ("missing label glyphs", box)
    return tuple(op(p[axis] for p in points) for axis, op in
                 [(0, min), (1, min), (0, max), (1, max)])


paint_count = label_count = 0
for style in ["nova", "vega"]:
    for step in [2, 3]:
        prefixes = [
            root / f"artifacts/{kind}-select-focus-{style}-step-{step}"
            for kind in ["browser", "native"]
        ]
        boxes = [
            {row["id"]: row["box"] for row in
             json.loads(p.with_suffix(".json").read_text(encoding="utf-8"))}
            for p in prefixes
        ]
        images = [Image.open(p.with_suffix(".png")).convert("RGB") for p in prefixes]
        for name in ["apple", "banana", "blueberry"]:
            colors = []
            for image, items in zip(images, boxes):
                b = items[f"light-selected-{name}"]
                point = (round(b["x"] + b["width"] - 28),
                         round(b["y"] + b["height"] / 2))
                colors.append(image.getpixel(point))
            assert max(abs(a - b) for a, b in zip(*colors)) <= 3, (
                style, step, name, colors)
            paint_count += 1

        labels = [items["light-selected-label"] for items in boxes]
        for axis in ["x", "y", "width", "height"]:
            assert abs(labels[0][axis] - labels[1][axis]) < 0.25, (
                style, step, axis, labels)
        glyphs = [ink_bounds(image, box) for image, box in zip(images, labels)]
        assert all(abs(a - b) <= 1 for a, b in zip(*glyphs)), (
            style, step, "GroupLabel glyph bounds", glyphs)
        label_count += 1

print(f"{paint_count} focus paint samples and {label_count} GroupLabel glyph bounds match")
