"""Compare actual native EmptyMedia geometry/ink with the pinned official browser scene."""
import json
import math
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "artifacts"
PHASES = ("idle", "icon", "restored", "swap")


def green(image, box):
    left, top = math.floor(box["x"]), math.floor(box["y"])
    right = math.ceil(box["x"] + box["width"])
    bottom = math.ceil(box["y"] + box["height"])
    return sum(
        all(abs(channel - expected) <= 3 for channel, expected in zip(image.getpixel((x, y))[:3], (16, 136, 88)))
        for y in range(top, bottom)
        for x in range(left, right)
    )


def compare():
    browser = json.loads((ART / "browser-empty-intrinsic.json").read_text(encoding="utf-8-sig"))
    expected_profiles = {(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")}
    assert {(row["style"], row["mode"]) for row in browser} == expected_profiles
    boxes = inks = 0
    max_box = max_ink = 0
    profiles = []
    for reference in browser:
        name = reference["style"] + "-" + reference["mode"]
        native = json.loads((ART / ("native-empty-intrinsic-" + name + ".json")).read_text(encoding="utf-8-sig"))
        assert native["owners_retained"]
        assert [p["phase"] for p in reference["phases"]] == list(PHASES)
        assert [p["phase"] for p in native["phases"]] == list(PHASES)
        states = []
        for expected, actual in zip(reference["phases"], native["phases"]):
            phase = actual["phase"]
            source_rows = {row["id"]: row for row in expected["rows"]}
            rows = {row["id"]: row for row in actual["rows"]}
            assert source_rows.keys() == rows.keys()
            native_image = Image.open(ART / ("native-empty-intrinsic-" + name + "-" + phase + ".png")).convert("RGBA")
            browser_image = Image.open(ART / ("browser-empty-intrinsic-" + name + "-" + phase + ".png")).convert("RGBA")
            assert native_image.size == browser_image.size == (600, 600)
            samples = []
            for identifier, row in rows.items():
                target = source_rows[identifier]
                for axis in ("x", "y", "width", "height"):
                    delta = abs(row["box"][axis] - target["box"][axis])
                    max_box = max(max_box, delta)
                    assert delta < 0.02, (name, phase, identifier, axis, row["box"], target["box"])
                boxes += 1
                if identifier.endswith("-svg"):
                    native_ink = green(native_image, row["box"])
                    browser_ink = green(browser_image, target["box"])
                    assert native_ink == row["green_pixels"]
                    delta = abs(native_ink - browser_ink)
                    max_ink = max(max_ink, delta)
                    assert browser_ink > 0 and delta <= 2, (name, phase, identifier, native_ink, browser_ink)
                    samples.append({"id": identifier, "native_green": native_ink, "browser_green": browser_ink})
                    inks += 1
            states.append({"phase": phase, "ink": samples})
        profiles.append({"style": reference["style"], "mode": reference["mode"], "states": states})
    result = {
        "profiles": profiles, "states": len(profiles) * len(PHASES), "boxes": boxes,
        "svg_ink_pairs": inks, "max_box_delta": max_box, "max_green_pixel_delta": max_ink,
        "font_optical_sizing": "unmodified browser auto; text raster is outside this geometry/solid-ink checkpoint",
        "full_empty_status": "in_progress",
    }
    (ART / "empty-intrinsic-comparison.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({key: value for key, value in result.items() if key != "profiles"}))


if __name__ == "__main__":
    compare()
