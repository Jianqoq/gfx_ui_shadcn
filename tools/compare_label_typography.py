"""Compare source/native boxes and ink; preserve the default optical-axis fidelity gate."""
import argparse
import json
import math
from pathlib import Path
from PIL import Image

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("artifacts", nargs="?", type=Path, default=Path("artifacts"))
parser.add_argument("--matched-optical", action="store_true",
                    help="verify the separate optical-none control and report every default mismatch")
args = parser.parse_args()
root = args.artifacts
profiles = [(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")]
leaves = {"scalar-text", "custom-a", "custom-b", "field-a", "field-b", "alternate-text", "late"}
# Chromium quantizes each sibling advance to 1/64px. This comparison permits two
# accumulated layout units, while native layout remains fractional on official Taffy.
box_tolerance = 2 / 64
fixture = json.loads((Path(__file__).resolve().parents[1] /
                      "tests/fixtures/label-typography-browser.json").read_text())
source_reports = {(r["style"], r["mode"], r["optical"]): r for r in fixture["reports"]}
assert len(source_reports) == 8
maximum = 0.0
checked = 0
ink_checks = 0
unmatched = []

def ink_distance(path, bounds, expected):
    image = Image.open(path).convert("RGB")
    x0 = max(0, math.floor(bounds["x"]) - 1)
    y0 = max(0, math.floor(bounds["y"]) - 1)
    x1 = min(image.width, math.ceil(bounds["x"] + bounds["width"]) + 1)
    y1 = min(image.height, math.ceil(bounds["y"] + bounds["height"]) + 1)
    return min(max(abs(pixel[i] - expected[i]) for i in range(3))
               for pixel in image.crop((x0, y0, x1, y1)).get_flattened_data())

for style, mode in profiles:
    default = source_reports[(style, mode, "auto")]
    source = source_reports[(style, mode, "none")]
    native = json.loads((root / f"native-label-typography-{style}-{mode}.json").read_text())
    assert default["optical"] == "auto" and source["optical"] == "none"
    assert [p["phase"] for p in source["phases"]] == [p["phase"] for p in native["phases"]]
    for raw, expected, actual in zip(default["phases"], source["phases"], native["phases"]):
        phase = expected["phase"]
        original = {node["id"]: node for node in raw["nodes"]}
        src = {node["id"]: node for node in expected["nodes"]}
        dst = {node["id"]: node for node in actual["nodes"]}
        assert original.keys() == src.keys() == dst.keys(), (style, mode, phase)
        for name, source_box in src.items():
            native_box = dst[name]
            for axis in ("x", "y", "width", "height"):
                delta = abs(source_box[axis] - native_box[axis])
                maximum = max(maximum, delta)
                assert delta <= box_tolerance, (style, mode, phase, name, axis, source_box[axis], native_box[axis])
                default_delta = abs(original[name][axis] - native_box[axis])
                if default_delta > box_tolerance:
                    unmatched.append({"style": style, "mode": mode, "phase": phase, "id": name,
                                      "axis": axis, "browser": original[name][axis],
                                      "controlled": source_box[axis], "native": native_box[axis]})
            checked += 1
            if name in leaves:
                for renderer, suffix, box in (("browser", "", original[name]),
                                               ("browser", "-no-optical", source_box),
                                               ("native", "", native_box)):
                    distance = ink_distance(root / f"{renderer}-label-typography-{style}-{mode}-{phase}{suffix}.png",
                                            box, source_box["rgb"])
                    # Verify actual hue without requiring identical glyph edge coverage.
                    assert distance <= 8, (renderer, style, mode, phase, name, source_box["rgb"], distance)
                    ink_checks += 1
report = {"matched_boxes": checked, "matched_maximum_delta": maximum, "ink_checks": ink_checks,
          "unmodified_default_mismatches": unmatched}
(root / "label-typography-comparison.json").write_text(json.dumps(report, indent=2) + "\n")
print(f"Matched optical control: {checked} boxes, maximum delta {maximum:.8f}px; {ink_checks} ink checks.")
print(f"Unmodified browser default: {len(unmatched)} remaining mismatches.")
if unmatched and not args.matched_optical:
    raise AssertionError("Automatic optical sizing remains unmatched; inspect label-typography-comparison.json")
