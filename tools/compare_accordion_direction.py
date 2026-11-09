"""Compare independent official/native Accordion direction scenes, not text-raster parity."""
import json
from pathlib import Path
from png_pixels import read_png

root = Path(__file__).resolve().parents[1] / "artifacts"
maximum = 0.0
boxes = keyboard = states = 0
for style in ("nova", "vega"):
    for mode in ("light", "dark"):
        prefix = f"accordion-direction-{style}-{mode}"
        native = json.loads((root / f"native-{prefix}.json").read_text(encoding="utf-8"))
        browser = json.loads((root / f"browser-{prefix}.json").read_text(encoding="utf-8"))
        assert len(native) == len(browser) == 7, (style, mode, "missing live state")
        for actual, expected in zip(native, browser):
            assert actual["phase"] == expected["phase"] and actual["status"] == expected["status"]
            assert actual["keys"] == expected["keys"], (style, mode, actual["phase"], "keyboard")
            observed = {entry["id"]: entry["box"] for entry in actual["boxes"]}
            authored = {
                entry["id"]: entry["box"]
                for entry in expected["boxes"]
                if not entry["id"].startswith("icon-")
            }
            assert len(observed) == len(actual["boxes"]), "duplicate native automation ID"
            assert observed.keys() == authored.keys(), (style, mode, actual["phase"], observed.keys() ^ authored.keys())
            for name, bounds in authored.items():
                delta = max(abs(observed[name][axis] - bounds[axis]) for axis in ("x", "y", "width", "height"))
                assert delta < .04, (style, mode, actual["phase"], name, observed[name], bounds)
                maximum = max(maximum, delta)
                boxes += 1
            for implementation in ("native", "browser"):
                size, _ = read_png(root / f"{implementation}-{prefix}-{actual['phase']}.png")
                assert size == (640, 620), (implementation, style, mode, size)
            states += 1
            keyboard += len(expected["keys"])
print(f"Accordion direction: {states} live states, {boxes} matching boxes; max delta {maximum:.8f}px; {keyboard} matching keyboard checks")
