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
    left, right, top, bottom = min(columns), max(columns), min(rows), max(rows)
    return {"width": right - left + 1, "height": bottom - top + 1, "edges": [left, right, top, bottom]}


def families(row):
    names = set()
    for font in row["fonts"]:
        family = font["family"]
        if family.startswith("Shadcn Optical "):
            # The bundled collection snaps the optical axis to 1/64px and
            # generates the PostScript name by removing spaces from its family.
            size = math.floor(min(float(row["fontSize"]), 32) * 64 + 0.5) / 64
            assert 14 < size <= 32, (font, size)
            coordinate = f"{size:.6f}".rstrip("0").rstrip(".")
            assert family == f"Shadcn Optical {coordinate}", (font, size)
            assert font["postscript"] == family.replace(" ", ""), (font, size)
            family = "Inter"
        # Chromium can report the physical subfamily where FontDB reports the
        # typographic family. Normalize only when the actual face identifies it.
        if (family, font["postscript"]) == ("Segoe UI Semibold", "SegoeUI-Semibold"):
            family = "Segoe UI"
        if (family, font["postscript"]) == ("Yu Gothic Medium", "YuGothic-Medium"):
            family = "Yu Gothic"
        names.add(family)
    return sorted(names)


def scene_key(scene):
    return scene["style"], scene["mode"], scene["id"]


def index_scenes(scenes, cases, locale=None):
    expected = {
        (style, mode, case["id"]): locale or case["lang"]
        for style in ("nova", "vega")
        for mode in ("light", "dark")
        for case in cases
    }
    indexed = {scene_key(scene): scene for scene in scenes}
    assert len(indexed) == len(scenes), "duplicate browser scenes"
    assert {key: scene["locale"] for key, scene in indexed.items()} == expected, "incomplete browser matrix"
    return indexed


def locale_runs(row):
    runs = row.get("localeRuns", [])
    assert len(runs) == len({run["index"] for run in runs}), "duplicate inline language run"
    for run in runs:
        assert run["fonts"], (run["index"], "no rendered font for inline language run")
    return [
        {
            "index": run["index"],
            "locale": run["locale"],
            "fonts": sorted((font["postscript"], font["glyphs"]) for font in run["fonts"]),
        }
        for run in runs
    ]


def compare_run(source, native, optical_none):
    box_delta = max(abs(native["bounds"][key] - value) for key, value in source["bounds"].items())

    assert source["fontSize"] == native["fontSize"], (source, native)
    assert source["part"] == native["part"] == optical_none["part"]
    assert native["fonts"] and native["missing"] == 0, ("missing native glyphs", native)
    assert box_delta < 0.03, (source["part"], box_delta)
    # Chromium computed values serialize snapped decimal line-height values.
    assert abs(source["lineHeight"] - native["lineHeight"]) < 0.02, (source, native)
    result = {
        "part": source["part"],
        "browserFamilies": families(source),
        "nativeFamilies": families(native),
        "browserFaces": sorted({font["postscript"] for font in source["fonts"]}),
        "nativeFaces": sorted({font["postscript"] for font in native["fonts"]}),
        "nativeWeights": sorted({font["weight"] for font in native["fonts"] if "weight" in font}),
        "opticalNoneFamilies": families(optical_none),
        "browserAdvance": round(source["advance"], 4),
        "nativeAdvance": round(native["advance"], 4),
        "opticalNoneAdvance": round(optical_none["advance"], 4),
        "boxDelta": round(box_delta, 4),
        "missingNativeGlyphs": native["missing"],
    }
    expected, actual, control = (locale_runs(row) for row in (source, native, optical_none))
    assert actual == expected == control, ("inline fallback fonts differ", expected, actual, control)
    if expected:
        result["localeRuns"] = actual
        if "runAdvances" in source:
            source_runs = source["runAdvances"]
            native_runs = native["runAdvances"]
            assert source_runs and [run[0] for run in source_runs] == [run[0] for run in native_runs]
            result["runAdvances"] = [
                {"index": index, "browser": browser_width, "native": native_width}
                for (index, browser_width), (_, native_width) in zip(source_runs, native_runs, strict=True)
            ]
            browser_order, native_order = source["runOrder"], native["runOrder"]
            expected_ids = sorted(index for index, _ in source_runs)
            assert sorted(browser_order) == sorted(native_order) == expected_ids
            result["visualOrder"] = {"browser": browser_order, "native": native_order}
    return result


