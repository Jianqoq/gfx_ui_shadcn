"""Compare real retained-text Item captures with untouched installed browser components.
Bounds and source identity are gates; raster differences are review evidence, not whole-Item parity.
"""
from pathlib import Path
import hashlib
import json
from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageStat
ROOT = Path(__file__).resolve().parents[1]
reference = ROOT / "tests/fixtures/inline-descriptions-browser.json"
digest = hashlib.sha256(reference.read_bytes()).hexdigest()
NAMES = ["mixed-metrics", "hard-breaks", "empty-second-line", "explicit-height", "unbroken-word", "nowrap", "narrow-marker", "colored-spans"]
cases = [case for case in json.loads(reference.read_text(encoding="utf-8")) if case["name"] in NAMES]
assert len(cases) == len(NAMES) * 4
font = ImageFont.truetype(str(ROOT / "assets/Inter.ttf"), 14)
frames = {}
report = []
for case in cases:
    style, mode, name = case["style"], case["mode"], case["name"]
    prefix = ROOT / f"artifacts/native-item-rich-{style}-{mode}-{name}"
    native = json.loads(prefix.with_suffix(".json").read_text(encoding="utf-8"))
    assert native["all_assertions_completed"] is True
    assert native["reference_sha256"] == digest, "stale native/source evidence"
    assert (native["style"], native["mode"], native["case"]) == (style, mode, name)
    expected = case["phases"][0]["state"]["box"]
    assert all(abs(native["box"][key] - value) < 0.03 for key, value in expected.items()), (style, mode, name)
    actual = Image.open(prefix.with_suffix(".png")).convert("RGB")
    browser = Image.open(ROOT / case["phases"][0]["frame"]).convert("RGB")
    box = (24, 24, 24 + max(1, round(expected["width"])), 24 + max(1, round(expected["height"])))
    delta = ImageChops.difference(actual.crop(box), browser.crop(box))
    mean = sum(ImageStat.Stat(delta).mean) / 3
    report.append({"style": style, "mode": mode, "case": name, "box": native["box"], "mean_rgb_delta": mean})
    frames[(style, mode, name)] = (actual, browser)

def sheet(names, selections, row_height, crop_bottom, output):
    image = Image.new("RGB", (620, 35 + row_height * len(names) * len(selections)), "#f5f6f8")
    draw = ImageDraw.Draw(image)
    draw.text((15, 8), "Current native", fill="#17212b", font=font)
    draw.text((325, 8), "Pinned official browser", fill="#17212b", font=font)
    index = 0
    for name in names:
        for style, mode in selections:
            actual, browser = frames[(style, mode, name)]
            y = 35 + index * row_height
            draw.text((15, y), f"{name} / {style} / {mode}", fill="#526070", font=font)
            image.paste(actual.crop((0, 16, 280, crop_bottom)), (15, y + 22))
            image.paste(browser.crop((0, 16, 280, crop_bottom)), (325, y + 22))
            index += 1
    image.save(ROOT / output)

sheet(["mixed-metrics"], [("nova", "light"), ("nova", "dark"), ("vega", "light"), ("vega", "dark")], 103, 88, "docs/screenshots/item-rich-description-comparison.png")
sheet(["mixed-metrics", "hard-breaks", "empty-second-line", "explicit-height", "colored-spans"], [("nova", "light")], 150, 140, "docs/screenshots/item-line-clamp-comparison.png")
(ROOT / "artifacts/item-rich-layout-comparison.json").write_text(json.dumps({
    "reference_sha256": digest, "cases": report,
    "verification_scope": "initial part bounds; actual unscaled paint evidence",
    "full_raster_parity": False,
}, indent=2) + "\n", encoding="utf-8")
print(f"{len(report)} actual native/browser retained-text bounds matched")
print("Worst mean RGB delta:", max(row["mean_rgb_delta"] for row in report))
