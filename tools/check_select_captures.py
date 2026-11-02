"""Check actual closed Select geometry and representative ring/shadow paint against the browser."""
from pathlib import Path
import json
from PIL import Image

root = Path(__file__).resolve().parents[1]
source = json.loads((root / "tests/fixtures/select-browser.json").read_text(encoding="utf-8"))
boxes = samples = 0
for style in ("nova", "vega"):
    browser = next(scene for scene in source if scene["style"] == style)
    expected = {row["id"]: row["box"] for row in browser["boxes"]}
    native = {row["id"]: row["box"] for row in json.loads((root / f"artifacts/native-selects-{style}.json").read_text(encoding="utf-8"))}
    a = Image.open(root / f"artifacts/native-selects-{style}.png").convert("RGB")
    b = Image.open(root / f"artifacts/browser-selects-{style}.png").convert("RGB")
    assert a.size == b.size == (1040, 1100)
    for name in native.keys() & expected.keys():
        assert max(abs(native[name][axis] - expected[name][axis]) for axis in ("x", "y", "width", "height")) < 0.02, (style, name)
        boxes += 1
    for mode in ("light", "dark"):
        for case in ("default", "disabled", "invalid"):
            rect = expected[f"{mode}-{case}-trigger"]
            x, y, w, h = (round(rect[axis]) for axis in ("x", "y", "width", "height"))
            points = [(x + w // 2, y + h + 1)]
            if case == "invalid":
                points.append((x + 2, y - 1))
            for point in points:
                actual, reference = a.getpixel(point), b.getpixel(point)
                assert max(abs(v - r) for v, r in zip(actual, reference)) <= 1, (style, mode, case, point, actual, reference)
                samples += 1
assert boxes == 144
print(f"{boxes} native/browser boxes and {samples} actual ring/shadow samples agree; popup and full raster parity remain unverified")
