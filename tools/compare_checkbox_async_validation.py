"""Measure matching Checkbox paint at the three validation checkpoints."""

import argparse
import json
from pathlib import Path

from compare_checkbox_paint import delta, samples
from png_pixels import read_png


def measure(directory):
    receipt = directory / "summary.json"
    report = json.loads(receipt.read_text(encoding="utf-8"))
    assert report["nativeExecutable"] and report["total"] == 64 and not report["mismatches"]
    solid, crops = [], []
    for profile in report["profiles"]:
        theme = profile["style"] + "-" + profile["mode"]
        for state in profile["states"]:
            phase = state["phase"]
            name = f"{theme}/browser-{phase}.png"
            if name not in report["frameHashes"]:
                continue
            web_size, web = read_png(directory / name)
            native_size, native = read_png(directory / theme / f"native-{phase}.png")
            assert web_size == native_size == (260, 130)
            for item in state["items"]:
                x, y, width, height = map(round, item["bounds"])
                assert (width, height) == (16, 16)
                checked = item["checked"] == "true"
                a, b = samples(web, x, y, checked), samples(native, x, y, checked)
                solid.extend(delta(a[point], b[point]) for point in a)
                crops.append(max(
                    delta(web(px, py), native(px, py))
                    for px in range(x - 4, x + 20) for py in range(y - 4, y + 20)
                ))
    assert len(solid) == 84 and len(crops) == 24
    report["paint"] = dict(solidSamples=len(solid), maxSolidDelta=max(solid),
                           checkboxCrops=len(crops), maxCheckboxDelta=max(crops))
    receipt.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"{len(solid)} solid points (max delta {max(solid)}), "
          f"{len(crops)} checkbox crops (max delta {max(crops)})")
    assert max(solid) <= 2, "Checkbox solid paint differs at an async validation checkpoint"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    measure(parser.parse_args().directory)