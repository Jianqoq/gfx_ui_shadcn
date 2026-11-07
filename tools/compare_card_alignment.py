"""Actual native retained Card alignment against the pinned official browser components."""
import argparse
import hashlib
import json
import math
from pathlib import Path
from png_pixels import read_png

repo = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("directory", nargs="?", type=Path, default=repo / "artifacts")
parser.add_argument("--output", type=Path)
args = parser.parse_args()
source_path = repo / "tests/fixtures/card-alignment-browser.json"
source = json.loads(source_path.read_text(encoding="utf-8"))
manifest = json.loads((repo / "upstream/manifest.json").read_text(encoding="utf-8"))
assert source["commit"] == manifest["commit"]
for filename, digest in source["sources"].items():
    assert hashlib.sha256((repo / filename).read_bytes()).hexdigest() == digest

def delta(a, b):
    return max(abs(a[key] - value) for key, value in b.items())

def ink_bounds(pixels, box):
    left, top = round(box["x"]), round(box["y"])
    right, bottom = math.floor(box["x"] + box["width"]), math.floor(box["y"] + box["height"])
    background = pixels(left + 1, top)
    columns = [x for x in range(left, right) if any(
        max(abs(a - b) for a, b in zip(pixels(x, y), background, strict=True)) > 35
        for y in range(top, bottom)
    )]
    assert columns, box
    return columns[0], columns[-1] + 1

def alignment_error(align, ink, box):
    left, right = ink
    if align == "center":
        return abs((left + right) / 2 - box["x"] - box["width"] / 2)
    if align == "right":
        return abs(right - box["x"] - box["width"])
    assert align == "left"
    return abs(left - box["x"])

phases = boxes = ink_pairs = 0
max_box_delta = max_ink_alignment_error = max_ink_position_delta = 0.0
for expected in source["reports"]:
    style, mode = expected["style"], expected["mode"]
    actual = json.loads((args.directory / f"native-card-alignment-{style}-{mode}.json").read_text(encoding="utf-8"))
    assert (actual["style"], actual["mode"], actual["capture_completed"]) == (style, mode, True)
    for phase, oracle in zip(actual["phases"], expected["phases"], strict=True):
        name = phase["phase"]
        assert name == oracle["phase"]
        context = (style, mode, name)
        native_size, native_pixels = read_png(args.directory / f"native-card-alignment-{style}-{mode}-{name}.png")
        browser_size, browser_pixels = read_png(args.directory / f"browser-card-alignment-{style}-{mode}-{name}.png")
        assert native_size == browser_size == (480, 380)
        actual_boxes = {row["id"]: row["box"] for row in phase["boxes"]}
        for item in oracle["boxes"]:
            error = delta(actual_boxes[item["id"]], item["box"])
            assert error < 0.03, (context, item["id"], error)
            max_box_delta = max(max_box_delta, error)
            boxes += 1
        native_rows = {row["part"]: row for row in phase["rows"]}
        for row in oracle["rows"]:
            native = native_rows[row["part"]]
            assert (native["align"], native["font_size"]) == (row["align"], row["font_size"]), (context, native, row)
            error = delta(native["box"], row["box"])
            assert error < 0.03, (context, row["part"], error)
            max_box_delta = max(max_box_delta, error)
            native_ink, browser_ink = ink_bounds(native_pixels, native["box"]), ink_bounds(browser_pixels, row["box"])
            for sample, ink in ((native, native_ink), (row, browser_ink)):
                # Glyph bearings/raster coverage can differ; do not call their ink a CSS line box.
                error = alignment_error(sample["align"], ink, sample["box"])
                assert error <= 2.0, (context, row["part"], sample["align"], ink, sample["box"], error)
                max_ink_alignment_error = max(max_ink_alignment_error, error)
            max_ink_position_delta = max(max_ink_position_delta,
                max(abs(a-b) for a,b in zip(native_ink, browser_ink, strict=True)))
            ink_pairs += 1
        phases += 1
report = {
    "profiles": len(source["reports"]), "retained_phases": phases,
    "part_boxes": boxes, "actual_ink_pairs": ink_pairs,
    "max_box_delta": max_box_delta, "max_ink_alignment_error": max_ink_alignment_error,
    "max_ink_position_delta": max_ink_position_delta,
    "reference_sha256": hashlib.sha256(source_path.read_bytes()).hexdigest(),
    "scope": "Physical Left/Center/Right inheritance, live default restoration, actual font size, screenshot ink placement and retained Card identity.",
    "not_claimed": "Glyph raster equivalence, exact optical font widths or other unfinished Card fidelity gates.",
}
assert (phases, boxes, ink_pairs) == (24, 144, 96), report
output = args.output or args.directory / "card-alignment-comparison.json"
output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
print(json.dumps(report, indent=2))
