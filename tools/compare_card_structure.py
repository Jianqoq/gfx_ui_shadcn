"""Compare Card's live native parts against the pinned Chromium structure scenes."""
import json
from pathlib import Path

from png_pixels import read_png

ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts"
PHASES = ("initial", "expanded", "hidden", "restored")


def load(scene, origin):
    return json.loads((ARTIFACTS / f"{origin}-{scene}.json").read_text(encoding="utf-8"))


def compare_paint(scene, phase, boxes):
    size, source = read_png(ARTIFACTS / f"browser-{scene}-{phase}.png")
    native_size, native = read_png(ARTIFACTS / f"native-{scene}-{phase}.png")
    assert size == native_size == (420, 400)
    x, y, w, _ = boxes["card"]
    center = int(x + w / 2)
    content_y = int(boxes["content"][1] + 4)
    points = [(center, int(y) - 1), (center, int(y) + 4),
              (int(x) + 4, content_y), (int(x + w) - 5, content_y)]
    if boxes["footer"] is not None:
        footer_y = int(boxes["footer"][1] + 3)
        points.extend([(center, footer_y), (int(x + w) - 10, footer_y)])
    maximum = 0
    for point in points:
        expected, actual = source(*point), native(*point)
        delta = max(abs(a - b) for a, b in zip(expected, actual))
        assert delta <= 2, (scene, phase, point, expected, actual)
        maximum = max(maximum, delta)
    return len(points), maximum


def compare():
    count = samples = color_delta = optical_cells = 0
    matched_maximum = default_maximum = 0.0
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            scene = f"card-structure-{style}-{mode}"
            browser, native = (load(scene, origin) for origin in ("browser", "native"))
            isolated = load(f"{scene}-optical-none", "browser")
            for report in (browser, native, isolated):
                assert report["activations"] == 2
                assert set(report["phases"]) == set(PHASES)
            for phase in PHASES:
                expected, actual, matched = (
                    report["phases"][phase] for report in (browser, native, isolated)
                )
                assert actual["padding"] == expected["padding"] == matched["padding"]
                assert actual["layout"].keys() == expected["layout"].keys() == matched["layout"].keys()
                for part, want in expected["layout"].items():
                    got, optical_none = actual["layout"][part], matched["layout"][part]
                    if want is None:
                        assert got is None and optical_none is None, (scene, phase, part)
                        continue
                    assert got is not None and optical_none is not None, (scene, phase, part)
                    default = [abs(a - b) for a, b in zip(want, got)]
                    isolated_delta = max(abs(a - b) for a, b in zip(optical_none, got))
                    assert isolated_delta < 0.03, (scene, phase, part, optical_none, got)
                    if phase in ("initial", "restored") and part in ("title", "description"):
                        # The implicit auto tracks share extra space. Changing only the title's
                        # Inter advance moves this track by half of the measured advance change.
                        advance_change = matched["titleAdvance"] - expected["titleAdvance"]
                        assert advance_change > 1.0, (scene, phase, advance_change)
                        assert abs(optical_none[2] - want[2] - advance_change / 2) < 0.03
                        assert max(default[0], default[1], default[3]) < 0.03
                        optical_cells += 1
                    else:
                        assert max(default) < 0.03, (scene, phase, part, want, got)
                    default_maximum = max(default_maximum, max(default))
                    matched_maximum = max(matched_maximum, isolated_delta)
                    count += 1
                if phase in ("initial", "expanded"):
                    measured, delta = compare_paint(scene, phase, expected["layout"])
                    samples += measured
                    color_delta = max(color_delta, delta)
    print(f"{count} live Card boxes, {samples} structural paint samples "
          f"(max RGB delta {color_delta}), retained controls and activation match")
    print(f"Default optical sizing: max {default_maximum:.6f}px across {optical_cells} affected cells")
    print(f"Matched optical-none layout: max {matched_maximum:.6f}px")


if __name__ == "__main__":
    compare()
