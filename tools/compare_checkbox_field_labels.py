"""Measure actual Chromium and DX12 checkbox paint in the Field association capture."""
import argparse
import json
from pathlib import Path

from compare_checkbox_paint import delta, samples
from png_pixels import read_png


def measure(directory):
    receipt = directory / "summary.json"
    report = json.loads(receipt.read_text(encoding="utf-8"))
    assert report["nativeExecutable"] and report["total"] and not report["mismatches"]
    solid = []
    crops = []
    for scene in report["profiles"]:
        profile = "-".join(scene[key] for key in ("style", "mode"))
        for state in scene["states"]:
            phase = state["phase"]
            file = f"browser-{phase}.png"
            if file not in scene["frames"]:
                continue
            browser_size, browser = read_png(directory / profile / file)
            native_size, native = read_png(directory / profile / f"native-{phase}.png")
            assert browser_size == native_size == (378, 208)
            for item in state["controls"]:
                if item["checked"] is None:
                    continue
                x, y, width, height = map(round, item["bounds"])
                assert (width, height) == (16, 16)
                expected = samples(browser, x, y, item["checked"])
                actual = samples(native, x, y, item["checked"])
                for point in expected:
                    solid.append(dict(profile=profile, phase=phase, id=item["id"], point=point,
                                      delta=delta(expected[point], actual[point])))
                region = [
                    delta(browser(px, py), native(px, py))
                    for px in range(x - 4, x + 20) for py in range(y - 4, y + 20)
                ]
                crops.append(dict(profile=profile, phase=phase, id=item["id"],
                                  maxDelta=max(region), pixelsAboveTwo=sum(d > 2 for d in region)))
    assert len(crops) == 36 and solid
    worst = max(point["delta"] for point in solid)
    max_crop = max(crop["maxDelta"] for crop in crops)
    mismatches = [point for point in solid if point["delta"] > 2]
    report.update(solidSamples=len(solid), maxSolidDelta=worst, checkboxCrops=crops,
                  maxCheckboxDelta=max_crop, paintMismatches=mismatches)
    receipt.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"{report['total']} matching associations, {len(solid)} solid samples "
          f"(max delta {worst}), {len(crops)} checkbox crops (max delta {max_crop})")
    if mismatches:
        print(json.dumps(mismatches[:15], indent=2))
    return bool(mismatches)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    raise SystemExit(measure(parser.parse_args().directory))