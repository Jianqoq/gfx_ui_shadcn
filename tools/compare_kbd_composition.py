"""Compare actual native/Chromium Kbd geometry and flat paint samples."""
import json
import math
from pathlib import Path

from png_pixels import read_png

ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts"


def sample(image, box):
    (width, _), pixel = image
    scale = width / 480
    x, y, w, _ = box
    return pixel(int((x + w / 2) * scale), int((y + 1) * scale))


def icon_ink(image, box):
    (width, _), pixel = image
    scale = width / 480
    x, y, w, h = box
    left, top = math.floor(x * scale), math.floor(y * scale)
    background = pixel(left, top)
    points = [
        (xx, yy)
        for xx in range(left, math.ceil((x + w) * scale))
        for yy in range(top, math.ceil((y + h) * scale))
        if max(
            abs(a - b)
            for a, b in zip(pixel(xx, yy)[:3], background[:3], strict=True)
        ) > 40
    ]
    assert points, box
    return [
        min(xx for xx, _ in points) / scale,
        min(yy for _, yy in points) / scale,
        (max(xx for xx, _ in points) + 1) / scale,
        (max(yy for _, yy in points) + 1) / scale,
    ]


def main():
    geometries, paint, icons = [], [], []
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            scene = f"kbd-composition-{style}-{mode}"
            native = json.loads((ARTIFACTS / f"native-{scene}.json").read_text())
            browser = json.loads((ARTIFACTS / f"browser-{scene}.json").read_text())
            for n, b in zip(native, browser, strict=True):
                assert n["phase"] == b["phase"]
                assert n["boxes"].keys() == b["boxes"].keys()
                phase = n["phase"]
                for key, box in n["boxes"].items():
                    error = max(
                        abs(x - y) for x, y in zip(box, b["boxes"][key], strict=True)
                    )
                    geometries.append((error, scene, phase, key, box, b["boxes"][key]))
                images = [
                    read_png(ARTIFACTS / f"{source}-{scene}-{phase}.png")
                    for source in ("native", "browser")
                ]
                native_ink = icon_ink(images[0], n["boxes"]["authored"])
                source_ink = icon_ink(images[1], b["boxes"]["authored"])
                error = max(
                    abs(x - y)
                    for x, y in zip(native_ink, source_ink, strict=True)
                )
                icons.append((error, scene, phase, native_ink, source_ink))
                for key in ("command", "composed", "tooltip"):
                    a = sample(images[0], n["boxes"][key])
                    c = sample(images[1], b["boxes"][key])
                    error = max(abs(x - y) for x, y in zip(a, c, strict=True))
                    paint.append((error, scene, phase, key, a, c))
    worst = max(geometries)
    assert len(geometries) == 104 and len(paint) == 24 and len(icons) == 8
    print(f"104 layout boxes; maximum difference {worst[0]:.6f}px: {worst[1:4]}")
    print(f"24 background samples; maximum channel difference {max(paint)[0]}")
    assert worst[0] <= 0.05, worst
    assert max(paint)[0] <= 1, max(paint)
    # Device coverage may extend one pixel; the SVG content must still fit proportionally.
    assert max(icons)[0] <= 1, max(icons)
    print(f"8 painted non-square icon viewports; maximum ink-bound difference {max(icons)[0]}px")


if __name__ == "__main__":
    main()
