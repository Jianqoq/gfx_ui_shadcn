"""Compare actual native mixed-script Label scene boxes and visible ink with Chromium."""
import argparse
import hashlib
import json
import math
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/fixtures/label-bidi-browser.json"


def ink_bounds(image, box):
    x, y, width, height = box
    left, top = max(0, math.floor(x) - 3), max(0, math.floor(y) - 3)
    right = min(image.width, math.ceil(x + width) + 3)
    bottom = min(image.height, math.ceil(y + height) + 3)
    background = image.getpixel((0, 0))
    ink = []
    for py in range(top, bottom):
        for px in range(left, right):
            pixel = image.getpixel((px, py))
            if max(abs(channel - bg) for channel, bg in zip(pixel, background, strict=True)) > 24:
                ink.append((px, py))
    if not ink:
        raise ValueError(f"Missing painted Label caption in {box}")
    xs, ys = zip(*ink, strict=True)
    return [min(xs), min(ys), max(xs) + 1, max(ys) + 1]


def maximum_difference(first, second):
    return max(abs(a - b) for a, b in zip(first, second, strict=True))


def compare(directory):
    source = json.loads(FIXTURE.read_text(encoding="utf-8"))
    manifest = json.loads((ROOT / "upstream/manifest.json").read_text(encoding="utf-8"))
    if source["commit"] != manifest["commit"]:
        raise ValueError("Browser text fixture uses another upstream revision")
    for file, expected in source["sources"].items():
        if hashlib.sha256((ROOT / file).read_bytes()).hexdigest() != expected:
            raise ValueError(f"Browser text fixture source changed: {file}")
    reference = hashlib.sha256(FIXTURE.read_bytes()).hexdigest()
    expected_profiles = {(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")}
    profiles = {(report["style"], report["mode"]) for report in source["reports"]}
    if len(source["reports"]) != 4 or profiles != expected_profiles:
        raise ValueError("Browser text profiles are incomplete")
    cases, differences = [], []
    for browser in source["reports"]:
        style, mode = browser["style"], browser["mode"]
        stem = f"label-bidi-{style}-{mode}"
        native = json.loads((directory / f"native-{stem}.json").read_text(encoding="utf-8"))
        if (native["style"], native["mode"], native["reference_sha256"]) != (style, mode, reference):
            raise ValueError(f"Stale native text raster: {stem}")
        images = [Image.open(directory / f"{origin}-{stem}.png").convert("RGB")
                  for origin in ("native", "browser")]
        if any(image.size != (504, 176) for image in images):
            raise ValueError(f"Unexpected raster dimensions: {stem}")
        if len(browser["cases"]) != 8 or [case["id"] for case in browser["cases"]] != [
            case["id"] for case in native["cases"]
        ]:
            raise ValueError(f"Text raster cases are incomplete: {stem}")
        for left, right in zip(native["cases"], browser["cases"], strict=True):
            boxes = [left["box"], right["box"]]
            ink = [ink_bounds(image, box) for image, box in zip(images, boxes, strict=True)]
            box_delta = maximum_difference(*boxes)
            ink_delta = maximum_difference(*ink)
            case = {"profile": [style, mode], "sample": left["id"], "boxes": boxes, "ink": ink,
                    "max_box_error": box_delta, "max_ink_edge_error": ink_delta}
            if box_delta > 0.75 or ink_delta > 2:
                differences.append(case)
            cases.append(case)
    return {
        "profiles": len(profiles), "reference_sha256": reference, "samples": len(cases),
        "max_box_error": max(case["max_box_error"] for case in cases),
        "max_ink_edge_error": max(case["max_ink_edge_error"] for case in cases),
        "cases": cases, "differences": differences,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = compare(args.directory)
    text = json.dumps(report, indent=2) + "\n"
    if args.output:
        args.output.write_text(text, encoding="utf-8")
    print(json.dumps({k: v for k, v in report.items() if k != "cases"}, indent=2))
    raise SystemExit(bool(report["differences"]))