def summarize(scenes):
    rows = [row for scene in scenes for row in scene["runs"]]
    return {
        "scenes": len(scenes),
        "textBoxes": len(rows),
        "sameFamilies": sum(row["browserFamilies"] == row["nativeFamilies"] for row in rows),
        "sameFamiliesOpticalNone": sum(row["opticalNoneFamilies"] == row["nativeFamilies"] for row in rows),
        "missingGlyphRows": sum(row["missingNativeGlyphs"] > 0 for row in rows),
        "maxBoxDelta": max(row["boxDelta"] for row in rows),
        "maxInkWidthDelta": max(abs(row["browserInk"]["width"] - row["nativeInk"]["width"]) for row in rows),
        "maxAdvanceDelta": round(max(abs(row["browserAdvance"] - row["nativeAdvance"]) for row in rows), 4),
    }


def compare_scene(artifacts, source, optical, native_prefix, browser_size, browser_pixels):
    key = scene_key(source)
    suffix = "-".join(key)
    native_name = f"{native_prefix}-{suffix}"
    native = read_json(artifacts / f"{native_name}.json")
    assert scene_key(native) == key
    window_locale = source.get("windowLocale")
    assert window_locale == optical.get("windowLocale")
    assert bool(window_locale) == (native_prefix == "native-subtree")
    if window_locale:
        assert native.get("subtreeLocale") == source["locale"], (key, native.get("subtreeLocale"))
    same_locale = native_prefix in ("native-document-locale", "native-inline")
    requested = window_locale or (source["locale"] if same_locale else None)
    assert native["requestedLocale"] == requested, (key, native["requestedLocale"], requested)
    assert native["locale"] == (window_locale or source["locale"]), (key, native["locale"], source)
    assert len(source["rows"]) == len(native["rows"]) == len(optical["rows"]) == 2
    native_size, native_pixels = read_png(artifacts / f"{native_name}.png")
    assert browser_size == native_size, (key, browser_size, native_size)
    runs = []
    for row, actual, control in zip(source["rows"], native["rows"], optical["rows"], strict=True):
        result = compare_run(row, actual, control)
        result["browserInk"] = ink_extent(browser_pixels, browser_size, row["bounds"])
        result["nativeInk"] = ink_extent(native_pixels, native_size, actual["bounds"])
        runs.append(result)
    return {
        "style": key[0],
        "mode": key[1],
        "id": key[2],
        "browserLocale": source["locale"],
        "requestedLocale": requested,
        "nativeLocale": native["locale"],
        "runs": runs,
    }


def compare_reference(artifacts, prefix, native_prefix, cases):
    browser = read_json(artifacts / f"{prefix}.json")
    optical_none = read_json(artifacts / f"{prefix}-optical-none.json")
    assert browser["source"] == optical_none["source"]
    assert browser["browser"] == optical_none["browser"]
    locale = browser.get("locale")
    assert locale == optical_none.get("locale")
    assert bool(locale) == (native_prefix == "native")
    default_scenes = index_scenes(browser["scenes"], cases, locale)
    optical_scenes = index_scenes(optical_none["scenes"], cases, locale)
    scenes = []
    for key, source in default_scenes.items():
        suffix = "-".join(key)
        size, paint = read_png(artifacts / f"{prefix}-{suffix}.png")
        scenes.append(compare_scene(
            artifacts, source, optical_scenes[key], native_prefix, size, paint
        ))
    return browser, scenes


def validate_fidelity(summary):
    assert summary["maxAdvanceDelta"] < 0.032, ("advance difference", summary)
    assert summary["maxInkWidthDelta"] <= 1, ("visible width difference", summary)
    assert summary["sameFamilies"] == summary["textBoxes"], ("font families differ", summary)


def validate_inline_fidelity(summary, *, require_order=False):
    # Each inline range has two edges on Chromium's 1/64px layout grid. Audit each range's
    # advance and each physical ink edge independently instead of accumulating across the line.
    assert summary["maxRunAdvanceDelta"] <= 2 / 64, ("inline run advance difference", summary)
    assert summary["maxInkEdgeDelta"] <= 1, ("inline ink edge difference", summary)
    assert summary["sameFamilies"] == summary["textBoxes"], ("font families differ", summary)
    if require_order:
        assert summary["visualOrderMismatches"] == 0, "inline visual order differs"


