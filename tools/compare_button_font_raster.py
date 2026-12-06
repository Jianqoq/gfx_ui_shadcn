"""Measure real Button label geometry and raster coverage against Chromium."""
import hashlib
import json
import math
from collections import Counter
from pathlib import Path
from statistics import median

from png_pixels import read_png

STYLES = ("nova", "vega")
MODES = ("light", "dark")
SIZES = ("xs", "sm", "default", "lg")
VARIANTS = ("default", "outline", "secondary", "ghost", "destructive", "link")
ORIGINS = ("integral", "fractional")
PROFILES = ("browser-default", "browser-gray", "browser-raw", "native-gray", "native-rgb", "native-raw")
CASES = {f"{origin}-{size}-{variant}"
         for origin in ORIGINS for size in SIZES for variant in VARIANTS}
RECT_FIELDS = ("x", "y", "width", "height")
LUMA = (0.2126, 0.7152, 0.0722)
ROOT = Path(__file__).resolve().parents[1]


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def capture(directory, profile, style, mode):
    stem = directory / f"{profile}-{style}-{mode}"
    report = read_json(stem.with_suffix(".json"))
    assert (report["profile"], report["style"], report["mode"]) == (profile, style, mode)
    indexed = {sample["id"]: sample for sample in report["samples"]}
    assert len(report["samples"]) == len(CASES) and indexed.keys() == CASES
    return indexed, read_png(stem.with_suffix(".png"))


def clamp(value):
    return max(0.0, min(1.0, value))


def measure_ink(image, box, foreground):
    (width, height), pixel = image
    left = max(0, math.floor(box["x"]) - 1)
    top = max(0, math.floor(box["y"]) - 1)
    right = min(width, math.ceil(box["x"] + box["width"]) + 1)
    bottom = min(height, math.ceil(box["y"] + box["height"]) + 1)
    assert right > left and bottom > top, box
    points = [(x, y) for y in range(top, bottom) for x in range(left, right)]
    colors = [pixel(x, y) for x, y in points]
    background = Counter(colors).most_common(1)[0][0]
    contrast = [front - back for front, back in zip(foreground, background, strict=True)]
    length = sum(channel * channel for channel in contrast)
    assert length > 100, (background, foreground)
    coverage = [clamp(sum((channel - back) * delta
                          for channel, back, delta in zip(color, background, contrast, strict=True))
                      / length) for color in colors]
    ink = sum(coverage)
    assert ink > 3, (box, background, foreground)
    neutral = len(set(background)) == len(set(foreground)) == 1
    color_edges = sum(max(c) - min(c) > 8 for c in colors) if neutral else None
    return {
        "background": background, "ink": ink, "colorEdges": color_edges,
        "edge": sum(value * (1 - value) for value in coverage) / ink,
        "centroid": [sum(point[axis] * value for point, value in zip(points, coverage, strict=True))
                     / ink for axis in (0, 1)],
    }, (left, top, right, bottom), coverage


def srgb_to_linear(value):
    return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4


def linear_to_srgb(value):
    return value * 12.92 if value <= 0.0031308 else 1.055 * value ** (1 / 2.4) - 0.055


def expected_gray_coverage(raw, color):
    """Predict the pinned shader's correcting transfer from an actual raw mask."""
    foreground = sum(channel * weight for channel, weight in zip(color, LUMA, strict=True)) / 255
    reference_background = 1 - foreground
    background_linear = srgb_to_linear(reference_background)
    enhanced = raw + raw * (1 - raw) * background_linear
    difference = foreground - reference_background
    if abs(difference) < 1 / 256:
        return enhanced
    linear = background_linear + (srgb_to_linear(foreground) - background_linear) * enhanced
    return clamp((linear_to_srgb(linear) - reference_background) / difference)


def measure_case(style, mode, case, scenes):
    all_rows = {profile: rows[case] for profile, (rows, _) in scenes.items()}
    browser = all_rows["browser-default"]
    foreground = browser["foreground"][:3]
    assert browser["family"].startswith("Inter") and browser["weight"] == 500
    assert browser["text"] == "Archive 12:45"
    assert browser["size"] in (12, 12.8, 14)
    assert browser == all_rows["browser-gray"] == all_rows["browser-raw"], case
    geometry = {}
    coverage = {}
    metrics = {}
    crops = {}
    for profile, row in all_rows.items():
        metrics[profile], crops[profile], coverage[profile] = measure_ink(
            scenes[profile][1], row["label"], foreground,
        )
        geometry[profile] = max(abs(row[part][axis] - browser[part][axis])
                                for part in ("root", "label") for axis in RECT_FIELDS)
    assert max(geometry.values()) < 0.02, (case, geometry)
    assert crops["native-gray"] == crops["native-raw"], (case, crops)
    assert metrics["native-gray"]["background"] == metrics["native-raw"]["background"], case
    error = [abs(expected_gray_coverage(raw, foreground) - painted)
             for raw, painted in zip(coverage["native-raw"], coverage["native-gray"], strict=True)]
    return {
        "style": style, "mode": mode, "case": case, "fontSize": browser["size"],
        "geometryDelta": geometry, "paint": metrics,
        "grayModelMeanAbsoluteError": sum(error) / len(error),
        "grayModelMaximumAbsoluteError": max(error),
    }


