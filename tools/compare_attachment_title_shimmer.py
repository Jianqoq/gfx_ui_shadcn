"""Compare the moving title gradient from captured official and native windows."""
from pathlib import Path
from statistics import median

from png_pixels import read_png

CASES = (
    "nova-light-ltr", "vega-dark-rtl", "nova-dark-reduce", "vega-light-reduce",
)
PHASES = ("before", "early", "middle", "late", "processing", "after")
REGIONS = ((20, 84, (150, 10, 20)), (224, 288, (20, 25, 170)))
ICON = (30, 150, 60)
BASE_LUMA = 132


def channel_delta(a, b):
    return max(abs(x - y) for x, y in zip(a, b, strict=True))


def luma(color):
    return sum(color) / len(color)


def load_case(directory, engine, case):
    frames = {
        phase: read_png(directory / f"{engine}-{case}-{phase}.png")
        for phase in PHASES
    }
    (width, height), before = frames["before"]
    scale = width / 300
    assert abs(height - 24 * scale) <= 1, (engine, case, width, height)
    assert all(size == (width, height) for size, _ in frames.values())
    samples = [
        [
            (x, y)
            for x in range(round(lo * scale), round(hi * scale))
            for y in range(height)
            if channel_delta(before(x, y), color) <= 20
        ]
        for lo, hi, color in REGIONS
    ]
    assert all(len(band) >= 30 for band in samples), (engine, case, "authored glyph", list(map(len, samples)))

    reduced = case.endswith("reduce")
    for phase, (_, pixel) in frames.items():
        assert channel_delta(pixel(round(150 * scale), round(12 * scale)), ICON) <= 1, (
            engine, case, phase, "SVG foreground"
        )
        for band in samples:
            if phase in ("before", "after") or reduced:
                # Chromium can reraster after switching active style. Its color should still match.
                drift = median(channel_delta(before(x, y), pixel(x, y)) for x, y in band)
                assert drift <= 5, (engine, case, phase, "authored glyph", drift)
            else:
                chroma = median(max(pixel(x, y)) - min(pixel(x, y)) for x, y in band)
                assert chroma <= 3, (engine, case, phase, "gradient replaced span ink", chroma)

    if reduced:
        return []
    late = frames["late"][1]
    processing = frames["processing"][1]
    assert all(late(x, y) == processing(x, y) for band in samples for x, y in band), (
        engine, case, "processing reset the cycle"
    )
    middle = frames["middle"][1]
    background = luma(before(1, 1))
    assert background == (10 if "-dark-" in case else 255), (engine, case, background)
    # The middle frame leaves the two sampled bands at the authored base color. Chromium
    # and native rasterize glyph edges differently, so recover the underlying paint gain
    # from the very same pixel against its base-frame coverage.
    contrast = abs(BASE_LUMA - background)
    covered = [
        [
            (x, y, base, contrast / abs(base - background))
            for x, y in band
            if abs((base := luma(middle(x, y))) - background) >= 0.9 * contrast
        ]
        for band in samples
    ]
    assert all(len(band) >= 24 for band in covered), (engine, case, "glyph coverage")
    profiles = []
    for phase in ("early", "late"):
        pixel = frames[phase][1]
        profiles.append([
            round(median((luma(pixel(x, y)) - base) * correction for x, y, base, correction in band), 2)
            for band in covered
        ])
    left_index = int(case.endswith("rtl"))
    assert profiles[left_index][0] > 35 and abs(profiles[left_index][1]) <= 4, (engine, case, profiles)
    assert profiles[1 - left_index][1] > 35 and abs(profiles[1 - left_index][0]) <= 4, (engine, case, profiles)
    return profiles


def main():
    directory = Path(__file__).resolve().parents[1] / "artifacts/attachment-title-shimmer"
    for case in CASES:
        browser = load_case(directory, "browser", case)
        native = load_case(directory, "native", case)
        for expected, actual in zip(browser, native, strict=True):
            assert channel_delta(expected, actual) <= 13, (case, "lightness difference", expected, actual)
        print(f"{case}: source {browser}, native {native}; restored glyphs and SVG match")


if __name__ == "__main__":
    main()
