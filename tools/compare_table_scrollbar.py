"""Compare Chromium's Windows scrollbar against the native Table viewport."""
import json
from math import floor
from pathlib import Path

from png_pixels import read_png


def pixels_at(path):
    try:
        from PIL import Image
    except ImportError:
        return read_png(path)[1]
    with Image.open(path) as image:
        retained = image.convert("RGB")
    return lambda x, y: retained.getpixel((x, y))


def rail_pixel(clip, value, x, y):
    left = floor(clip["x"] + 0.5)
    bottom = floor(clip["y"] + clip["height"] + 0.5)
    return value(left + x, bottom - 15 + y)


base = Path(__file__).resolve().parent.parent / "artifacts"
reference = json.loads((base / "browser-table-scrollbar.json").read_text(encoding="utf-8"))
tracks = 0
steps = 0
samples = 0
thumb_runs = 0
holds = 0
max_offset = 0.0
max_track_stop = 0.0
for style in ("nova", "vega"):
    native = json.loads((base / f"native-table-scrollbar-{style}.json").read_text(encoding="utf-8"))
    native_idle = pixels_at(base / f"native-table-scrollbar-{style}.png")
    browser_idle = pixels_at(base / f"browser-table-scrollbar-{style}.png")
    for mode in ("light", "dark"):
        expected = reference[style][mode]
        actual = native[mode]
        for run in (expected["hold"], actual["hold"]):
            assert 0 < run["initial"] <= 40, run
            assert 90 < run["paused"] < 360, run
            assert run["released"] - run["paused"] > 50, run
            assert 380 <= run["track_stop"] < 445, run
            assert run["double_step"] == 80, run
        track_delta = abs(expected["hold"]["track_stop"] - actual["hold"]["track_stop"])
        page = floor(expected["boxes"]["controls"]["clip"]["width"] * 0.875)
        assert track_delta <= page * 20.0 / 60.0, (style, mode, track_delta)
        max_track_stop = max(max_track_stop, track_delta)
        holds += 1
        for kind, layout in expected["boxes"].items():
            other = actual["boxes"][kind]
            assert layout["gutter"] == other["gutter"], (style, mode, kind, layout, other)
            for part in ("clip", "table"):
                for key in ("x", "y", "width", "height"):
                    assert abs(layout[part][key] - other[part][key]) <= 0.1, (
                        style, mode, kind, part, key, layout, other
                    )
            tracks += 1
        for witness, step in zip(expected["trace"], actual["trace"], strict=True):
            assert witness["name"] == step["name"], (style, mode, witness, step)
            delta = abs(witness["offset"] - step["offset"])
            assert delta <= 1.0, (style, mode, witness, step)
            max_offset = max(max_offset, delta)
            steps += 1

        native_hover = pixels_at(base / f"native-table-scrollbar-{style}-{mode}-hover.png")
        browser_hover = pixels_at(base / f"browser-table-scrollbar-{style}-{mode}-hover.png")
        for kind, pairs, thumb_start, tint in (
            ("passive", (native_idle, browser_idle), 30, 139),
            ("rtl", (native_idle, browser_idle), 112, 139),
            ("passive", (native_hover, browser_hover), 30, 99),
        ):
            native_clip = actual["boxes"][kind]["clip"]
            browser_clip = expected["boxes"][kind]["clip"]
            center = thumb_start + 14
            native_span = [
                y for y in range(15)
                if rail_pixel(native_clip, pairs[0], center, y) == (tint,) * 3
            ]
            browser_span = [
                y for y in range(15)
                if rail_pixel(browser_clip, pairs[1], center, y) == (tint,) * 3
            ]
            assert len(browser_span) == len(native_span) == 9, (
                style, mode, kind, native_span, browser_span
            )
            assert max(abs(a - b) for a, b in zip(native_span, browser_span, strict=True)) <= 1, (
                style, mode, kind, native_span, browser_span
            )
            thumb_runs += 1
            for x, y, shade in [
                *((x, y, tint) for x in range(thumb_start, thumb_start + 28, 7) for y in (5, 7, 9)),
                *((x, y, 252) for x in (88, 91, 94) for y in (4, 7, 10)),
            ]:
                measured = rail_pixel(actual["boxes"][kind]["clip"], pairs[0], x, y)
                target = rail_pixel(expected["boxes"][kind]["clip"], pairs[1], x, y)
                assert target == (shade,) * 3, (style, mode, kind, x, y, target)
                assert max(abs(a - b) for a, b in zip(measured, target, strict=True)) <= 2, (
                    style, mode, kind, x, y, measured, target
                )
                samples += 1
print(f"Table scrollbar: {tracks} gutter layouts, {steps} pointer/keyboard checks; "
      f"maximum offset delta {max_offset:.6f}px")
print(f"Table scrollbar: {samples} track and thumb pixel samples matched (2 levels/channel tolerance)")
print(f"Table scrollbar: {thumb_runs} centered 9px thumb spans matched within one raster row")
print(f"Table scrollbar: {holds} held endpoint and track sequences matched the browser checkpoints; "
      f"maximum track stopping delta {max_track_stop:.6f}px")
