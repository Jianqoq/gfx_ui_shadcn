"""Compare the authored Avatar roots' fallback fill and decoded image paint."""
from pathlib import Path

from PIL import Image


ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts" / "avatar-loading"
POINTS = {
    "fallback": ((20, 5), (9, 20), (20, 34)),
    "image": ((20, 6), (20, 18), (20, 32), (13, 20), (27, 20)),
}

samples = 0
for style in ("nova", "vega"):
    for mode in ("light", "dark"):
        for phase, points in POINTS.items():
            name = f"authored-{style}-{mode}-{phase}.png"
            with (
                Image.open(ARTIFACTS / f"browser-{name}") as reference,
                Image.open(ARTIFACTS / f"native-{name}") as actual,
            ):
                assert reference.size == (96, 40), (name, reference.size)
                scale = actual.width / 360
                assert abs(actual.height - 160 * scale) <= 1, (name, actual.size)
                browser, native = reference.convert("RGB"), actual.convert("RGB")
                for x, y in points:
                    # The native window has a 24px inset. The browser screenshot is already cropped.
                    native_point = (int((x + 24.5) * scale), int((y + 24.5) * scale))
                    observed, expected = native.getpixel(native_point), browser.getpixel((x, y))
                    assert observed == expected, (name, (x, y), observed, expected)
                    samples += 1

print(f"Authored Avatar roots: {samples} exact native/Chromium fill and portrait samples")
