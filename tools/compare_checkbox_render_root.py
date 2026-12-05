"""Compare the solid fill and border of authored Checkbox roots in native captures."""

import argparse
import json
from pathlib import Path

from png_pixels import read_png


def compare(directory):
    receipt = directory / "summary.json"
    report = json.loads(receipt.read_text(encoding="utf-8"))
    assert report["nativeExecutable"], "Native executable provenance is required"
    samples = []
    for scene in report["scenes"]:
        captures = directory / (scene["style"] + "-" + scene["mode"])
        assert scene["native"]["bounds"] == scene["browser"]["bounds"]
        for phase in ("initial", "native-child", "mixed", "disabled-root"):
            browser_size, browser = read_png(captures / f"browser-{phase}.png")
            native_size, native = read_png(captures / f"native-{phase}.png")
            assert browser_size == native_size == (244, 118)
            for name, bounds in zip(("button", "container"), scene["browser"]["bounds"][:2], strict=True):
                x, y, width, height = map(round, bounds)
                assert (width, height) == (16, 16)
                for point, (dx, dy) in (("border", (8, 0)), ("fill", (4, 6))):
                    expected, actual = browser(x + dx, y + dy), native(x + dx, y + dy)
                    delta = max(abs(first - second) for first, second in zip(expected, actual, strict=True))
                    samples.append(dict(style=scene["style"], mode=scene["mode"], phase=phase,
                                        root=name, point=point, browser=expected, native=actual,
                                        maxChannelDelta=delta))
    count = len(samples)
    assert count == 64
    delta = max(sample["maxChannelDelta"] for sample in samples)
    report.update(samplePairs=count, maxChannelDelta=delta, samples=samples)
    receipt.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8", newline="\n")
    assert delta <= 1, [sample for sample in samples if sample["maxChannelDelta"] > 1]
    print(f"{count} authored Checkbox fill/border samples, maximum channel delta {delta}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    compare(parser.parse_args().directory)
