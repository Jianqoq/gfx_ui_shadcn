"""Compare user-authored Progress styles with the pinned official component."""
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "artifacts"


def compare():
    oracle = json.loads((ROOT / "tests/fixtures/progress-style-browser.json").read_text(encoding="utf-8"))
    boxes = pixels = 0
    maximum_box = maximum_rgb = 0.0
    for profile in oracle["profiles"]:
        name = profile["style"] + "-" + profile["mode"]
        observed = json.loads((ART / ("native-progress-style-" + name + ".json")).read_text(encoding="utf-8-sig"))
        assert observed["stable_owners"]
        for native, reference in zip(observed["phases"], profile["phases"], strict=True):
            assert native["phase"] == reference["phase"]
            suffix = name + "-" + native["phase"] + ".png"
            paint = Image.open(ART / ("native-progress-style-" + suffix)).convert("RGB")
            browser = Image.open(ART / ("browser-progress-style-" + suffix)).convert("RGB")
            assert paint.size == browser.size == (688, 328)
            for actual, expected in zip(native["rows"], reference["rows"], strict=True):
                assert actual["id"] == expected["id"]
                for axis, value in expected["box"].items():
                    delta = abs(actual["box"][axis] - value)
                    maximum_box = max(maximum_box, delta)
                    assert delta <= .02, (name, native["phase"], actual["id"], axis, actual["box"], expected["box"])
                boxes += 1
                box = expected["box"]
                x, y = int(box["x"] + box["width"] / 2), int(box["y"] + 1)
                a, b = paint.getpixel((x, y)), browser.getpixel((x, y))
                delta = max(abs(c - d) for c, d in zip(a, b))
                maximum_rgb = max(maximum_rgb, delta)
                assert delta <= 2, (name, native["phase"], actual["id"], (x, y), a, b)
                pixels += 1
    result = {
        "profiles": len(oracle["profiles"]), "boxes": boxes, "border_samples": pixels,
        "max_box_delta": maximum_box, "max_rgb_delta": maximum_rgb, "status": "in_progress",
        "scope": "Universal zero-width defaults, caller-added widths, live border tokens and caller colors across controller rebinding. No transition, full Intl, AT or raster-parity claim.",
    }
    (ART / "progress-style-comparison.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(json.dumps(result))


if __name__ == "__main__":
    compare()
