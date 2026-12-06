"""Compare the Marker keyboard outline against Chromium at each actual render scale."""
import argparse
import hashlib
import json
from pathlib import Path

from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
STYLES = ("nova", "vega")
MODES = ("light", "dark")
SCALES = (1, 1.25, 1.5, 2)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def difference(before, after):
    with Image.open(before) as resting, Image.open(after) as focused:
        if resting.size != focused.size:
            raise ValueError(f"Mismatched focus capture extents: {before.name}, {after.name}")
        return ImageChops.difference(resting.convert("RGB"), focused.convert("RGB"))


def transects(bounds, scale):
    x, y = bounds["x"], bounds["y"]
    right = x + bounds["width"]
    bottom = y + bounds["height"]
    center_x = round((x + right) / 2 * scale)
    center_y = round((y + bottom) / 2 * scale)
    return {
        "top": [(center_x, v) for v in range(int((y - 5) * scale), round((y + 2) * scale))],
        "bottom": [(center_x, v) for v in range(int((bottom - 2) * scale), round((bottom + 5) * scale))],
        "left": [(v, center_y) for v in range(int((x - 5) * scale), round((x + 2) * scale))],
        "right": [(v, center_y) for v in range(int((right - 2) * scale), round((right + 5) * scale))],
    }


def edge_deltas(actual, source, points):
    a = [actual.getpixel(point) for point in points]
    b = [source.getpixel(point) for point in points]
    return {
        "actual_peak": max(max(pixel) for pixel in a),
        "reference_peak": max(max(pixel) for pixel in b),
        "maximum_channel_difference": max(abs(x - y) for p, q in zip(a, b, strict=True)
                                          for x, y in zip(p, q, strict=True)),
        "mean_absolute_channel_difference": round(
            sum(abs(x - y) for p, q in zip(a, b, strict=True) for x, y in zip(p, q, strict=True))
            / (3 * len(points)), 4
        ),
    }


def outline_raster(actual, source):
    support = ImageChops.lighter(actual, source).convert("L").histogram()
    affected = sum(support[1:])
    error = ImageChops.difference(actual, source)
    histograms = error.histogram()
    return {
        "actual_bounds": actual.getbbox(),
        "reference_bounds": source.getbbox(),
        "maximum_channel_difference": max(channel[1] for channel in error.getextrema()),
        "mean_difference_in_outline": round(
            sum(i % 256 * count for i, count in enumerate(histograms)) / (3 * affected), 4
        ) if affected else None,
    }


def compare():
    path = ARTIFACTS / "marker-focus-browser.json"
    reference = json.loads(path.read_text(encoding="utf-8"))
    for file, expected in reference["sources"].items():
        if digest(ROOT / file) != expected:
            raise ValueError(f"Stale browser focus input {file}")
    states = {}
    for row in reference["reports"]:
        key = (row["style"], row["mode"], row["scale"], row["phase"])
        if key in states or digest(ARTIFACTS / row["frame"]) != row["sha256"]:
            raise ValueError(f"Duplicate or stale focus frame {key}")
        states[key] = row
    expected_states = {(s, m, d, phase) for s in STYLES for m in MODES for d in SCALES
                       for phase in ("rest", "focus")}
    if states.keys() != expected_states:
        raise ValueError("Incomplete browser focus matrix")

    comparisons = []
    for style in STYLES:
        for mode in MODES:
            for scale in SCALES:
                rest, focus = (states[style, mode, scale, phase] for phase in ("rest", "focus"))
                if rest["bounds"] != focus["bounds"]:
                    raise ValueError("Source focus unexpectedly changed layout")
                prefix = f"native-marker-focus-{style}-{mode}-"
                official = difference(ARTIFACTS / rest["frame"], ARTIFACTS / focus["frame"])
                captures = [(f"{int(scale * 100)}", "explicit_scale")]
                if scale == 1:
                    captures.append(("live", "keyboard"))
                for suffix, method in captures:
                    native_rest = ARTIFACTS / f"{prefix}{suffix}-rest.png"
                    native_focus = ARTIFACTS / f"{prefix}{suffix}-focus.png"
                    native = difference(native_rest, native_focus)
                    if native.size != official.size:
                        raise ValueError(f"Unexpected native display scale {style}/{mode}/{suffix}")
                    if method == "keyboard":
                        blur = ARTIFACTS / f"{prefix}{suffix}-blur.png"
                        if difference(native_rest, blur).getbbox():
                            raise ValueError(f"Focus paint survived blur: {style}/{mode}")
                    edges = {edge: edge_deltas(native, official, points) for edge, points in
                             transects(focus["bounds"], scale).items()}
                    raster = outline_raster(native, official)
                    comparisons.append({
                        "style": style, "mode": mode, "scale": scale, "method": method,
                        "edges": edges, "raster": raster, "focus_sha256": digest(native_focus),
                    })
    failures = [
        case for case in comparisons
        if any(edge["maximum_channel_difference"] > 2 for edge in case["edges"].values())
        or not case["raster"]["reference_bounds"]
        or case["raster"]["actual_bounds"] != case["raster"]["reference_bounds"]
        or case["raster"]["mean_difference_in_outline"] > 2
    ]
    return {"reference_sha256": digest(path), "comparisons": comparisons, "failures": failures}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ARTIFACTS / "marker-focus-comparison.json")
    args = parser.parse_args()
    result = compare()
    args.output.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n")
    cases = result["comparisons"]
    print(f"{len(cases)} focus frames compared on all four edges")
    for scale in SCALES:
        edges = [edge for case in cases if case["scale"] == scale for edge in case["edges"].values()]
        print(scale, "maximum RGB difference:", max(e["maximum_channel_difference"] for e in edges),
              "maximum mean:", max(e["mean_absolute_channel_difference"] for e in edges))
    if result["failures"]:
        for case in result["failures"]:
            print(f"Focus mismatch: {case['style']}/{case['mode']}/{case['scale']}/{case['method']}")
        raise SystemExit(1)


if __name__ == "__main__":
    main()