def ratio_range(rows, numerator, denominator, metric="ink"):
    values = [row["paint"][numerator][metric] / row["paint"][denominator][metric] for row in rows]
    return [round(min(values), 6), round(max(values), 6)]


def horizontal_phase_differences(rows):
    by_case = {(row["style"], row["mode"], row["case"]): row["paint"] for row in rows}
    pairs = [
        (by_case[style, mode, "integral-" + case.removeprefix("fractional-")], paint)
        for (style, mode, case), paint in by_case.items()
        if case.startswith("fractional-")
    ]
    results = {"pairedSamples": len(pairs)}
    for native, browser in (("native-gray", "browser-gray"), ("native-rgb", "browser-default"),
                            ("native-raw", "browser-gray")):
        errors = []
        for integral, fractional in pairs:
            native_shift = fractional[native]["centroid"][0] - integral[native]["centroid"][0]
            browser_shift = fractional[browser]["centroid"][0] - integral[browser]["centroid"][0]
            errors.append(abs(native_shift - browser_shift))
        results[native] = {"median": round(median(errors), 6), "maximum": round(max(errors), 6)}
    return results


def summarize(rows):
    neutral = [row for row in rows if row["paint"]["native-gray"]["colorEdges"] is not None]
    colored = {profile: sum(row["paint"][profile]["colorEdges"] for row in neutral)
               for profile in PROFILES}
    for profile in ("browser-gray", "browser-raw", "native-gray", "native-raw"):
        assert colored[profile] == 0, (profile, colored)
    for profile in ("browser-default", "native-rgb"):
        assert colored[profile] > 0, (profile, colored)
    groups = {}
    for mode in MODES:
        for variant in VARIANTS:
            matching = [row for row in rows
                        if row["mode"] == mode and row["case"].endswith(f"-{variant}")]
            groups[f"{mode}/{variant}"] = {
                "nativeGrayToBrowserGrayInk": ratio_range(matching, "native-gray", "browser-gray"),
                "nativeGrayToBrowserDefaultInk": ratio_range(matching, "native-gray", "browser-default"),
                "nativeRgbToBrowserDefaultInk": ratio_range(matching, "native-rgb", "browser-default"),
                "nativeRawToBrowserRawInk": ratio_range(matching, "native-raw", "browser-raw"),
            }
    mean_error = max(row["grayModelMeanAbsoluteError"] for row in rows)
    pixel_error = max(row["grayModelMaximumAbsoluteError"] for row in rows)
    # Allow rounding in the 8-bit captures and the projection onto the paint color.
    assert mean_error < 0.001 and pixel_error < 0.01, (mean_error, pixel_error)
    phase = horizontal_phase_differences(rows)
    edges = ratio_range(rows, "native-gray", "browser-gray", "edge")
    # The fitted raster must keep the fractional motion without the softening of a translated mask.
    assert phase["native-gray"]["median"] < 0.1 and phase["native-rgb"]["maximum"] < 0.1, phase
    assert phase["native-raw"]["maximum"] < 0.3 and edges[1] < 1.1, (phase, edges)
    return {
        "samples": len(rows), "neutralSamples": len(neutral), "coloredNeutralPixels": colored,
        "maximumGeometryDifference": max(max(row["geometryDelta"].values()) for row in rows),
        "maximumGrayModelMeanError": mean_error,
        "maximumGrayModelPixelError": pixel_error,
        "nativeGrayToBrowserGrayEdge": edges,
        "nativeRawToBrowserRawInk": ratio_range(rows, "native-raw", "browser-raw"),
        "nativeRawToBrowserRawEdge": ratio_range(rows, "native-raw", "browser-raw", "edge"),
        "horizontalInkMovementDifference": phase,
        "variants": groups,
    }


def compare_matrix(directory):
    metadata = read_json(directory / "browser-provenance.json")
    assert metadata["versions"]["browser-default"]["args"] == []
    assert metadata["versions"]["browser-gray"]["args"] == ["--disable-lcd-text"]
    assert metadata["versions"]["browser-raw"]["args"] == [
        "--disable-lcd-text", "--text-gamma=1.0", "--text-contrast=0.0",
    ]
    for name, expected in metadata["sources"].items():
        assert hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == expected, name
    rows = []
    for style in STYLES:
        for mode in MODES:
            scenes = {profile: capture(directory, profile, style, mode) for profile in PROFILES}
            assert {image[0] for _, image in scenes.values()} == {(900, 440)}
            rows.extend(measure_case(style, mode, case, scenes) for case in sorted(CASES))
    return {"browser": metadata, "summary": summarize(rows), "samples": rows}
