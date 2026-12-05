"""Measure checkbox paint and field error text from actual Chromium and DX12 captures."""

import argparse
from hashlib import sha256
import json
from pathlib import Path

from compare_checkbox_paint import delta, samples
from png_pixels import read_png


def measure(directory, controls=4):
    receipt = directory / "browser.json"
    report = json.loads(receipt.read_text(encoding="utf-8"))
    assert report["nativeExecutable"] and report["total"] and not report["mismatches"]
    frames = {}
    solid = []
    crops = []
    errors = []
    for scene in report["profiles"]:
        profile = "-".join(scene[axis] for axis in ("style", "mode", "validation"))
        for state in scene["states"]:
            phase = state["phase"]
            browser = directory / profile / f"browser-{phase}.png"
            native = directory / profile / f"native-{phase}.png"
            if not browser.is_file():
                assert not native.is_file()
                continue
            web_size, web = read_png(browser)
            native_size, actual = read_png(native)
            assert web_size == native_size == (304, 162)
            for file in (browser, native):
                frames[file.relative_to(directory).as_posix()] = sha256(file.read_bytes()).hexdigest()
            for item in state["inputs"]:
                x, y, width, height = map(round, item["bounds"])
                assert (width, height) == (16, 16)
                selected = item["ariaChecked"] != "false"
                a = samples(web, x, y, selected)
                b = samples(actual, x, y, selected)
                solid.extend(dict(profile=profile, phase=phase, item=item["id"],
                                  point=point, delta=delta(a[point], b[point])) for point in a)
                region = [
                    delta(web(px, py), actual(px, py))
                    for px in range(x - 4, x + 20) for py in range(y - 4, y + 20)
                ]
                crops.append(dict(profile=profile, phase=phase, item=item["id"],
                                  maxDelta=max(region), pixelsAboveTwo=sum(d > 2 for d in region)))
            if state["errorText"]:
                region = [
                    delta(web(x, y), actual(x, y))
                    for x in range(24, 284) for y in range(50, 113)
                ]
                errors.append(dict(profile=profile, phase=phase, maxDelta=max(region),
                                   meanDelta=round(sum(region) / len(region), 4)))
    assert len(frames) == 120 and len(crops) == 60 * controls
    mismatches = [sample for sample in solid if sample["delta"] > 2]
    report.update(frameHashes=frames, solidSamples=len(solid),
                  maxSolidDelta=max(sample["delta"] for sample in solid),
                  checkboxCrops=crops, maxCheckboxDelta=max(crop["maxDelta"] for crop in crops),
                  errorCrops=errors, maxMeanErrorDelta=max(crop["meanDelta"] for crop in errors),
                  paintMismatches=mismatches)
    (directory / "summary.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"{report['total']} matching states, {len(solid)} solid points "
          f"(max delta {report['maxSolidDelta']}), {len(crops)} checkbox crops "
          f"(max delta {report['maxCheckboxDelta']}), {len(errors)} error regions "
          f"(max mean delta {report['maxMeanErrorDelta']})")
    if mismatches:
        print(json.dumps(mismatches[:12], indent=2))
        return 1
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--controls", default=4, type=int)
    args = parser.parse_args()
    raise SystemExit(measure(args.directory, args.controls))