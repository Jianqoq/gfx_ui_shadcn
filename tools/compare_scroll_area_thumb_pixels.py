"""Compare both Scroll Area tracks in the paired 96 DPI desktop captures."""
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path

from png_pixels import read_png


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
REFERENCE = ROOT / "tests/fixtures/scroll-area-duplicate-browser.json"
# The duplicate fixture places a 10px default rail and an authored 20px rail.
# These boxes include the stationary track and the entire thumb travel.
TRACKS = {
    "duplicate-vertical": ((253, 25, 263, 183), (175, 41, 195, 153)),
    "duplicate-horizontal": ((25, 173, 263, 183), (53, 108, 189, 128)),
}
MAX_CHANNEL_DELTA = 2


def compare_frame(browser, native, tracks):
    frames = [ROOT / record["frame"] for record in (browser, native)]
    (source_size, source), (actual_size, actual) = map(read_png, frames)
    if source_size != (540, 320) or actual_size != source_size:
        raise ValueError(f"Unexpected capture extents: {source_size}, {actual_size}")
    counts = Counter()
    worst = (-1, None)
    for left, top, right, bottom in tracks:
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
    reference = REFERENCE.read_bytes()
    browser = json.loads(reference)
    reference_hash = sha256(reference).hexdigest()
    for source, expected in browser["sources"].items():
        if sha256((ROOT / source).read_bytes()).hexdigest() != expected:
            raise ValueError(f"{source}: pinned browser source changed")

    counts = Counter()
    reports = []
    for scene in browser["reports"]:
        key = "-".join(scene[field] for field in ("style", "mode", "scene"))
        native = json.loads((ARTIFACTS / f"native-scroll-area-{key}.json").read_bytes())
        if not native["capture_completed"] or native["reference_sha256"] != reference_hash:
            raise ValueError(f"{key}: native capture does not match the pinned reference")
        for source, actual in zip(scene["phases"], native["phases"], strict=True):
            if source["op"] != actual["op"]:
                raise ValueError(f"{key}: capture phases differ")
            frame = compare_frame(source, actual, TRACKS[scene["scene"]])
            counts.update(frame["counts"])
            reports.append(dict(scene=key, phase=source["op"], **frame))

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
        reports=reports,
    )
    (ARTIFACTS / "scroll-area-thumb-pixels.json").write_text(
        json.dumps(result, indent=2) + "\n", encoding="utf-8",
    )
    print(f"{len(reports)} frames; {result['pixels']} pixel pairs; max RGB delta {maximum}; "
          f"{over_tolerance} pairs above {MAX_CHANNEL_DELTA}")
    if over_tolerance:
        raise SystemExit("Scroll Area track pixels exceed the compositor tolerance")


if __name__ == "__main__":
    main()
