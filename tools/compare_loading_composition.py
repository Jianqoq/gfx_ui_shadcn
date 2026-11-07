"""Compare the pinned loading samples, including true alpha composition across host aliases."""
import json
import math
from pathlib import Path

from png_pixels import read_png

ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts"
FRAMES = (0, 500, 1000, 1500)
INK = (37, 94, 195)
RECOLOR = (234, 87, 56)


def frame(origin, scene, phase):
    size, pixel = read_png(ARTIFACTS / f"{origin}-{scene}-{phase}.png")
    assert size == (360, 220), (origin, scene, phase, size)
    return pixel


def center(box):
    x, y, w, h = box
    return x + w / 2, y + h / 2


def colors(browser, native, boxes, name):
    x, y, w, h = boxes["skeleton"]
    sx, sy, _, _ = boxes["swatch"]
    ox, oy, _, _ = boxes["overlap"]
    fx, fy, _, fh = boxes["spill"]
    points = [
        (x + 1, y + 1), (x + 5, y + 4), (x + w / 2, y + 4),
        (sx + 6, sy + 12), (ox + 3, oy + 8), (ox + 15, oy + 8),
        (fx + 2, fy + fh / 2), (x + w + 4, fy + fh / 2),
        (x + w + 22, y + h / 2),
    ]
    maximum = 0
    for point in points:
        point = tuple(map(int, point))
        want, got = browser(*point), native(*point)
        delta = max(abs(a - b) for a, b in zip(want, got))
        assert delta <= 2, (name, point, want, got)
        maximum = max(maximum, delta)
    return len(points), maximum


def spinner_ink(pixel, center_x, center_y, ink):
    # Recover foreground coverage from the observed color on the solid background.
    # The spinner viewport is 10px wide, so its inscribed vector fits left of the fixed sibling.
    cx, cy = int(center_x), int(center_y)
    background = pixel(cx - 8, cy)
    basis = tuple(v - b for v, b in zip(ink, background))
    norm = sum(v * v for v in basis)
    mass = mx = my = 0.0
    for y in range(cy - 6, cy + 6):
        for x in range(cx - 6, cx + 5):
            sample = tuple(v - b for v, b in zip(pixel(x, y), background))
            alpha = sum(a * b for a, b in zip(sample, basis)) / norm
            assert -0.02 <= alpha <= 1.02
            assert max(abs(a - alpha * b) for a, b in zip(sample, basis)) <= 3
            mass += alpha
            mx += alpha * x
            my += alpha * y
    assert mass > 0.0, "the spinner did not paint"
    return mass, (mx / mass, my / mass)


def compare():
    bounds = samples = color_delta = 0
    geometry_delta = ink_shift = coverage_delta = outline_delta = 0.0
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            scene = f"loading-composition-{style}-{mode}"
            browser, native = (
                json.loads((ARTIFACTS / f"{origin}-{scene}.json").read_text(encoding="utf-8"))
                for origin in ("browser", "native")
            )
            assert tuple(f["pulse"] for f in browser) == tuple(f["pulse"] for f in native) == FRAMES
            for expected, actual in zip(browser, native):
                assert expected["spin"] == actual["spin"]
                phase = expected["pulse"]
                assert set(expected["boxes"]) == set(actual["boxes"])
                for part, want in expected["boxes"].items():
                    got = actual["boxes"][part]
                    delta = max(abs(a - b) for a, b in zip(want, got))
                    assert delta <= 0.03, (scene, phase, part, want, got)
                    geometry_delta = max(geometry_delta, delta)
                    bounds += 1
                original, rendered = (frame(origin, scene, phase) for origin in ("browser", "native"))
                count, maximum = colors(original, rendered, expected["boxes"], (scene, phase))
                samples += count
                color_delta = max(color_delta, maximum)
            # The pinned Loader2 path covers 288° at radius 9 with a 2-unit stroke and
            # two semicircular caps. Raster edge differences may change individual pixels.
            # The summed native coverage must preserve the SVG's actual stroke area.
            width, height = browser[0]["boxes"]["spinner"][2:]
            expected_ink = (math.radians(288) * 9 * 2 + math.pi) * (min(width, height) / 24) ** 2
            for phase, ink in [(p, INK) for p in FRAMES] + [("recolor", RECOLOR)]:
                boxes = browser[FRAMES.index(phase)]["boxes"] if phase != "recolor" else browser[-1]["boxes"]
                cx, cy = center(boxes["spinner"])
                (before, browser_center), (after, native_center) = (
                    spinner_ink(frame(origin, scene, phase), cx, cy, ink)
                    for origin in ("browser", "native")
                )
                shift = math.dist(browser_center, native_center)
                assert shift <= 0.25, (scene, phase, browser_center, native_center)
                error = abs(after - expected_ink) / expected_ink
                assert error <= 0.02, (scene, phase, f"native ink {after:.3f} vs SVG area {expected_ink:.3f}")
                ink_shift = max(ink_shift, shift)
                outline_delta = max(outline_delta, error)
                coverage_delta = max(coverage_delta, abs(before - after) / before)
    print(f"{bounds} boxes (max {geometry_delta:.6f}px), {samples} opacity samples (max RGB delta "
          f"{color_delta}), Spinner ink centroid max {ink_shift:.3f}px, coverage delta "
          f"{coverage_delta:.1%} vs Chromium and {outline_delta:.1%} vs SVG geometry")


if __name__ == "__main__":
    compare()
