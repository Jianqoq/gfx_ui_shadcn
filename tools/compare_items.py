"""Compare actual native Item states with the untouched installed browser components."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--case", help="compare one authored composition in all four themes")
parser.add_argument("--pixels", action="store_true", help="also compare actual ready-image pixels (requires Pillow)")
parser.add_argument("--strict", action="store_true", help="fail even the documented official Taffy fit-content difference")
args = parser.parse_args()
reference = ROOT / "tests/fixtures/items-browser.json"
source = json.loads(reference.read_text(encoding="utf-8"))
if args.case:
    source = [case for case in source if case["name"] == args.case]
    if not source:
        parser.error(f"unknown Item composition: {args.case}")
digest = hashlib.sha256(reference.read_bytes()).hexdigest()
if args.pixels:
    from PIL import Image, ImageChops, ImageStat
keys = [(c["style"], c["mode"], c["name"]) for c in source]
assert len(set(keys)) == len(keys), "duplicate browser case"
rectangles = states = image_frames = 0
known = []
worst_image_mean = 0.0
for expected in source:
    key = (expected["style"], expected["mode"], expected["name"])
    prefix = "-".join(key)
    native = json.loads((ROOT / ("artifacts/native-items-" + prefix + ".json")).read_text(encoding="utf-8"))
    assert native["all_assertions_completed"] is True, key
    assert native["reference_sha256"] == digest, ("stale native reference", key)
    assert (native["style"], native["mode"], native["name"]) == key
    assert len(native["phases"]) == len(expected["phases"]), key
    for index, (want, actual) in enumerate(zip(expected["phases"], native["phases"])):
        states += 1
        assert want["op"] == actual["op"], (key, index)
        assert want["state"]["count"] == actual["count"], (key, index)
        nodes = {row["id"]: row for row in actual["rows"]}
        assert len(nodes) == len(actual["rows"]), ("duplicate native part", key, index)
        for row in want["state"]["rows"]:
            if row["box"]["width"] == row["box"]["height"] == 0:
                continue
            node = nodes[row["id"]]
            rectangles += 1
            for field, target in row["box"].items():
                value = node["box"][field]
                if abs(value - target) <= 0.03:
                    continue
                # A pure official Taffy tree reproduces this. It is also a visible text-wrap
                # difference; do not imply that matching other rectangles proves full raster parity.
                if expected["name"] == "long-title" and row["id"] == "title" and field == "width" and value > target:
                    known.append({"case": key, "state": index, "native": value, "browser": target})
                else:
                    raise AssertionError((key, index, row["id"], field, value, target))
        if args.pixels and "frame" in want:
            box = next(row["box"] for row in want["state"]["rows"] if row["id"] == "media-image")
            crop = tuple(round(v) for v in (box["x"], box["y"], box["x"] + box["width"], box["y"] + box["height"]))
            browser_image = Image.open(ROOT / want["frame"]).convert("RGB").crop(crop)
            native_image = Image.open(ROOT / actual["frame"]).convert("RGB").crop(crop)
            delta = ImageChops.difference(browser_image, native_image)
            mean = sum(ImageStat.Stat(delta).mean) / 3
            corners = [(0, 0), (0, delta.height-1), (delta.width-1, 0), (delta.width-1, delta.height-1)]
            corner_error = max(max(delta.getpixel(point)) for point in corners)
            assert mean <= 1.0 and corner_error <= 2, (key, index, "image pixels", mean, corner_error)
            worst_image_mean = max(worst_image_mean, mean)
            image_frames += 1
report = {"reference_sha256": digest, "cases": len(source), "states": states,
          "rectangles": rectangles, "accepted_taffy_differences": known,
          "image_frames": image_frames, "worst_image_mean_rgb_delta": worst_image_mean,
          "full_raster_parity": False}
report_name = f"items-{args.case}-comparison.json" if args.case else "items-comparison.json"
(ROOT / "artifacts" / report_name).write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
print(f'{len(source)} cases, {states} states, {rectangles} rectangles; {len(known)} documented Taffy differences')
if args.pixels:
    print(f'{image_frames} actual image frames; worst mean RGB delta {worst_image_mean:.5f}/255')
if args.strict and known:
    raise SystemExit("The documented official Taffy fit-content conformance gate remains open.")
