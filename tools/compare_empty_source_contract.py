"""Verify Empty's direct-anchor paint and ownership across native/browser captures."""

from hashlib import file_digest
from itertools import groupby, product
import json
from math import ceil, floor

from PIL import Image, ImageChops

from native_capture import ARTIFACTS, ROOT

STYLES = ("nova", "vega")
MODES = ("light", "dark")
LINK_PHASES = ("idle", "hover", "nested", "recolor")
DPI = (100, 125, 150, 200)


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def sha(path):
    with path.open("rb") as file:
        return file_digest(file, "sha256").hexdigest()


def pixels(path, size):
    with Image.open(path) as image:
        assert image.size == size, (path, image.size)
        return image.convert("RGB")


def max_delta(a, b):
    return max(abs(x - y) for x, y in zip(a, b, strict=True))


def underline(image, y):
    get = image.load()
    background = get[520, 280]
    lengths = []
    for row in range(y + 17, y + 24):
        mask = (max_delta(get[col, row], background) > 12 for col in range(24, 134))
        length = max((sum(1 for _ in run) for painted, run in groupby(mask) if painted), default=0)
        lengths.append((length, row))
    return max(lengths)


def dominant_ink(image, y, channel):
    get = image.load()
    return sum(
        p[channel] > max(color for j, color in enumerate(p) if j != channel) + 20
        for j in range(y, y + 24) for i in range(24, 134) for p in (get[i, j],)
    )


def compare_links(oracle):
    reports = []
    assert [(p["style"], p["mode"]) for p in oracle["profiles"]] == list(product(STYLES, MODES))
    for expected in oracle["profiles"]:
        style, mode = expected["style"], expected["mode"]
        stem = f"empty-links-{style}-{mode}"
        observed = read(ARTIFACTS / f"native-{stem}.json")
        assert (observed["style"], observed["mode"]) == (style, mode)
        for browser_key, native_key in (("pointer", "pointer_activation"), ("spaceIgnored", "space_ignored"),
                                        ("enter", "enter_activation")):
            assert expected[browser_key] is observed[native_key] is True
        assert observed["stable_owner_and_geometry"]
        hashes = {}
        rasters = {}
        idle = None
        for phase in LINK_PHASES:
            images = {}
            for engine in ("browser", "native"):
                path = ARTIFACTS / f"{engine}-{stem}-{phase}.png"
                images[engine] = pixels(path, (560, 300))
                hashes[path.name] = sha(path)
            if phase == "idle":
                idle = images
                line = [underline(image, 80) for image in images.values()]
                assert all(length > 70 for length, _ in line), (stem, line)
                assert abs(line[0][0] - line[1][0]) <= 2 and line[0][1] == line[1][1], (stem, line)
                assert all(underline(image, 164)[0] < 20 for image in images.values()), stem
                rasters["underline"] = line
            elif phase == "nested":
                box = (24, 164, 134, 188)
                assert all(idle[engine].crop(box).tobytes() == image.crop(box).tobytes()
                           for engine, image in images.items()), stem
                rasters[phase] = "unchanged"
            else:
                channel = 1 if phase == "recolor" else 2
                # Chromium's muted glyphs still carry colored subpixel fringes. Measure
                # the increase over that engine's own resting crop.
                added = [dominant_ink(image, 80, channel) - dominant_ink(idle[engine], 80, channel)
                         for engine, image in images.items()]
                assert min(added) > 100, (stem, phase, added)
                rasters[phase] = added
        reports.append({"style": style, "mode": mode, "rasters": rasters, "sha256": hashes})
    return reports


def text_bounds(image, box, scale, background, threshold):
    get = image.load()
    points = [(x, y) for y in range(floor(box["y"] * scale), ceil((box["y"] + box["height"]) * scale))
              for x in range(floor(box["x"] * scale), ceil((box["x"] + box["width"]) * scale))
              if max_delta(get[x, y], background) >= threshold]
    assert points, box
    xs, ys = zip(*points, strict=True)
    return min(xs), min(ys), max(xs), max(ys)


def compare_scales():
    browser = {scene["style"]: scene for scene in read(ARTIFACTS / "browser-empty.json")}
    reports = []
    for style, dpi in product(STYLES, DPI):
        scale = dpi / 100
        masks = {row["id"]: row for row in browser[style]["rows"]}
        captures = [ARTIFACTS / f"{engine}-empty-{style}-{dpi}.png" for engine in ("browser", "native")]
        reference, native = (pixels(file, (round(1040 * scale), round(1000 * scale))) for file in captures)
        scene = ImageChops.difference(reference, native)
        solid = []
        text_extent = []
        media_mean = []
        for mode in MODES:
            x = 25 if mode == "light" else 545
            background = reference.getpixel((round(x * scale), round(55 * scale)))
            for suffix, dx, dy in [("icon-media", 3, 12), ("image-art", 20, 10)]:
                box = masks[f"{mode}-{suffix}"]["box"]
                point = round((box["x"] + dx) * scale), round((box["y"] + dy) * scale)
                solid.append(max_delta(reference.getpixel(point), native.getpixel(point)))
                crop = scene.crop((floor(box["x"] * scale), floor(box["y"] * scale),
                                   ceil((box["x"] + box["width"]) * scale),
                                   ceil((box["y"] + box["height"]) * scale)))
                media_mean.append(sum(max(p) for p in crop.get_flattened_data()) / (crop.width * crop.height))
            for suffix in ("icon-heading", "icon-copy", "image-heading", "image-note", "plain-heading"):
                target = masks[f"{mode}-{suffix}"]
                threshold = max_delta(target["colorRgb"], background) / 2
                a, b = (text_bounds(image, target["box"], scale, background, threshold) for image in (reference, native))
                text_extent.append(max_delta(a, b))
        assert max(solid) <= 2, (style, dpi, solid)
        assert max(text_extent) <= 2, (style, dpi, text_extent)
        assert max(media_mean) <= 1.5, (style, dpi, media_mean)
        reports.append({"style": style, "dpi": dpi, "solidSamples": len(solid), "textExtents": len(text_extent),
                        "maximumSolidDelta": max(solid), "maximumTextExtentDelta": max(text_extent),
                        "maximumMediaMeanDelta": max(media_mean), "sha256": {p.name: sha(p) for p in captures}})
    return reports


def main():
    oracle = read(ARTIFACTS / "empty-source-contract.json")
    for name, expected in oracle["sources"].items():
        assert sha(ROOT / name) == expected, name
    result = {"referenceSha256": sha(ARTIFACTS / "empty-source-contract.json"),
              "links": compare_links(oracle), "displayScales": compare_scales()}
    (ARTIFACTS / "empty-source-contract-comparison.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n")
    print("Empty: four live native/browser link profiles and eight explicit-scale frame pairs passed")
    for row in result["displayScales"]:
        print(row["style"], row["dpi"], "text extent", row["maximumTextExtentDelta"],
              "media mean", round(row["maximumMediaMeanDelta"], 3))


if __name__ == "__main__":
    main()
