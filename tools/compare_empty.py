"""Compare actual Empty layout and paint against the default Chromium scene."""

import json
import sys
from pathlib import Path

from png_pixels import read_png

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / "artifacts"
default = json.loads((root / "browser-empty.json").read_text(encoding="utf-8"))
controls = {
    scene["style"]: scene
    for scene in json.loads((root / "browser-empty-layout.json").read_text(encoding="utf-8"))
}
count = samples = 0
maximum = control_gap = 0.0
for scene in default:
    style = scene["style"]
    native = {
        row["id"]: row
        for row in json.loads((root / f"native-empty-{style}.json").read_text(encoding="utf-8"))
    }
    expected = {row["id"]: row for row in scene["rows"]}
    control = controls[style]
    assert control["fontOpticalSizing"] == "none"
    assert native.keys() == expected.keys() == {row["id"] for row in control["rows"]}, style
    for identifier, row in expected.items():
        assert row["optical"] == "auto"
        for key, value in row["box"].items():
            delta = abs(native[identifier]["box"][key] - value)
            # Allow three Chromium layout units for the accumulated text width.
            # Position and height retain the prior gate.
            limit = 3 / 64 if key == "width" else 0.03
            assert delta < limit, (style, identifier, key, delta)
            maximum = max(maximum, delta)
        count += 1
    for row in control["rows"]:
        control_gap = max(control_gap, max(
            abs(native[row["id"]]["box"][key] - value) for key, value in row["box"].items()
        ))
    size, reference = read_png(root / f"browser-empty-{style}.png")
    native_size, paint = read_png(root / f"native-empty-{style}.png")
    assert native_size == size == (1040, 1000)
    for mode in ("light", "dark"):
        media = expected[f"{mode}-icon-media"]["box"]
        image = expected[f"{mode}-image-art"]["box"]
        backdrop = 25 if mode == "light" else 545
        points = [
            (int(media["x"]) + 3, int(media["y"] + media["height"] / 2)),
            (int(image["x"]) + 20, int(image["y"]) + 10),
            (backdrop, 55),
        ]
        for x, y in points:
            assert max(abs(a - b) for a, b in zip(paint(x, y), reference(x, y))) <= 2, (style, mode, x, y)
            samples += 1
        for suffix in ("icon-heading", "icon-copy", "image-heading", "image-note", "plain-heading"):
            row = expected[f"{mode}-{suffix}"]
            box = row["box"]
            background = reference(backdrop, 55)
            contrast = max(abs(a - b) for a, b in zip(row["colorRgb"], background))
            assert contrast > 0
            ink = sum(
                max(abs(a - b) for a, b in zip(paint(x, y), background)) >= contrast * 0.5
                for y in range(int(box["y"]), int(box["y"] + box["height"]))
                for x in range(int(box["x"]), int(box["x"] + box["width"]))
            )
            assert ink > 3, (style, mode, suffix, "text foreground missing", ink)
print(f"{count} default Empty boxes (max {maximum:.6f}px), {samples} surface and 20 text-ink checks passed")
print(f"Explicit optical-none control separation: {control_gap:.6f}px")
(root / "empty-default-comparison.json").write_text(json.dumps({
    "boxes": count, "max_box_delta": maximum, "solid_samples": samples, "text_ink_checks": 20,
    "optical_none_control_delta": control_gap,
}, indent=2) + "\n", encoding="utf-8", newline="\n")
