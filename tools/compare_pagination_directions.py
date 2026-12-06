from math import ceil, floor
from pathlib import Path
import json

from png_pixels import read_png


ROOT = Path(__file__).resolve().parents[1]


def points_right(pixel, box):
    # The tip sits at the middle of the icon. Both ends are four logical
    # pixels away vertically in the source SVG.
    left, top, width, height = box
    left += 24
    top += 24
    x0, y0 = ceil(left), ceil(top)
    background = pixel(x0, y0)
    tip = []
    ends = []
    for y in range(y0, floor(top + height)):
        offset = abs(y + 0.5 - (top + height / 2))
        if offset <= 1.6:
            region = tip
        elif 2.75 <= offset <= 4.8:
            region = ends
        else:
            continue
        for x in range(x0, floor(left + width)):
            strength = sum(abs(channel - base) for channel, base in zip(pixel(x, y), background))
            if strength >= 42:
                region.append((x, strength))

    def center(region):
        assert region, box
        return sum(x * strength for x, strength in region) / sum(strength for _, strength in region)

    delta = center(tip) - center(ends)
    assert abs(delta) > 0.7, (box, delta)
    return delta > 0


def ellipsis_dots(pixel, box, expected):
    left, top, width, height = box
    center_y = top + height / 2
    errors = []
    # Lucide's three dot centers lie at x=5,12,19 in its 24-unit viewBox.
    for source_x in (5, 12, 19):
        center_x = left + source_x * width / 24
        colors = {
            pixel(x, y)
            for x in range(floor(center_x) - 1, ceil(center_x) + 1)
            for y in range(floor(center_y) - 1, ceil(center_y) + 1)
        }
        errors.append(min(max(abs(a - b) for a, b in zip(color, expected)) for color in colors))
    return errors


def check_ellipsis(profile):
    if not profile["colorStates"]:
        return 0
    prefix = f"pagination-ellipsis-{profile['style']}-{profile['palette']}"
    native = json.loads((ROOT / "artifacts" / f"native-{prefix}.json").read_text())
    compared = 0
    for source, target in zip(profile["colorStates"], native, strict=True):
        phase = source["phase"]
        assert target["phase"] == phase
        for producer, state in (("browser", source), ("native", target)):
            path = ROOT / "artifacts" / f"{producer}-{prefix}-{phase}.png"
            dimensions, pixel = read_png(path)
            assert dimensions == (profile["width"], 140), (path, dimensions)
            errors = ellipsis_dots(pixel, state["box"], source["rgb"])
            # Fractional positions can leave the native center dot slightly antialiased.
            assert max(errors) <= 5, (producer, prefix, phase, source["rgb"], errors)
            compared += len(errors)
    return compared


def main():
    reference = json.loads((ROOT / "tests/fixtures/pagination-directions-browser.json").read_text())
    compared = 0
    ellipsis = 0
    for profile in reference["profiles"]:
        key = "-".join(str(profile[field]) for field in ("style", "palette", "recipe", "width"))
        state = next(state for state in profile["states"] if state["phase"] == "inherited")
        for producer in ("browser", "native"):
            path = ROOT / "artifacts" / f"{producer}-pagination-directions-{key}.png"
            dimensions, pixel = read_png(path)
            assert dimensions == (profile["width"], 140), (path, dimensions)
            for name, base_direction in (("previous", False), ("next", True)):
                item = state["parts"][name]
                expected = base_direction != (item["rotation"] == "180deg")
                result = points_right(pixel, item["icon"])
                assert result == expected, (producer, key, name, result, expected)
                compared += 1
        ellipsis += check_ellipsis(profile)
        print(f"{key}: both painted chevrons match")
    print(f"{compared} painted chevrons and {ellipsis} ellipsis dots verified across both engines")


if __name__ == "__main__":
    main()
