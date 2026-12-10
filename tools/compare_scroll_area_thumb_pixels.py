"""Compare Scroll Area track or border pixels with the pinned Chromium captures."""
import argparse
from collections import Counter, defaultdict
from hashlib import sha256
import json
from math import ceil
from pathlib import Path

from png_pixels import read_png


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
FIXTURES = ROOT / "tests/fixtures"
# The duplicate fixture places a 10px default rail and an authored 20px rail.
# These boxes include the stationary track and the entire thumb travel.
TRACKS = {
    "duplicate-vertical": ((253, 25, 263, 183), (175, 41, 195, 153)),
    "duplicate-horizontal": ((25, 173, 263, 183), (53, 108, 189, 128)),
}
MAX_CHANNEL_DELTA = 2
# The fixture's border box is (24, 24) to (264, 184) with an 8px radius.
# Use the initial frame and choose bands clear of the thumb on either axis.
BORDER_EDGES = ((21, 40, 28, 165), (261, 90, 268, 165),
                (40, 21, 246, 28), (100, 181, 246, 188))
BORDER_CORNERS = {
    "vertical": ((21, 21, 36, 36), (252, 172, 268, 188), (21, 172, 36, 188)),
    "horizontal": ((21, 21, 36, 36), (252, 172, 268, 188), (252, 21, 268, 36)),
}


def compare_frame(browser, native, patches, pixel_boundary):
    frames = [ROOT / record["frame"] for record in (browser, native)]
    (source_size, source), (actual_size, actual) = map(read_png, frames)
    size = tuple(browser["state"].get("physical", (540, 320)))
    scale = browser["state"].get("scale", 1)
    if source_size != size or actual_size != size or native["state"].get("scale", 1) != scale:
        raise ValueError(f"Unexpected capture extents: {source_size}, {actual_size}")
    counts = Counter()
    worst = (-1, None)
    for patch in patches:
        left, top, right, bottom = (pixel_boundary(spot * scale) for spot in patch)
        for y in range(top, bottom):
            for x in range(left, right):
                expected, observed = source(x, y), actual(x, y)
                delta = max(abs(a - b) for a, b in zip(expected, observed, strict=True))
                counts[delta] += 1
                if delta > worst[0]:
                    worst = (delta, dict(position=[x, y], browser=expected, native=observed))
    return dict(
        counts=counts,
        worst=worst[1],
        browser_sha256=sha256(frames[0].read_bytes()).hexdigest(),
        native_sha256=sha256(frames[1].read_bytes()).hexdigest(),
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    parser.set_defaults(region="thumb")
    modes.add_argument(
        "--border", dest="region", action="store_const", const="border",
        help="Compare the four outer edges and their corners at four backing scales",
    )
    modes.add_argument(
        "--scaled-tracks", dest="region", action="store_const", const="scaled-tracks",
        help="Compare the full track patches at four backing scales",
    )
    region = parser.parse_args().region
    border = region == "border"
    fixture = ("scroll-area-duplicate-browser.json" if region == "thumb"
               else "scroll-area-scales-browser.json")
    pixel_boundary = ceil if region == "scaled-tracks" else round
    reference = (FIXTURES / fixture).read_bytes()
    browser = json.loads(reference)
    reference_hash = sha256(reference).hexdigest()
    for source, expected in browser["sources"].items():
        if sha256((ROOT / source).read_bytes()).hexdigest() != expected:
            raise ValueError(f"{source}: pinned browser source changed")

    counts = Counter()
    counts_by_scale = defaultdict(Counter)
    reports = []
    for scene in browser["reports"]:
        key = "-".join(scene[field] for field in ("style", "mode", "scene"))
        axis = scene["scene"].rsplit("-", 1)[-1]
        patches = BORDER_EDGES + BORDER_CORNERS[axis] if border else TRACKS[f"duplicate-{axis}"]
        native = json.loads((ARTIFACTS / f"native-scroll-area-{key}.json").read_bytes())
        if not native["capture_completed"] or native["reference_sha256"] != reference_hash:
            raise ValueError(f"{key}: native capture does not match the pinned reference")
        for source, actual in zip(scene["phases"], native["phases"], strict=True):
            if source["op"] != actual["op"]:
                raise ValueError(f"{key}: capture phases differ")
            if border and source["op"] != "initial":
                continue
            frame = compare_frame(source, actual, patches, pixel_boundary)
            scale = source["state"].get("scale", 1)
            counts.update(frame["counts"])
            counts_by_scale[scale].update(frame["counts"])
            reports.append(dict(scene=key, phase=source["op"], scale=scale, **frame))

    maximum = max(counts)
    over_tolerance = sum(n for delta, n in counts.items() if delta > MAX_CHANNEL_DELTA)
    result = dict(
        browser=browser["browser"],
        reference_sha256=reference_hash,
        frames=len(reports),
        pixels=sum(counts.values()),
        max_channel_delta=maximum,
        pixels_over_tolerance=over_tolerance,
        counts=counts,
        counts_by_scale=dict(sorted(counts_by_scale.items())),
        reports=reports,
    )
    (ARTIFACTS / f"scroll-area-{region}-pixels.json").write_text(
        json.dumps(result, indent=2) + "\n", encoding="utf-8",
    )
    print(f"{len(reports)} frames; {result['pixels']} pixel pairs; max RGB delta {maximum}; "
          f"{over_tolerance} pairs above {MAX_CHANNEL_DELTA}")
    for scale, histogram in sorted(counts_by_scale.items()):
        print(f"{scale:.0%}: {sum(histogram.values())} pairs, max RGB delta {max(histogram)}")
    if over_tolerance:
        raise SystemExit(f"Scroll Area {region} pixels exceed the compositor tolerance")


if __name__ == "__main__":
    main()
