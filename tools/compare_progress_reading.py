"""Compare actual native Progress readings with the untouched pinned browser implementation."""
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "artifacts"


def compare(dataset="progress-reading", size=(840, 600), scope=None):
    source = json.loads((ROOT / ("tests/fixtures/" + dataset + "-browser.json")).read_text(encoding="utf-8"))
    boxes = samples = 0
    maximum_box = maximum_rgb = 0
    results = []
    for profile in source["profiles"]:
        name = profile["style"] + "-" + profile["mode"]
        native = json.loads((ART / ("native-" + dataset + "-" + name + ".json")).read_text(encoding="utf-8-sig"))
        assert (native["style"], native["mode"]) == (profile["style"], profile["mode"])
        observed = {row["id"]: row for row in native["rows"]}
        expected = {row["id"]: row for row in profile["rows"]}
        assert observed.keys() == expected.keys()
        actual_image = Image.open(ART / ("native-" + dataset + "-" + name + ".png")).convert("RGB")
        expected_image = Image.open(ART / ("browser-" + dataset + "-" + name + ".png")).convert("RGB")
        assert actual_image.size == expected_image.size == size
        owners = set()
        for identifier, row in observed.items():
            target = expected[identifier]
            assert row["owner"] not in owners, ("shared native root", identifier)
            owners.add(row["owner"])
            for key in ("box", "track", "indicator"):
                for axis in ("x", "y", "width", "height"):
                    delta = abs(row[key][axis] - target[key][axis])
                    maximum_box = max(maximum_box, delta)
                    assert delta <= .02, (name, identifier, key, axis, row[key], target[key])
                boxes += 1
            track = target["track"]
            for position in (.05, .25, .5, .75, .95):
                x, y = round(track["x"] + track["width"] * position), int(track["y"] + track["height"] / 2)
                actual, expected_pixel = actual_image.getpixel((x, y)), expected_image.getpixel((x, y))
                delta = max(abs(a - b) for a, b in zip(actual, expected_pixel))
                maximum_rgb = max(maximum_rgb, delta)
                assert delta <= 2, (name, identifier, (x, y), actual, expected_pixel)
                samples += 1
        results.append({"style":profile["style"],"mode":profile["mode"],"readings":len(observed)})
    result = {"profiles":results,"boxes":boxes,"track_samples":samples,
              "max_box_delta":maximum_box,"max_rgb_delta":maximum_rgb,
              "status":"in_progress",
              "scope":scope or "Source-value and indicator-geometry checkpoint; no complete composition, Intl, direction, transition, or full raster claim."}
    (ART / (dataset + "-comparison.json")).write_text(json.dumps(result, indent=2)+"\n", encoding="utf-8", newline="\n")
    print(json.dumps(result))


if __name__ == "__main__":
    compare()
