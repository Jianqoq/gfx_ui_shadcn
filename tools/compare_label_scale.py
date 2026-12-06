"""Compare the painted Label captions in the unscaled Chromium and DX12 captures."""
import argparse
from hashlib import sha256
from itertools import groupby
import json
from math import ceil, floor
from pathlib import Path

from PIL import Image, ImageChops


ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/fixtures/label-content-layout-browser.json"
VIEWPORT = 380, 370
SCALES = 1, 1.25, 1.5, 2
PROFILES = {(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")}


def caption_lines(image, crop):
    caption = image.crop(crop)
    background = Image.new("L", caption.size, image.getpixel((0, 0)))
    # Compare visible coverage independently from the two engines' antialiasing ramps.
    mask = ImageChops.difference(caption, background).point(lambda level: 255 if level > 28 else 0)
    ink_rows = (y for y in range(mask.height) if mask.crop((0, y, mask.width, y + 1)).getbbox())
    lines = []
    for _, group in groupby(enumerate(ink_rows), key=lambda row: row[1] - row[0]):
        rows = [y for _, y in group]
        top, bottom = rows[0], rows[-1] + 1
        left, _, right, _ = mask.crop((0, top, mask.width, bottom)).getbbox()
        lines.append((left, top, right, bottom))
    return lines


def read_frame(path, size):
    with Image.open(path) as image:
        if image.size != size or image.convert("RGBA").getchannel("A").getextrema() != (255, 255):
            raise ValueError(f"Unexpected size or transparency in {path}")
        return image.convert("L")


def compare(captures):
    reference = FIXTURE.read_bytes()
    fixture = json.loads(reference)
    for file, digest in fixture["sources"].items():
        if sha256((ROOT / file).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Stale Chromium fixture source: {file}")
    profiles = fixture["reports"]
    if len(profiles) != len(PROFILES) or {(p["style"], p["mode"]) for p in profiles} != PROFILES:
        raise ValueError("Incomplete or repeated Chromium profiles")
    cases = json.loads((ROOT / "tests/fixtures/label-content-layout-cases.json").read_bytes())
    result = []
    for profile in profiles:
        nodes = {node["id"]: node for node in profile["nodes"]}
        for scale in SCALES:
            key = f"{profile['style']}-{profile['mode']}-{scale}"
            size = tuple(ceil(axis * scale) for axis in VIEWPORT)
            paths = [captures / f"{engine}-label-content-layout-{key}.png" for engine in ("browser", "native")]
            browser, native = (read_frame(path, size) for path in paths)
            maximum = 0
            line_count = 0
            no_ink = 0
            for case in cases:
                label, control = (nodes[f"{case['id']}-{part}"] for part in ("label", "control"))
                # Follow the source's physical direction and exclude the adjacent Checkbox.
                if case["rtl"]:
                    left = control["x"] + control["width"] + 3
                    right = label["x"] + label["width"] + 3
                else:
                    left = label["x"] - 3
                    right = max(left + 1, control["x"] - 3)
                crop = (
                    floor(left * scale),
                    floor((label["y"] - 2) * scale),
                    ceil(right * scale),
                    ceil((label["y"] + label["height"] + 2) * scale),
                )
                source_lines, native_lines = (caption_lines(image, crop) for image in (browser, native))
                expected_lines = 0 if not case["text"].strip() else round(label["height"] / 14)
                if len(source_lines) != expected_lines or len(native_lines) != expected_lines:
                    raise ValueError(f"{key} {case['id']}: expected {expected_lines} text rows, "
                                     f"Chromium {source_lines}, native {native_lines}")
                for source, actual in zip(source_lines, native_lines, strict=True):
                    delta = max(abs(a - b) for a, b in zip(source, actual, strict=True))
                    if delta > 1:
                        raise ValueError(f"{key} {case['id']}: Chromium ink {source}, native ink {actual}")
                    maximum = max(maximum, delta)
                line_count += expected_lines
                no_ink += expected_lines == 0
            result.append({
                "style": profile["style"], "mode": profile["mode"], "scale": scale,
                "image_size": size, "text_lines": line_count, "no_ink_captions": no_ink,
                "max_physical_pixel_delta": maximum,
                "browser_sha256": sha256(paths[0].read_bytes()).hexdigest(),
                "native_sha256": sha256(paths[1].read_bytes()).hexdigest(),
            })
    return {
        "upstream": fixture["commit"],
        "reference_sha256": sha256(reference).hexdigest(),
        "capture_pairs": len(result),
        "text_lines": sum(row["text_lines"] for row in result),
        "no_ink_captions": sum(row["no_ink_captions"] for row in result),
        "max_physical_pixel_delta": max(row["max_physical_pixel_delta"] for row in result),
        "profiles": result,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = compare(args.captures)
    if args.output:
        args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"{report['capture_pairs']} capture pairs / {report['text_lines']} lines / "
          f"{report['no_ink_captions']} inkless captions, "
          f"maximum {report['max_physical_pixel_delta']} physical pixel delta")
