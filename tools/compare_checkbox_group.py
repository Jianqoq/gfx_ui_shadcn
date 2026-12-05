"""Compare native CheckboxGroup resting paint against its Chromium captures."""

import argparse
from hashlib import sha256
import json
from pathlib import Path

from compare_checkbox_paint import delta, samples
from png_pixels import read_png


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def compare(directory):
    receipt = directory / "summary.json"
    report = json.loads(receipt.read_text(encoding="utf-8"))
    assert report["nativeExecutable"] and report["statePairs"] and not report["mismatches"]
    solid = []
    crops = []
    frames = {}
    for scene in report["scenes"]:
        profile = scene["style"] + "-" + scene["mode"]
        for state in scene["browser"]:
            phase = state["phase"]
            browser = directory / profile / f"browser-{phase}.png"
            native = directory / profile / f"native-{phase}.png"
            if not browser.is_file():
                assert not native.is_file()
                continue
            web_size, web_pixels = read_png(browser)
            native_size, native_pixels = read_png(native)
            assert web_size == native_size == (200, 122)
            for file in (browser, native):
                frames[file.relative_to(directory).as_posix()] = digest(file)
            for item in state["items"]:
                x, y, width, height = map(round, item["bounds"])
                assert (width, height) == (16, 16)
                checked = item["checked"] != "false"
                expected = samples(web_pixels, x, y, checked)
                actual = samples(native_pixels, x, y, checked)
                for point, color in expected.items():
                    solid.append(dict(profile=profile, phase=phase, item=item["id"],
                                      point=point, delta=delta(color, actual[point])))
                distances = [
                    delta(web_pixels(px, py), native_pixels(px, py))
                    for px in range(x - 4, x + 20) for py in range(y - 4, y + 20)
                ]
                crops.append(dict(profile=profile, phase=phase, item=item["id"],
                                  maxDelta=max(distances), pixelsAboveTwo=sum(d > 2 for d in distances)))
    assert len(frames) == 40 and len(crops) == 120
    mismatches = [sample for sample in solid if sample["delta"] > 2]
    report.update(frameHashes=frames, samplePairs=len(solid),
                  maxSolidDelta=max(sample["delta"] for sample in solid),
                  fullCrops=crops, maxCropDelta=max(crop["maxDelta"] for crop in crops),
                  paintMismatches=mismatches)
    receipt.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"{report['statePairs']} matching state pairs, {len(solid)} solid paint samples "
          f"(max delta {report['maxSolidDelta']}), {len(crops)} complete crops "
          f"(max delta {report['maxCropDelta']})")
    if mismatches:
        print(json.dumps(mismatches[:15], indent=2))
        return 1
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    raise SystemExit(compare(parser.parse_args().directory))