"""Compare the pinned Chromium and native DX12 Checkbox Motion frames."""

import argparse
import json
from pathlib import Path

from png_pixels import read_png


# The crop adds four pixels on each side of the 16x16 border box.
POINTS = {
    "fill": (8, 10),
    "topBorder": (12, 4),
    "topRing": (12, 2),
}
CHECK_EDGE = (13, 11)
MAX_DELTA = 2


def sample(path):
    size, pixel = read_png(path)
    assert size == (24, 24), (path, size)
    colors = {name: pixel(*point) for name, point in POINTS.items()}
    fill = colors["fill"]
    # Measure fully covered ink at the bend. Neighboring pixels on the sloped edge
    # have fractional coverage in both renderers and measure their AA kernels instead.
    bend = (pixel(x, y) for y in range(13, 16) for x in range(9, 12))
    colors["checkInk"] = max(bend, key=lambda ink: sum(abs(a - b) for a, b in zip(ink, fill, strict=True)))
    return colors, pixel(*CHECK_EDGE)


def compare(output):
    report = json.loads((output / "browser.json").read_text(encoding="utf-8"))
    assert report["nativeExecutable"], "Native executable provenance is required"
    assert len(report["scenes"]) == 4
    samples = []
    mismatches = []
    edge_deltas = []
    for scene in report["scenes"]:
        directory = output / (scene["style"] + "-" + scene["mode"])
        for phase in scene["phases"]:
            for frame in phase["frames"]:
                suffix = f"{phase['phase']}-{frame['ms']}.png"
                browser, browser_edge = sample(directory / ("browser-" + suffix))
                native, native_edge = sample(directory / ("native-" + suffix))
                edge_deltas.append(max(abs(a - b) for a, b in zip(browser_edge, native_edge, strict=True)))
                deltas = {
                    name: max(abs(a - b) for a, b in zip(browser[name], native[name], strict=True))
                    for name in browser
                }
                row = dict(style=scene["style"], mode=scene["mode"], phase=phase["phase"],
                           ms=frame["ms"], browser=browser, native=native, deltas=deltas,
                           checkEdge=dict(browser=browser_edge, native=native_edge))
                samples.append(row)
                mismatches.extend(
                    dict(style=row["style"], mode=row["mode"], phase=row["phase"],
                         ms=row["ms"], point=point, browser=browser[point], native=native[point])
                    for point, delta in deltas.items() if delta > MAX_DELTA
                )
    report.update(samples=samples, framePairs=len(samples), samplePairs=sum(len(row["deltas"]) for row in samples),
                  maxChannelDelta=max(max(row["deltas"].values()) for row in samples),
                  maxCheckEdgeDelta=max(edge_deltas), mismatches=mismatches)
    (output / "summary.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    if mismatches:
        print(json.dumps(mismatches[:10], indent=2))
        return 1
    print(f"Compared {report['framePairs']} Checkbox frames, {report['samplePairs']} samples, "
          f"maximum channel delta {report['maxChannelDelta']}")
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    raise SystemExit(compare(parser.parse_args().output))
