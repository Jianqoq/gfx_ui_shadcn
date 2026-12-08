"""Compare the pinned browser Chart captures with the native DX12 scenes."""
import argparse
from hashlib import sha256
import json
from pathlib import Path


ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts"
FIELDS = ("x", "y", "width", "height")
KINDS = ("bar", "stack", "line", "area", "pie", "radar", "radial")


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def boxes(native, browser):
    if native is None or browser is None:
        assert native is browser
        return 0.0
    return max(abs(actual - browser[key]) for key, actual in zip(FIELDS, native, strict=True))


def pixels(profile, kind, stage):
    from PIL import Image, ImageChops, ImageStat

    stem = f"chart-{profile}-{kind}-{stage}.png"
    with Image.open(ARTIFACTS / f"native-{stem}") as native, Image.open(
        ARTIFACTS / f"browser-{stem}"
    ) as browser:
        assert native.size == browser.size
        difference = ImageChops.difference(native.convert("RGB"), browser.convert("RGB"))
        channels = difference.split()
        largest = ImageChops.lighter(ImageChops.lighter(channels[0], channels[1]), channels[2])
        return {
            "mean_channel_delta": round(sum(ImageStat.Stat(difference).mean) / 3, 5),
            "fraction_over_32": round(sum(largest.histogram()[33:]) / (native.width * native.height), 6),
        }


def main():
    states = []
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            for width in (360, 700):
                profile = f"{style}-{mode}-{width}"
                browser = {row["kind"]: row for row in read_json(ARTIFACTS / f"browser-chart-{profile}.json")}
                for kind in KINDS:
                    native = read_json(ARTIFACTS / f"native-chart-{profile}-{kind}.json")
                    reference = browser[kind]
                    assert native["text"] == reference["hover"]["tooltip"]["text"]
                    error = {
                        "chart": boxes(native["root"], reference["idle"]["root"]),
                        "legend": boxes(native["legend"], reference["idle"]["legend"]),
                        "tooltip": boxes(native["tooltip"], reference["hover"]["tooltip"]),
                    }
                    assert error["chart"] <= 0.52 and error["legend"] <= 0.52, (profile, kind, error)
                    assert error["tooltip"] <= 1.01, (profile, kind, error)
                    states.append({
                        "profile": profile, "kind": kind, "max_box_delta": error,
                        "idle": pixels(profile, kind, "idle"),
                        "hover": pixels(profile, kind, "hover"),
                    })

    result = {
        "chart_cases": len(states),
        "image_pairs": len(states) * 2,
        "largest_logical_box_delta": max(max(case["max_box_delta"].values()) for case in states),
        "largest_mean_channel_delta": max(case[phase]["mean_channel_delta"] for case in states for phase in ("idle", "hover")),
        "cases": states,
    }
    (ARTIFACTS / "chart-comparison.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{result['chart_cases']} cases, {result['image_pairs']} image pairs")
    print(f"Largest box delta: {result['largest_logical_box_delta']:.4f} logical pixels")
    print(f"Largest mean pixel channel delta: {result['largest_mean_channel_delta']:.4f} / 255")


def compare_touch():
    native = read_json(ARTIFACTS / "native-chart-touch.json")
    expected = {(f"{style}-{mode}-{width}", kind)
                for style in ("nova", "vega") for mode in ("light", "dark")
                for width in (360, 700) for kind in KINDS}
    browser = {}
    for profile in {profile for profile, _ in expected}:
        for case in read_json(ARTIFACTS / f"browser-chart-{profile}.json"):
            browser[profile, case["kind"]] = case["touch"]
    assert set(browser) == expected
    cases = []
    for scene in native["scenes"]:
        key = scene["profile"], scene["kind"]
        expected.remove(key)
        reference = browser[key]
        assert reference["application"] and reference["during"] == reference["after"], key
        assert scene["name"] == "Chart tooltip" and scene["read_only"], key
        assert scene["after"] == reference["after"], key
        cases.append({**scene, "browser_role": "application", "browser_during": reference["during"]})
    assert not expected, expected
    source_root = ARTIFACTS.parent
    sources = (
        "Cargo.lock", "src/chart/plot.rs", "src/chart/plot/tooltip_visibility.rs",
        "src/chart/content/tooltip.rs", "tools/windows_touch.cs", "tools/capture_chart_touch.ps1",
        "tools/compare_chart.py", "examples/chart.rs", "reference/chart.tsx",
        "reference/capture-chart.mjs", "reference/chart-deps/package-lock.json",
        "upstream/base/chart.tsx",
    )
    # The watched sources are text. Use their repository line endings on every checkout.
    hashes = {file: sha256((source_root / file).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
              for file in sources}
    result = {"cases": cases, "sources": hashes}
    (ARTIFACTS / "chart-touch-comparison.json").write_text(
        json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n",
    )
    print(f"{len(cases)} matching Chart touch states and Windows UIA read-only values")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--touch", action="store_true")
    (compare_touch if parser.parse_args().touch else main)()
