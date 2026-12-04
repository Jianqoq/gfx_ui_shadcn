"""Compare actual retained outlines with pinned browser paint, without claiming raster parity.

The normal gate checks source identity, paragraph/font verticals, native activation and reveal.
The strict gate also requires horizontal font bounds and contour coverage within one logical px rounded out to device pixels.
The report tracks font bounds and outline coverage independently.
Native authored scales exercise vector paint, not monitor-DPI or font-cache transitions.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont, ImageStat

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--strict-geometry", action="store_true")
args = parser.parse_args()
source_hash = hashlib.sha256((ROOT / "tests/fixtures/inline-description-cases.json").read_bytes()).hexdigest()
oracle = json.loads((ROOT / "tests/fixtures/inline-outlines-browser.json").read_text(encoding="utf-8"))
assert oracle["case_sha256"] == source_hash
capture = ROOT / "artifacts/browser-inline-outlines.json"
browser_version = oracle["browser"]
if capture.is_file():
    latest = json.loads(capture.read_bytes())
    assert latest["case_sha256"] == oracle["case_sha256"] and latest["reports"] == oracle["reports"]
    browser_version = latest["browser"]
rows = []
strict_failures = []
frames = {}
choices = [("light", "source"), ("light", "expanded"), ("dark", "source"), ("dark", "expanded")]
max_font_delta = 0.0
font_bounds_failures = 0
contour_coverage_failures = 0


def union_box(fragments):
    x = min(f["x"] for f in fragments)
    y = min(f["y"] for f in fragments)
    return {"x": x, "y": y,
            "width": max(f["x"] + f["width"] for f in fragments) - x,
            "height": max(f["y"] + f["height"] for f in fragments) - y}


def ink(image, background):
    channels = ImageChops.difference(image, background).split()
    return ImageChops.lighter(ImageChops.lighter(channels[0], channels[1]), channels[2]).point(lambda v: 255 if v > 8 else 0)


for scene in oracle["reports"]:
    style, mode, name, viewport, scale = (scene[k] for k in ("style", "mode", "name", "viewport", "scale"))
    key = f"{style}-{mode}-{name}-{viewport}-scale{scale}"
    prefix = ROOT / f"artifacts/native-item-outline-{key}"
    native = json.loads(Path(str(prefix) + ".json").read_text(encoding="utf-8"))
    assert native["case_sha256"] == source_hash and native["all_assertions_completed"], key
    assert native["authored_scale"] == scale and native["keyboard_activation"], key
    initial = scene["phases"][0]["state"]
    assert all(abs(native["box"][k] / scale - v) < .03 for k, v in initial["box"].items()), key
    assert len(native["focus_phases"]) == len(scene["phases"]) - 1, key
    for phase_index, phase in enumerate(scene["phases"]):
        op, expected = phase["op"], phase["state"]
        found = native if phase_index == 0 else native["focus_phases"][phase_index - 1]
        links = found["anchors"]
        assert len(links) == len(expected["links"]), key
        deltas = []
        for link, reference in zip(links, expected["links"]):
            box = union_box(reference["fragments"])
            delta = {k: link["box"][k] / scale - v for k, v in box.items()}
            assert link["href"] == reference["href"] and all(abs(delta[k]) < .03 for k in ("y", "height")), (key, op, delta)
            deltas.append(delta)
        if phase_index:
            assert found["op"] == op and abs(found["scroll"] / scale - expected["scroll"]) < .03, (key, op)
            assert found["focused_href"] == expected["links"][phase_index - 1]["href"], (key, op)
        actual_file = Path(str(prefix) + ("" if phase_index == 0 else "-" + op) + ".png")
        actual = Image.open(actual_file).convert("RGB")
        browser = Image.open(ROOT / phase["frame"]).convert("RGB")
        box = expected["box"]
        crop = (math.floor(box["x"] * scale), math.floor(box["y"] * scale),
                math.ceil((box["x"] + box["width"]) * scale), math.ceil((box["y"] + box["height"]) * scale))
        a, b = actual.crop(crop), browser.crop(crop)
        bg = Image.new("RGB", a.size, (255, 255, 255) if mode == "light" else (10, 10, 10))
        ma, mb = ink(a, bg), ink(b, bg)
        union = ImageChops.lighter(ma, mb)
        difference = ImageChops.difference(a, b)
        radius = math.ceil(scale)
        near_a, near_b = ma.filter(ImageFilter.MaxFilter(2 * radius + 1)), mb.filter(ImageFilter.MaxFilter(2 * radius + 1))
        missing = ImageChops.lighter(ImageChops.subtract(ma, near_b), ImageChops.subtract(mb, near_a))
        unmatched = sum(v > 0 for v in missing.getdata())
        interior = missing.crop((1, 1, missing.width - 1, missing.height - 1)) if min(missing.size) > 2 else Image.new("L", (1, 1))
        interior_unmatched = sum(v > 0 for v in interior.getdata())
        mean = sum(ImageStat.Stat(difference).mean) / 3
        ink_mean = sum(ImageStat.Stat(difference, union).mean) / 3 if union.getbbox() else 0
        if phase_index == 0:
            assert ma.getbbox() is None and mb.getbbox() is None, (key, "outline-only initial paint must be empty")
        phase_font_delta = max((abs(v) for delta in deltas for v in delta.values()), default=0.0)
        max_font_delta = max(max_font_delta, phase_font_delta)
        font_bounds_failures += phase_font_delta >= .03
        contour_coverage_failures += interior_unmatched > 0
        if interior_unmatched or phase_font_delta >= .03:
            strict_failures.append({"scene": key, "op": op, "font_deltas": deltas, "interior_unmatched_pixels": interior_unmatched})
        rows.append({"scene": key, "op": op, "font_deltas": deltas, "mean_rgb_delta": mean,
                     "ink_mean_rgb_delta": ink_mean, "unmatched_beyond_one_logical_px": unmatched,
                     "interior_unmatched_pixels": interior_unmatched})
        if style == "nova" and name == "wrapped-link" and scale == 1 and op == "tab0" and (mode, viewport) in choices:
            frames[(mode, viewport)] = (actual, browser)

font = ImageFont.truetype(str(ROOT / "assets/Inter.ttf"), 13)
contact = Image.new("RGB", (680, 40 + 140 * len(choices)), "#f5f6f8")
draw = ImageDraw.Draw(contact)
draw.text((15, 10), "Current native outline", fill="#17212b", font=font)
draw.text((355, 10), "Pinned official browser", fill="#17212b", font=font)
for index, (mode, viewport) in enumerate(choices):
    actual, browser = frames[(mode, viewport)]
    y = 40 + index * 140
    draw.text((15, y), f"{mode} / {viewport}", fill="#526070", font=font)
    for column, frame in enumerate((actual, browser)):
        contact.paste(frame.crop((12, 16, 332, 126)), (15 + 340 * column, y + 22))
contact.save(ROOT / "artifacts/item-inline-outline-comparison.png")
report = {"browser": browser_version, "geometry_reference_browser": oracle["browser"], "case_sha256": source_hash,
          "scope": "actual source/expanded/fractional viewport paint, authored native 1/1.25/2 scale vs browser device scale",
          "monitor_dpi_verified": False, "full_component_parity": False,
          "scenes": len(oracle["reports"]), "states": rows, "strict_geometry_failures": strict_failures,
          "max_font_box_delta": max_font_delta, "font_bounds_failures": font_bounds_failures,
          "contour_coverage_failures": contour_coverage_failures,
          "remaining": ["subpixel layout fitting and fractional clip-edge antialiasing", "full raster and monitor-DPI conformance"]}
(ROOT / "artifacts/inline-outline-comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
print(f"{len(oracle['reports'])} actual native outline scenes / {len(rows)} states: source, paragraph/font verticals, activation and focus reveal passed")
print(f"Maximum font-box delta: {max_font_delta:.6f}px across all states")
print(f"Strict geometry: {font_bounds_failures} font-box failures, "
      f"{contour_coverage_failures} contour-coverage failures, {len(strict_failures)} affected states")
print("Worst outline-ink mean RGB delta:", max(r["ink_mean_rgb_delta"] for r in rows))
if args.strict_geometry and strict_failures:
    raise SystemExit("Strict geometry failed; see artifacts/inline-outline-comparison.json")
