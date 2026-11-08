"""Compare real native property-transition frames with the frozen official browser scene."""
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "artifacts"


def compare():
    oracle = json.loads((ROOT / "tests/fixtures/progress-transition-browser.json").read_text(encoding="utf-8"))
    boxes = pixels = 0
    maximum_box = maximum_rgb = 0
    for profile in oracle["profiles"]:
        name = profile["style"] + "-" + profile["mode"]
        native = json.loads((ART / ("native-progress-transition-" + name + ".json")).read_text(encoding="utf-8-sig"))
        owners = {row["id"]: row["owner"] for row in native["initial"]}
        assert len(set(owners.values())) == len(owners)
        for observed, reference in zip(native["frames"], profile["frames"], strict=True):
            assert observed["time"] == reference["time"]
            suffix = name + "-" + format(observed["time"], "g") + ".png"
            image = Image.open(ART / ("native-progress-transition-" + suffix)).convert("RGB")
            browser = Image.open(ART / ("browser-progress-transition-" + suffix)).convert("RGB")
            assert image.size == browser.size == (840, 300)
            for actual, expected in zip(observed["rows"], reference["rows"], strict=True):
                assert actual["id"] == expected["id"]
                assert owners[actual["id"]] == actual["owner"]
                assert actual["value_text"] == expected["value_text"]
                for part in ("box", "track", "indicator"):
                    for axis, value in expected[part].items():
                        delta = abs(actual[part][axis] - value)
                        maximum_box = max(maximum_box, delta)
                        assert delta <= .03, (name, observed["time"], actual["id"], part, axis, actual[part], expected[part])
                    boxes += 1
                for part, positions in [("indicator", (.2, .5, .8)), ("track", (.05, .25, .5, .75, .95))]:
                    b = expected[part]
                    for p in positions:
                        x, y = int(b["x"] + b["width"] * p), int(b["y"] + b["height"] / 2)
                        a, e = image.getpixel((x, y)), browser.getpixel((x, y))
                        delta = max(abs(c - d) for c, d in zip(a, e))
                        maximum_rgb = max(maximum_rgb, delta)
                        assert delta <= 2, (name, observed["time"], actual["id"], part, (x, y), a, e)
                        pixels += 1
                b = expected["indicator"]
                x, y = int(b["x"] + 3), int(b["y"] + b["height"] / 2)
                a, e = image.getpixel((x, y)), browser.getpixel((x, y))
                delta = max(abs(c - d) for c, d in zip(a, e))
                maximum_rgb = max(maximum_rgb, delta)
                assert delta <= 2, (name, observed["time"], actual["id"], "border edge", (x, y), a, e)
                pixels += 1
    result = {"profiles": len(oracle["profiles"]), "frames_per_profile": 5, "boxes": boxes, "solid_samples": pixels,
              "max_box_delta": maximum_box, "max_rgb_delta": maximum_rgb, "status": "in_progress",
              "scope": "Actual source/consumer width, solid color, radius and opacity transitions. Full Intl, remaining CSS properties, platform AT and DPR/raster gates remain."}
    (ART / "progress-transition-comparison.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(json.dumps(result))


if __name__ == "__main__":
    compare()
