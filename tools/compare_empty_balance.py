"""Compare fresh official/native Empty balance transitions without claiming raster identity."""
import json
import math
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "artifacts"
PHASES = ("balanced", "auto", "restored")


def line_ink(image, box, count):
    background = image.getpixel((0, 0))[:3]
    result = []
    for row in range(count):
        left = math.floor(box["x"])
        right = math.ceil(box["x"] + box["width"])
        top = math.floor(box["y"] + box["height"] * row / count)
        bottom = math.ceil(box["y"] + box["height"] * (row + 1) / count)
        points = [(x, y) for y in range(top, bottom) for x in range(left, right)
                  if max(abs(a - b) for a, b in zip(image.getpixel((x, y))[:3], background)) > 40]
        assert points, ("missing rasterized text row", row, box)
        xs, ys = zip(*points)
        result.append({"left": min(xs), "right": max(xs), "top": min(ys), "bottom": max(ys)})
    return result


def compare():
    browser = json.loads((ART / "browser-empty-balance.json").read_text(encoding="utf-8-sig"))
    assert {(p["style"], p["mode"]) for p in browser} == {
        (s, m) for s in ("nova", "vega") for m in ("light", "dark")}
    boxes = ink_pairs = 0
    max_box = max_ink = 0
    profiles = []
    for reference in browser:
        name = reference["style"] + "-" + reference["mode"]
        native = json.loads((ART / ("native-empty-balance-" + name + ".json")).read_text(encoding="utf-8-sig"))
        assert native["owners_retained"]
        assert [p["phase"] for p in native["phases"]] == list(PHASES)
        assert [p["phase"] for p in reference["phases"]] == list(PHASES)
        states = []
        for expected, actual in zip(reference["phases"], native["phases"]):
            phase = actual["phase"]
            targets = {r["id"]: r for r in expected["rows"]}
            rows = {r["id"]: r for r in actual["rows"]}
            assert targets.keys() == rows.keys()
            ni = Image.open(ART / ("native-empty-balance-" + name + "-" + phase + ".png")).convert("RGBA")
            bi = Image.open(ART / ("browser-empty-balance-" + name + "-" + phase + ".png")).convert("RGBA")
            assert ni.size == bi.size == (600, 460)
            samples = []
            for identifier, row in rows.items():
                target = targets[identifier]
                for axis in ("x", "y", "width", "height"):
                    delta = abs(row["box"][axis] - target["box"][axis])
                    max_box = max(max_box, delta)
                    assert delta < .02, (name, phase, identifier, axis, row["box"], target["box"])
                boxes += 1
                if target["lines"]:
                    count = len(target["lines"])
                    native_ink = line_ink(ni, row["box"], count)
                    browser_ink = line_ink(bi, target["box"], count)
                    for actual_ink, expected_ink in zip(native_ink, browser_ink):
                        delta = max(abs(actual_ink[a] - expected_ink[a]) for a in ("left", "right", "top", "bottom"))
                        max_ink = max(max_ink, delta)
                        # Antialiasing/optical sizing differ; this checks row placement and extent.
                        assert delta <= 3, (name, phase, identifier, actual_ink, expected_ink)
                        ink_pairs += 1
                    samples.append({"id": identifier, "lines": target["lines"], "native_ink": native_ink, "browser_ink": browser_ink})
            states.append({"phase": phase, "samples": samples})
        profiles.append({"style": reference["style"], "mode": reference["mode"], "states": states})
    result = {"profiles": profiles, "states": len(profiles) * len(PHASES),
              "boxes": boxes, "text_ink_pairs": ink_pairs, "max_box_delta": max_box,
              "max_text_extent_delta_px": max_ink, "full_empty_status": "in_progress",
              "scope": "Two real Empty texts, inherited Balance/authored Auto/restoration; browser optical sizing unchanged. No universal raster or algorithm equality claim."}
    (ART / "empty-balance-comparison.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({k: v for k, v in result.items() if k != "profiles"}))


if __name__ == "__main__":
    compare()
