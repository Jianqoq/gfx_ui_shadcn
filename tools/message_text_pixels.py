"""Bounded text-edge regression for the unscaled neutral Ghost Message captures.

Coverage purity is an edge-softness proxy, not a claim of full text raster equivalence.
A separate coverage-mass bound prevents passing by simply making the font heavier.
"""
import math
from png_pixels import read_png

def luma(rgb):
    return .2126 * rgb[0] + .7152 * rgb[1] + .0722 * rgb[2]

def compare_text(root, native_frame, source_frame, source_boxes):
    source_size, reference = read_png(root / source_frame)
    native_size, native = read_png(root / native_frame)
    if native_size != source_size:
        raise ValueError("Text comparison requires equal, unscaled physical frames")
    box = next(b for b in source_boxes if b["name"] == "bubble-content")
    x0, y0 = max(0, math.floor(box["x"]) - 2), max(0, math.floor(box["y"]) - 2)
    x1 = min(source_size[0], math.ceil(box["x"] + box["width"]) + 2)
    y1 = min(source_size[1], math.ceil(box["y"] + box["height"]) + 2)
    background = luma(reference(0, 0))
    samples = [luma(reference(x, y)) for y in range(y0, y1) for x in range(x0, x1)]
    foreground = min(samples) if background > 127 else max(samples)
    if abs(foreground - background) < 128:
        raise ValueError("Expected the pinned neutral, high-contrast Ghost Message text")
    def score(pixel):
        coverage = [max(0., min(1., (luma(pixel(x, y)) - background) / (foreground - background)))
                    for y in range(y0, y1) for x in range(x0, x1)]
        coverage = [v for v in coverage if v > .01]
        mass = sum(coverage)
        if mass == 0:
            raise ValueError("Missing visible Message text")
        return {"coverage_mass": mass, "purity": sum(v*v for v in coverage) / mass}
    actual, expected = score(native), score(reference)
    purity = actual["purity"] / expected["purity"]
    mass = actual["coverage_mass"] / expected["coverage_mass"]
    failures = []
    if not .95 <= purity <= 1.15:
        failures.append({"kind": "text_edge_purity", "actual": purity, "expected_range": [.95, 1.15]})
    if not .94 <= mass <= 1.06:
        failures.append({"kind": "text_coverage_mass", "actual": mass, "expected_range": [.94, 1.06]})
    return {"source_roi": [x0, y0, x1, y1], "native": actual, "source": expected,
            "relative_purity": purity, "relative_coverage_mass": mass}, failures
