"""Compare actual Card font selection, text layout and ink across renderers."""

import argparse
import json
import math
from collections import Counter
from pathlib import Path

from png_pixels import read_png


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def ink_extent(pixels, image_size, bounds):
    left = max(0, math.ceil(bounds["x"]))
    top = max(0, math.ceil(bounds["y"]))
    right = min(image_size[0], math.floor(bounds["x"] + bounds["width"]))
    bottom = min(image_size[1], math.floor(bounds["y"] + bounds["height"]))
    assert right > left and bottom > top, bounds

    colors = Counter()
    for y in range(top, bottom):
        for x in range(left, right):
            colors[pixels(x, y)] += 1
    background, _ = colors.most_common(1)[0]
    columns, rows = set(), set()
    for y in range(top, bottom):
        for x in range(left, right):
            if max(abs(a - b) for a, b in zip(pixels(x, y), background)) > 24:
                columns.add(x)
                rows.add(y)
    assert columns and rows, ("no text ink in Card text box", bounds)
    return {"width": max(columns) - min(columns) + 1, "height": max(rows) - min(rows) + 1}


def families(row):
    return sorted({font["family"] for font in row["fonts"]})


def scene_key(scene):
    return scene["style"], scene["mode"], scene["id"]


def compare_run(source, native, optical_none):
    box_delta = max(abs(native["bounds"][key] - value) for key, value in source["bounds"].items())

    assert source["fontSize"] == native["fontSize"], (source, native)
    # Chromium computed values serialize snapped decimal line-height values.
    assert abs(source["lineHeight"] - native["lineHeight"]) < 0.02, (source, native)
    return {
        "part": source["part"],
        "browserFamilies": families(source),
        "nativeFamilies": families(native),
        "browserFaces": sorted({font["postscript"] for font in source["fonts"]}),
        "nativeFaces": sorted({font["postscript"] for font in native["fonts"]}),
        "opticalNoneFamilies": families(optical_none),
        "browserAdvance": round(source["advance"], 4),
        "nativeAdvance": round(native["advance"], 4),
        "opticalNoneAdvance": round(optical_none["advance"], 4),
        "boxDelta": round(box_delta, 4),
        "missingNativeGlyphs": native["missing"],
    }


def compare(artifacts):
    browser = read_json(artifacts / "browser.json")
    optical_none = read_json(artifacts / "browser-optical-none.json")
    assert browser["source"] == optical_none["source"]
    optical_scenes = {scene_key(scene): scene for scene in optical_none["scenes"]}
    assert len(optical_scenes) == len(browser["scenes"])
    results = []
    for source in browser["scenes"]:
        key = scene_key(source)
        suffix = "-".join(key)
        optical = optical_scenes[key]
        native = read_json(artifacts / f"native-{suffix}.json")
        assert scene_key(native) == key
        assert native["requestedLocale"] is None, key
        assert len(source["rows"]) == len(native["rows"]) == len(optical["rows"]) == 2

        browser_size, browser_pixels = read_png(artifacts / f"browser-{suffix}.png")
        native_size, native_pixels = read_png(artifacts / f"native-{suffix}.png")
        assert browser_size == native_size, (key, browser_size, native_size)
        runs = []
        for row, actual, comparison in zip(source["rows"], native["rows"], optical["rows"], strict=True):
            assert row["part"] == actual["part"] == comparison["part"]
            result = compare_run(row, actual, comparison)
            result["browserInk"] = ink_extent(browser_pixels, browser_size, row["bounds"])
            result["nativeInk"] = ink_extent(native_pixels, native_size, actual["bounds"])
            runs.append(result)
        results.append({
            "style": key[0],
            "mode": key[1],
            "id": key[2],
            "browserLocale": source["locale"],
            "nativeLocale": native["locale"],
            "runs": runs,
        })

    rows = [row for scene in results for row in scene["runs"]]
    summary = {
        "scenes": len(results),
        "textBoxes": len(rows),
        "sameFamilies": sum(row["browserFamilies"] == row["nativeFamilies"] for row in rows),
        "sameFamiliesOpticalNone": sum(row["opticalNoneFamilies"] == row["nativeFamilies"] for row in rows),
        "missingGlyphRows": sum(row["missingNativeGlyphs"] > 0 for row in rows),
        "maxBoxDelta": max(row["boxDelta"] for row in rows),
        "maxInkWidthDelta": max(abs(row["browserInk"]["width"] - row["nativeInk"]["width"]) for row in rows),
        "maxAdvanceDelta": round(max(abs(row["browserAdvance"] - row["nativeAdvance"]) for row in rows), 4),
    }
    controls = []
    locales = {
        ("document", "arabic"): ("ar", "ar"),
        ("document", "devanagari"): ("hi", "hi"),
        ("document", "han-default"): ("en", "en"),
        ("document", "han-ja"): ("ja", "ja"),
        ("document", "han-zh"): ("zh-CN", "zh-CN"),
        ("ja", "han-ja"): ("ja-JP", "ja"),
    }
    for (control, case), (requested, resolved) in locales.items():
        scene = read_json(artifacts / f"native-{control}-locale-nova-light-{case}.json")
        assert scene_key(scene) == ("nova", "light", case)
        assert (scene["requestedLocale"], scene["locale"]) == (requested, resolved), scene
        assert all(row["missing"] == 0 for row in scene["rows"]), scene
        controls.append({
            "id": scene["id"],
            "locale": scene["locale"],
            "requestedLocale": scene["requestedLocale"],
            "runs": [
                {
                    "part": row["part"],
                    "faces": sorted({font["postscript"] for font in row["fonts"]}),
                    "advance": round(row["advance"], 4),
                }
                for row in scene["rows"]
            ],
        })
    # The regional tag should select the same real Japanese face as plain ja.
    japanese = next(scene for scene in results if scene_key(scene) == ("nova", "light", "han-ja"))
    description = next(row for row in japanese["runs"] if row["part"] == "description")
    for scene in controls:
        if scene["locale"] == "ja":
            row = next(row for row in scene["runs"] if row["part"] == "description")
            assert row["faces"] == description["browserFaces"], (row, description)
    return {
        "browser": browser["browser"],
        "source": browser["source"],
        "summary": summary,
        "results": results,
        "localeControls": controls,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path, nargs="?", default=Path("artifacts/card-font-fallback"))
    args = parser.parse_args()
    report = compare(args.artifacts)
    (args.artifacts / "comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report["summary"], sort_keys=True))


if __name__ == "__main__":
    main()
