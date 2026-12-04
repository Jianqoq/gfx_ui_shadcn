"""Compare native Label geometry and ink to unmodified Chromium."""
import argparse
import json
import math
from pathlib import Path
from PIL import Image

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("artifacts", nargs="?", type=Path, default=Path("artifacts"))
args = parser.parse_args()
root = args.artifacts
profiles = [(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")]
leaves = {"scalar-text", "custom-a", "custom-b", "field-a", "field-b", "alternate-text", "late"}
fixture = json.loads((Path(__file__).resolve().parents[1] /
                      "tests/fixtures/label-typography-browser.json").read_text())
source_reports = {(r["style"], r["mode"], r["optical"]): r for r in fixture["reports"]}
assert len(source_reports) == 8
maximum = 0.0
checked = 0
ink_checks = 0
control_gap = 0.0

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
    for expected, control, actual in zip(default["phases"], source["phases"], native["phases"], strict=True):
        phase = expected["phase"]
        assert phase == control["phase"] == actual["phase"]
        browser_nodes = {node["id"]: node for node in expected["nodes"]}
        control_nodes = {node["id"]: node for node in control["nodes"]}
        native_nodes = {node["id"]: node for node in actual["nodes"]}
        assert browser_nodes.keys() == control_nodes.keys() == native_nodes.keys(), (style, mode, phase)
        for name, browser_box in browser_nodes.items():
            native_box, control_box = native_nodes[name], control_nodes[name]
            for axis in ("x", "y", "width", "height"):
                delta = abs(browser_box[axis] - native_box[axis])
                # Chromium quantizes each advance to 1/64px. Retain two units
                # for placement and allow a third for the accumulated run width.
                tolerance = 3 / 64 if axis == "width" else 2 / 64
                assert delta <= tolerance, (style, mode, phase, name, axis, browser_box[axis], native_box[axis])
                maximum = max(maximum, delta)
                control_gap = max(control_gap, abs(control_box[axis] - native_box[axis]))
            checked += 1
            if name in leaves:
                for renderer, suffix, box in (("browser", "", browser_box),
                                               ("browser", "-no-optical", control_box),
                                               ("native", "", native_box)):
                    distance = ink_distance(
                        root / f"{renderer}-label-typography-{style}-{mode}-{phase}{suffix}.png",
                        box, browser_box["rgb"],
                    )
                    assert distance <= 8, (renderer, style, mode, phase, name, browser_box["rgb"], distance)
                    ink_checks += 1
report = {
    "default_boxes": checked, "default_maximum_delta": maximum, "ink_checks": ink_checks,
    "optical_none_control_maximum_delta": control_gap,
}
(root / "label-typography-comparison.json").write_text(json.dumps(report, indent=2) + "\n")
print(f"{checked} unmodified browser boxes, maximum delta {maximum:.8f}px; {ink_checks} ink checks.")
print(f"Explicit optical-none control separation: {control_gap:.8f}px.")
