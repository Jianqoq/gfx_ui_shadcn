"""Verify that the native midpoint contains both fading month captions."""
import json
from pathlib import Path

from png_pixels import read_png

ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts"
PHASES = ("initial", "motion-midpoint", "motion-settled")


def verify_caption(key):
    phases = json.loads((ARTIFACTS / f"native-calendar-{key}.json").read_text(encoding="utf-8"))
    caption = next(node["box"] for node in phases[0]["nodes"] if node["id"] == "month-0.caption")
    frames = [read_png(ARTIFACTS / f"native-calendar-{key}-{phase}.png") for phase in PHASES]
    assert all(size == (880, 640) for size, _ in frames), key
    old, sample, current = (pixels for _, pixels in frames)
    background = old(round(caption["x"] - 4), round(caption["y"]))[0]

    removed = []
    added = []
    for y in range(round(caption["y"] + 4), round(caption["y"] + caption["height"] - 4)):
        for x in range(round(caption["x"] + caption["height"]), round(caption["x"] + caption["width"] - caption["height"])):
            before, middle, after = (abs(pixel(x, y)[0] - background) for pixel in (old, sample, current))
            if before >= 70 and after <= 5:
                removed.append(middle / before)
            if after >= 70 and before <= 5:
                added.append(middle / after)

    for samples, minimum, maximum in [(removed, 0.08, 0.50), (added, 0.55, 0.96)]:
        visible = sum(minimum <= sample <= maximum for sample in samples)
        assert len(samples) >= 20 and visible >= len(samples) / 2, (key, len(samples), visible)


if __name__ == "__main__":
    keys = [f"{style}-{mode}-motion-{direction}"
            for style in ("nova", "vega") for mode in ("light", "dark") for direction in ("ltr", "rtl")]
    for key in keys:
        verify_caption(key)
    print(f"Both Calendar month captions are visible at the midpoint in {len(keys)} Windows captures.")
