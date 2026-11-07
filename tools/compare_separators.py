"""Compare installed Base UI Separator with native layout, focus and painted rules."""
import json
import math
from pathlib import Path

from png_pixels import read_png

ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts"
PARTS = ("default", "intrinsic", "intrinsic-sibling", "rtl", "rtl-sibling", "live", "column", "authored")
PHASES = ("initial", "vertical", "overridden", "removed", "restored", "horizontal")


def pixels(scene, phase, layout):
    suffix = "" if phase == "initial" else "-vertical"
    size, browser = read_png(ARTIFACTS / f"browser-{scene}{suffix}.png")
    native_size, native = read_png(ARTIFACTS / f"native-{scene}{suffix}.png")
    assert size == native_size == (480, 340)
    maximum = samples = 0
    for part in ("default", "intrinsic", "rtl", "live", "presentation"):
        x, y, w, h = layout[part]
        horizontal = w > h
        center = math.floor(x + w / 2), math.floor(y + h / 2)
        # Sample every row/column inside the rule plus one background pixel on each side.
        start = int(y if horizontal else x)
        end = int((y + h) if horizontal else (x + w))
        for coordinate in range(start - 1, end + 1):
            point = (center[0], coordinate) if horizontal else (coordinate, center[1])
            expected, actual = browser(*point), native(*point)
            delta = max(abs(a - b) for a, b in zip(expected, actual))
            assert delta <= 2, (scene, phase, part, point, expected, actual)
            maximum = max(maximum, delta)
            samples += 1
        first_background = (center[0], start - 1) if horizontal else (start - 1, center[1])
        assert browser(*center) != browser(*first_background)
        assert native(*center) != native(*first_background)
    return samples, maximum


def compare():
    boxes = color_samples = color_delta = 0
    bounds_delta = 0.0
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            scene = f"separators-{style}-{mode}"
            browser, native = (
                json.loads((ARTIFACTS / f"{origin}-{scene}.json").read_text(encoding="utf-8"))
                for origin in ("browser", "native")
            )
            assert browser["tab"] == native["tab"] == ["override", "authored", "after"]
            assert browser["activations"] == native["activations"] == 2
            assert set(browser["phases"]) == set(native["phases"]) == set(PHASES)
            for phase in PHASES:
                expected, actual = (result["phases"][phase] for result in (browser, native))
                assert actual["live"] == {k: expected["live"][k] for k in ("axis", "role")}
                assert set(actual["layout"]) == set(PARTS)
                for part in PARTS:
                    want, got = expected["layout"][part], actual["layout"][part]
                    delta = max(abs(a - b) for a, b in zip(want, got))
                    assert delta <= 0.03, (scene, phase, part, want, got)
                    boxes += 1
                    bounds_delta = max(bounds_delta, delta)
                if phase in ("initial", "vertical"):
                    samples, maximum = pixels(scene, phase, expected["layout"])
                    color_samples += samples
                    color_delta = max(color_delta, maximum)
    print(f"{boxes} layout boxes (max {bounds_delta:.6f}px), "
          f"{color_samples} rule/background samples (max RGB delta {color_delta}), "
          "tab order and activation match")


if __name__ == "__main__":
    compare()