def compare_inline(artifacts):
    cases = [{"id": "inline-languages", "lang": "en-US"}]
    browser, scenes = compare_reference(artifacts, "browser-inline", "native-inline", cases)
    fixture = read_json(Path(__file__).resolve().parents[1] / "tests/fixtures/card-inline-languages.json")
    expected = [(index, run["locale"]) for index, run in enumerate(fixture) if "locale" in run]
    for scene in scenes:
        for row in scene["runs"]:
            actual = [(run["index"], run["locale"]) for run in row.get("localeRuns", [])]
            assert actual == expected, ("missing authored locale run", scene_key(scene), row["part"], actual)
    summary = summarize(scenes)
    rows = [row for scene in scenes for row in scene["runs"]]
    advances = [run for row in rows for run in row["runAdvances"]]
    summary["maxRunAdvanceDelta"] = max(abs(run["browser"] - run["native"]) for run in advances)
    summary["maxInkEdgeDelta"] = max(
        abs(a - b) for row in rows
        for a, b in zip(row["browserInk"]["edges"], row["nativeInk"]["edges"], strict=True)
    )
    summary["visualOrderMismatches"] = sum(
        row["visualOrder"]["browser"] != row["visualOrder"]["native"] for row in rows
    )
    return {
        "browser": browser["browser"],
        "source": browser["source"],
        "inlineSummary": summary,
        "inlineResults": scenes,
    }


def compare(artifacts, subtree=False, inline=False):
    cases = read_json(Path(__file__).resolve().parents[1] / "tests/fixtures/card-font-fallback-cases.json")
    browser, document = compare_reference(artifacts, "browser", "native-document-locale", cases)
    platform_browser, platform = compare_reference(artifacts, "browser-platform", "native", cases)
    assert browser["source"] == platform_browser["source"]
    assert browser["browser"] == platform_browser["browser"]
    japanese = next(scene for scene in document if scene_key(scene) == ("nova", "light", "han-ja"))
    region = read_json(artifacts / "native-ja-locale-nova-light-han-ja.json")
    assert scene_key(region) == ("nova", "light", "han-ja")
    assert (region["requestedLocale"], region["locale"]) == ("ja-JP", "ja")
    for run, region_row in zip(japanese["runs"], region["rows"], strict=True):
        assert run["part"] == region_row["part"]
        assert region_row["missing"] == 0, region_row
        assert sorted(font["postscript"] for font in region_row["fonts"]) == run["nativeFaces"]
        assert abs(region_row["advance"] - run["nativeAdvance"]) < 0.0001
    description = next(row for row in japanese["runs"] if row["part"] == "description")
    assert description["browserFaces"] == description["nativeFaces"], description
    report = {
        "browser": browser["browser"],
        "source": browser["source"],
        "platformLocale": platform_browser["locale"],
        "summary": summarize(platform),
        "results": platform,
        "documentSummary": summarize(document),
        "documentResults": document,
        "japaneseRegionalControl": region,
    }
    if subtree:
        scoped_browser, scoped = compare_reference(artifacts, "browser-subtree", "native-subtree", cases)
        assert (browser["source"], browser["browser"]) == (scoped_browser["source"], scoped_browser["browser"])
        report["subtreeSummary"] = summarize(scoped)
        report["subtreeResults"] = scoped
    if inline:
        inline_report = compare_inline(artifacts)
        assert (report["source"], report["browser"]) == (inline_report["source"], inline_report["browser"])
        report.update(inline_report)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path, nargs="?", default=Path("artifacts/card-font-fallback"))
    parser.add_argument("--subtree-language", action="store_true")
    inline_mode = parser.add_mutually_exclusive_group()
    inline_mode.add_argument("--inline-languages", action="store_true", help="include inline locales in the full matrix")
    inline_mode.add_argument("--inline-only", action="store_true", help="compare the four inline locale captures alone")
    parser.add_argument("--require-inline-order", action="store_true")
    args = parser.parse_args()
    if args.require_inline_order and not (args.inline_languages or args.inline_only):
        parser.error("--require-inline-order requires --inline-languages or --inline-only")
    if args.inline_only and args.subtree_language:
        parser.error("--inline-only cannot be combined with --subtree-language")
    if args.inline_only:
        report = compare_inline(args.artifacts)
        output = "comparison-inline.json"
        comparisons = [("Matched inline locales", "inlineSummary")]
    else:
        report = compare(args.artifacts, subtree=args.subtree_language, inline=args.inline_languages)
        output = "comparison.json"
        comparisons = [("Platform default", "summary"), ("Matched document locale", "documentSummary")]
        if args.subtree_language:
            comparisons.append(("Matched subtree locale", "subtreeSummary"))
        if args.inline_languages:
            comparisons.append(("Matched inline locales", "inlineSummary"))
    (args.artifacts / output).write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    for name, key in comparisons:
        print(f"{name}: {json.dumps(report[key], sort_keys=True)}", flush=True)
        if key == "inlineSummary":
            validate_inline_fidelity(report[key], require_order=args.require_inline_order)
        else:
            validate_fidelity(report[key])


if __name__ == "__main__":
    main()
