"""Compare source/native Accordion parts, retained interaction and authored inner paint."""
import json
from pathlib import Path
from png_pixels import read_png

root = Path(__file__).resolve().parents[1] / "artifacts"
maximum = 0.0
states = boxes = paint_samples = 0
for style in ("nova", "vega"):
    for mode in ("light", "dark"):
        prefix = f"accordion-style-{style}-{mode}"
        native = json.loads((root / f"native-{prefix}.json").read_text(encoding="utf-8"))
        browser = json.loads((root / f"browser-{prefix}.json").read_text(encoding="utf-8"))
        assert native["steps"] == browser["steps"]
        assert len(native["states"]) == len(browser["states"]) == 7
        for actual, expected in zip(native["states"], browser["states"]):
            phase = actual["phase"]
            assert phase == expected["phase"]
            observed = {n["id"]: n["box"] for n in actual["boxes"]}
            reference = {n["id"]: n["box"] for n in expected["boxes"]}
            assert observed.keys() == reference.keys(), (style, mode, phase, observed.keys() ^ reference.keys())
            for name, rect in reference.items():
                delta = max(abs(observed[name][key] - rect[key]) for key in ("x", "y", "width", "height"))
                assert delta < .04, (style, mode, phase, name, observed[name], rect)
                maximum = max(maximum, delta)
                boxes += 1
            size, source_pixel = read_png(root / f"browser-{prefix}-{phase}.png")
            nsize, native_pixel = read_png(root / f"native-{prefix}-{phase}.png")
            assert size == nsize == (760, 580)
            if "inner" in reference:
                node = next(n for n in expected["boxes"] if n["id"] == "inner")
                padding = "12px" if phase in ("initial", "retained") else "28px"
                assert node["padding"] == {"left": padding, "right": padding, "top": "6px", "bottom": "4px"}
                inner = reference["inner"]
                for x in (round(inner["x"] + 8), round(inner["x"] + inner["width"] / 2), round(inner["x"] + inner["width"] - 8)):
                    for y in (round(inner["y"] + 2), round(inner["y"] + inner["height"] - 2)):
                        a, e = native_pixel(x, y), source_pixel(x, y)
                        assert max(abs(a - b) for a, b in zip(a, e)) <= 2, (style, mode, phase, x, y, a, e)
                        paint_samples += 1
            states += 1
print(f"Accordion part styles: {states} states, {boxes} matching boxes; max delta {maximum:.8f}px; 16 matching interaction outcomes")
print(f"Authored inner background: {paint_samples} matching RGB samples")
