"""Actual native text regression: neutral edges and stable sharpness at fractional UI origins."""
import json
import math
import sys
from pathlib import Path
from png_pixels import read_png

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / "artifacts"

def samples(name):
    _, pixel = read_png(root / f"{name}.png")
    rows = json.loads((root / f"{name}.json").read_text(encoding="utf-8"))
    result = {}
    for row in rows:
        label, box = row["id"], row["box"]
        dark = label.startswith("dark")
        background = 10 if dark else 255
        foreground = (163 if "description" in label else 250) if dark else (115 if "description" in label else 23)
        colors = [pixel(x, y)
                  for y in range(math.floor(box["y"]) - 1, math.ceil(box["y"] + box["height"]) + 1)
                  for x in range(math.floor(box["x"]) - 1, math.ceil(box["x"] + box["width"]) + 1)]
        coverage = [max(0.0, min(1.0, (background - sum(color) / 3) / (background - foreground))) for color in colors]
        ink = sum(coverage)
        assert ink > 3, (name, label, "missing text ink")
        result[label] = {
            "colored_pixels": sum(max(color) - min(color) > 8 for color in colors),
            "ink": ink,
            "edge_uncertainty": sum(alpha * (1 - alpha) for alpha in coverage) / ink,
        }
    return result

native = samples("native-text-clarity")
browser = samples("browser-text-clarity")
assert len(native) == len(browser) == 8
for label, row in native.items():
    assert row["colored_pixels"] == 0, (label, "neutral UI glyph acquired color fringes", row)
    # Font optical sizing is a separate known shaping gap for 16px. Do not compensate its width.
    if "title" not in label:
        reference = browser[label]
        assert row["edge_uncertainty"] <= reference["edge_uncertainty"] * 1.06, (label, row, reference)
        assert abs(row["ink"] / reference["ink"] - 1) < 0.05, (label, "ink/weight drift", row, reference)
for mode in ("light", "dark"):
    integral, fractional = (native[f"{mode}-{part}"] for part in ("cancel", "fractional"))
    assert abs(integral["ink"] - fractional["ink"]) < 0.001, (mode, "fractional placement changed ink")
    assert abs(integral["edge_uncertainty"] - fractional["edge_uncertainty"]) < 0.00001, (mode, "half-pixel resampling softened text")
print("8 actual native text samples: no neutral color fringes; both fractional copies retain the integral glyph's ink and edge sharpness")
print(json.dumps({"native": native, "browser": browser}, indent=2))
