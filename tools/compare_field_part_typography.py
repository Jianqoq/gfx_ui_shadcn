"""Verify displayed Field ink against the paired native and Chromium captures."""

import argparse
import hashlib
import json
import math
from pathlib import Path

from png_pixels import read_png


def projection(read_pixel, bounds, background, color):
    x, y, width, height = bounds
    direction = [ink - base for ink, base in zip(color, background)]
    length_squared = sum(value * value for value in direction)
    assert length_squared > 0
    points = (
        read_pixel(px, py)[:3]
        for py in range(max(0, math.floor(y) - 1), min(276, math.ceil(y + height) + 1))
        for px in range(max(0, math.floor(x)), min(410, math.ceil(x + width)))
    )
    best_coverage = 0.0
    best_residual = 0.0
    for rgb in points:
        change = [paint - base for paint, base in zip(rgb, background)]
        coverage = sum(a * b for a, b in zip(change, direction)) / length_squared
        if coverage > best_coverage:
            best_coverage = coverage
            best_residual = max(abs(actual - coverage * expected)
                                for actual, expected in zip(change, direction))
    return round(best_coverage, 5), round(best_residual, 5)


def compare(directory):
    path = directory / "summary.json"
    receipt = json.loads(path.read_text(encoding="utf-8"))
    assert receipt["nativeExecutable"] and not receipt["mismatches"]
    measurements, differences = [], []
    for profile in receipt["profiles"]:
        key = f"{profile['style']}-{profile['mode']}"
        for expected, actual in zip(profile["states"], profile["native"], strict=True):
            phase = expected["phase"]
            assert phase == actual["phase"]
            browser_size, browser = read_png(directory / key / f"browser-{phase}.png")
            native_size, native = read_png(directory / key / f"native-{phase}.png")
            assert browser_size == native_size == (410, 276)
            for text in expected["text"]:
                id_ = text["id"]
                background = text["background"]
                # Independent color spaces can nudge neutral surfaces by one quantization step.
                backgrounds = [browser(0, 0)[:3], native(0, 0)[:3]]
                background_delta = max(abs(a - b) for pixels in backgrounds
                                       for a, b in zip(pixels, background))
                browser_alpha, browser_residual = projection(
                    browser, text["bounds"], backgrounds[0], text["rgb"]
                )
                native_alpha, native_residual = projection(
                    native, actual["bounds"][id_], backgrounds[1], text["rgb"]
                )
                alpha_delta = round(abs(browser_alpha - native_alpha), 5)
                item = {
                    "profile": key, "phase": phase, "id": id_,
                    "expectedOpacity": text["opacity"], "browserCoverage": browser_alpha,
                    "nativeCoverage": native_alpha, "coverageDelta": alpha_delta,
                    "maximumInkResidual": max(browser_residual, native_residual),
                    "backgroundDelta": background_delta,
                }
                measurements.append(item)
                if (background_delta > 2 or
                        min(browser_alpha, native_alpha) < text["opacity"] * 0.75 or
                        alpha_delta > 0.09 or item["maximumInkResidual"] > 12):
                    differences.append(item)
    receipt["ink"] = {
        "toolSha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "samples": len(measurements),
        "maximumCoverageDelta": max(item["coverageDelta"] for item in measurements),
        "maximumInkResidual": max(item["maximumInkResidual"] for item in measurements),
        "measurements": measurements,
        "differences": differences,
    }
    path.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(f"{len(measurements)} text ink samples, {len(differences)} differences, "
          f"maximum coverage delta {receipt['ink']['maximumCoverageDelta']}, "
          f"maximum channel residual {receipt['ink']['maximumInkResidual']}")
    if differences:
        print(json.dumps(differences[:16], indent=2))
    return bool(differences)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    raise SystemExit(compare(parser.parse_args().directory))