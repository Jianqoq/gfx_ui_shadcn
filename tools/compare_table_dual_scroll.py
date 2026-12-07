"""Compare the native two-axis Table viewport with Chromium on Windows."""
import json
from math import floor
from pathlib import Path

from png_pixels import read_png


def pixels(path):
    try:
        from PIL import Image
    except ImportError:
        return read_png(path)[1]
    with Image.open(path) as image:
        retained = image.convert("RGB")
    return lambda x, y: retained.getpixel((x, y))


def sample(image, outer, x, y):
    return image(floor(outer["x"] + x + 0.5), floor(outer["y"] + y + 0.5))


def compare():
    base = Path(__file__).resolve().parent.parent / "artifacts"
    browser = json.loads((base / "browser-table-dual-scroll.json").read_text(encoding="utf-8"))
    layouts = steps = samples = 0
    max_geometry = max_offset = 0.0
    for style in ("nova", "vega"):
        native = json.loads((base / f"native-table-dual-scroll-{style}.json").read_text(encoding="utf-8"))
        native_image = pixels(base / f"native-table-dual-scroll-{style}.png")
        browser_image = pixels(base / f"browser-table-dual-scroll-{style}.png")
        for mode in ("light", "dark"):
            assert native[mode].keys() == browser[style][mode].keys()
            for kind, expected in browser[style][mode].items():
                actual = native[mode][kind]
                label = (style, mode, kind)
                for part in ("outer", "grid"):
                    for key in ("width", "height", "x", "y"):
                        delta = abs(actual[part][key] - expected[part][key])
                        assert delta <= 0.1, (label, part, key, actual[part], expected[part])
                        max_geometry = max(max_geometry, delta)
                for part, tolerance in (("client", 0.1), ("range", 0.5)):
                    delta = max(abs(a - b) for a, b in zip(actual[part], expected[part], strict=True))
                    assert delta <= tolerance, (label, part, actual[part], expected[part])
                layouts += 1

                assert actual["trace"].keys() == expected["trace"].keys(), label
                for name, witness in expected["trace"].items():
                    step = actual["trace"][name]
                    assert witness["focused"] and step["focused"], (label, name, witness, step)
                    delta = max(abs(a - b) for a, b in zip(step["offset"], witness["offset"], strict=True))
                    assert delta <= 1.0, (label, name, witness, step)
                    max_offset = max(max_offset, delta)
                    steps += 1

                if not kind.startswith("dual"):
                    continue
                rail_left = 0 if kind == "dual-rtl" else expected["client"][0]
                assert expected["clientLeft"] == (15 if kind == "dual-rtl" else 0), label
                for x, y, shade in [
                    *((rail_left + x, y, 139) for x in (4, 7, 10) for y in (23, 24, 25)),
                    *((rail_left + x, y, 252) for x in (4, 7, 10) for y in (42, 45, 48)),
                    *((rail_left + x, expected["client"][1] + y, 252)
                      for x in (4, 7, 10) for y in (4, 7, 10)),
                ]:
                    target = sample(browser_image, expected["outer"], x, y)
                    measured = sample(native_image, actual["outer"], x, y)
                    assert target == (shade,) * 3, (label, x, y, target)
                    assert max(abs(a - b) for a, b in zip(measured, target, strict=True)) <= 2, (
                        label, x, y, measured, target
                    )
                    samples += 1
    print(f"Table dual scroll: {layouts} layouts ({max_geometry:.4f}px maximum geometry delta), "
          f"{steps} input checks ({max_offset:.4f}px maximum offset delta), {samples} chrome samples")


if __name__ == "__main__":
    compare()
