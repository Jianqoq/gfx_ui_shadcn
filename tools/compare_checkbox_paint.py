"""Compare solid Checkbox paints and audit full-crop and checkmark coverage."""

import argparse
import json
from math import pi, sqrt
from pathlib import Path

from png_pixels import read_png


def delta(expected, actual):
    return max(abs(a - b) for a, b in zip(expected, actual, strict=True))


def samples(pixel, x, y, has_check):
    fill = pixel(x + 4, y + 6)
    points = {"border": pixel(x + 8, y), "fill": fill, "ring": pixel(x + 8, y - 2)}
    if has_check:
        core = (pixel(x + d, y + e) for d in range(5, 8) for e in range(9, 12))
        points["ink"] = max(core, key=lambda p: sum(abs(a - b) for a, b in zip(p, fill, strict=True)))
    return points


def checkmark_coverage(pixel, x, y, scale):
    # The native and Chromium monochrome colors are the same inside the fill and stroke.
    fill = pixel(x + 4 * scale, y + 6 * scale)[0]
    ink = max(pixel(x + d * scale, y + e * scale)[0] for d in range(5, 8) for e in range(9, 12))
    counts = [pixel(x + d, y + e)[0] for d in range(2 * scale, 14 * scale)
              for e in range(3 * scale, 13 * scale)]
    return dict(area=round(sum((count - fill) / (ink - fill) for count in counts) / (scale * scale), 5),
                levels=sorted(set(counts)))


def compare(directory):
    report = json.loads((directory / "browser.json").read_text(encoding="utf-8"))
    assert report["nativeExecutable"], "Native executable provenance is required"
    solid, bounds = [], []
    for scene in report["scenes"]:
        style, mode = scene["style"], scene["mode"]
        profile = directory / (style + "-" + mode)
        for phase, cases in scene["browser"].items():
            web_size, web = read_png(profile / f"browser-{phase}.png")
            native_size, native = read_png(profile / f"native-{phase}.png")
            assert web_size == native_size == (224, 124)
            for case in cases:
                name = case["id"]
                x, y, width, height = map(round, case["bounds"])
                assert (width, height) == (16, 16)
                has_check = case["checked"] != "false"
                a, b = samples(web, x, y, has_check), samples(native, x, y, has_check)
                for point, expected in a.items():
                    actual = b[point]
                    solid.append(dict(style=style, mode=mode, phase=phase, case=name, point=point,
                                      browser=expected, native=actual, delta=delta(expected, actual)))
                crop = [delta(web(px, py), native(px, py))
                        for px in range(x - 4, x + 20) for py in range(y - 4, y + 20)]
                bounds.append(dict(style=style, mode=mode, phase=phase, case=name,
                                   maxDelta=max(crop), meanDelta=round(sum(crop) / len(crop), 4),
                                   pixelsAboveTwo=sum(diff > 2 for diff in crop)))
    web = read_png(directory / "nova-light" / "browser-rest.png")[1]
    native = read_png(directory / "nova-light" / "native-rest.png")[1]
    dense_size, dense = read_png(directory / "browser-checked-4x.png")
    assert dense_size == (64, 64)
    # The two perpendicular segments have two semicircular end caps. Their joint
    # overlaps the unrounded corner's unit square by a quarter disk in SVG units.
    geometry = (32 * sqrt(2) + 5 * pi / 4 - 1) * (14 / 24) ** 2
    coverage = dict(outlineArea=round(geometry, 5), browser1x=checkmark_coverage(web, 56, 18, 1),
                    browser4x=checkmark_coverage(dense, 0, 0, 4), native1x=checkmark_coverage(native, 56, 18, 1))
    failures = [sample for sample in solid if sample["delta"] > 2]
    report.update(solidSamples=solid, fullCrops=bounds, checkmarkCoverage=coverage,
                  samplePairs=len(solid), maxSolidDelta=max(sample["delta"] for sample in solid),
                  maxCropDelta=max(crop["maxDelta"] for crop in bounds), mismatches=failures)
    (directory / "summary.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    if failures:
        print(json.dumps(failures[:16], indent=2))
        return 1
    assert abs(coverage["native1x"]["area"] - geometry) < 0.2
    assert abs(coverage["browser4x"]["area"] - geometry) < 0.25
    print(f"{len(solid)} solid samples, maximum channel delta {report['maxSolidDelta']}; "
          f"{len(bounds)} complete crops measured, maximum channel delta {report['maxCropDelta']}")
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    raise SystemExit(compare(parser.parse_args().directory))
