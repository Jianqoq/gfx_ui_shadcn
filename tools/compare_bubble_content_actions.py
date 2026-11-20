"""Compare unfiltered BubbleContent screenshot pixels and measured layout with pinned Chromium."""

import json
import math
from pathlib import Path

from PIL import Image

ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts"
profiles = json.loads((ARTIFACTS / "bubble-content-action-browser.json").read_text(encoding="utf-8"))


def pixels(stem, box, state):
    with Image.open(ARTIFACTS / f"{stem}-{state}.png") as image:
        rgb = image.convert("RGB")
        x = math.floor(box["x"] + box["width"] / 2)
        y = math.floor(box["y"] + box["height"] - 4)
        # In the borderless Ghost style there is no vertical padding, so sample its left
        # edge on the bottom row, below the label's ink.
        if box["height"] < 30:
            x = math.floor(box["x"] + 2)
            y = math.floor(box["y"] + box["height"] - 2)
        result = [rgb.getpixel((x, y))]
        if state.endswith("-focus"):
            # The center of the top edge avoids corner antialiasing and label overlap.
            result.append(rgb.getpixel((math.floor(box["x"] + box["width"] / 2),
                                        math.floor(box["y"] - 1.5))))
        return result


errors = []
paint_max = geometry_max = samples = 0
for profile in profiles:
    key = f'{profile["style"]}-{profile["mode"]}'
    native = f"native-bubble-action-{key}"
    browser = f"browser-bubble-action-{key}"
    boxes = {node["id"]: node["box"] for node in json.loads((ARTIFACTS / f"{native}.json").read_text(encoding="utf-8"))}
    for part in profile["parts"] + profile["exceptions"]:
        name = part["id"]
        target = boxes[name]
        expected = part["idle"]["box"]
        for axis in ("width", "height"):
            delta = abs(target[axis] - expected[axis])
            geometry_max = max(geometry_max, delta)
            if delta > 0.04:
                errors.append((key, name, axis, target[axis], expected[axis]))
        states = ["idle", f"{name}-hover"]
        if "focus" in part:
            states.append(f"{name}-focus")
        for state in states:
            actual_paint = pixels(native, target, state)
            source_paint = pixels(browser, expected, state)
            for a, b in zip(actual_paint, source_paint, strict=True):
                delta = max(abs(x - y) for x, y in zip(a, b, strict=True))
                paint_max = max(paint_max, delta)
                if delta > 2:
                    errors.append((key, name, state, a, b))
                samples += 1

if errors:
    for line in errors[:30]:
        print(*line)
    raise SystemExit(f"{len(errors)} mismatches; max size {geometry_max:.4f}px, paint {paint_max} channels")
print(f"{len(profiles)} native and Chromium scenes; {samples} samples; max size {geometry_max:.4f}px, paint {paint_max} channels")
