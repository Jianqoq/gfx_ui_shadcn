"""Compare the captured Scroll Area focus ring around its perimeter."""
from hashlib import sha256
import json
from pathlib import Path

from png_pixels import read_png


ROOT = Path(__file__).resolve().parent.parent
ARTIFACTS = ROOT / "artifacts"
PHASES = ("initial", "focus-0", "focus-30", "focus-75", "focus-150",
          "blur-0", "blur-75", "blur-150", "pointer")
CURVE = "cubic-bezier(0.4, 0, 0.2, 1)"


def read_pair(style, mode):
    paths = {
        source: ARTIFACTS / f"scroll-area-focus-ring-{source}-{style}-{mode}.json"
        for source in ("native", "browser")
    }
    native = json.loads(paths["native"].read_bytes())
    browser = json.loads(paths["browser"].read_bytes())
    for rows in (native, browser["reports"]):
        assert tuple(row["phase"] for row in rows) == PHASES
    return native, browser


def pixel_reader(row):
    size, pixel = read_png(ROOT / row["frame"])
    assert size == (540, 320), (row["frame"], size)
    return pixel


def pixels_in(boxes):
    for left, top, right, bottom in boxes:
        for y in range(top, bottom):
            for x in range(left, right):
                yield x, y


def compare_ring(actual, source):
    x, y, width, height = actual["viewport"]
    assert all(c == int(c) for c in (x, y, width, height)), actual
    x, y, width, height = map(int, (x, y, width, height))
    right, bottom = x + width, y + height
    cx, cy = x + width // 2, y + height // 2
    # Four pixels outside the border box detect any paint beyond the 3px spread.
    bands = (
        (x + 10, y - 4, right - 10, y),
        (right, y + 10, right + 4, bottom - 10),
        (x + 10, bottom, right - 10, bottom + 4),
        (x - 4, y + 10, x, bottom - 10),
    )
    # The border radius is 8px. This covers both the ring and the underlying curved border.
    corner_patches = [
        (u - 10, v - 10, u + 10, v + 10)
        for u in (x, right) for v in (y, bottom)
    ]
    native_pixel, browser_pixel = pixel_reader(actual), pixel_reader(source)

    def compare(boxes):
        deltas = []
        for px, py in pixels_in(boxes):
            n, b = native_pixel(px, py), browser_pixel(px, py)
            deltas.append(max(abs(a - b) for a, b in zip(n, b, strict=True)))
        return dict(pixels=len(deltas), max_channel_delta=max(deltas))

    def center(pixel):
        return [
            [pixel(cx, y - d) for d in range(1, 5)],
            [pixel(right + d, cy) for d in range(4)],
            [pixel(cx, bottom + d) for d in range(4)],
            [pixel(x - d, cy) for d in range(1, 5)],
        ]

    return dict(
        straight=compare(bands),
        rounded=compare(corner_patches),
        browser=center(browser_pixel),
        native=center(native_pixel),
    )


def main():
    results = []
    browser_versions = set()
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            native, browser = read_pair(style, mode)
            browser_versions.add(browser["browser"])
            for actual, source in zip(native, browser["reports"], strict=True):
                phase = source["phase"]
                focus_visible = phase.startswith("focus-")
                assert actual["focused"] == source["focused"] == (focus_visible or phase == "pointer")
                assert actual["viewport"] == source["viewport"], (actual, source)
                assert source["focus_visible"] == focus_visible
                assert source["outline"] == ["none", "1px" if focus_visible else "3px"]
                assert source["easing"] == CURVE
                assert source["duration_ms"] == (150 if "-" in phase else None)
                results.append(dict(
                    style=style, mode=mode, phase=phase, browser_shadow=source["shadow"],
                    **compare_ring(actual, source),
                    frame_hashes={
                        engine: sha256((ROOT / row["frame"]).read_bytes()).hexdigest()
                        for engine, row in (("browser", source), ("native", actual))
                    },
                ))
    assert len(browser_versions) == 1
    output = dict(
        browser=browser_versions.pop(),
        dpi=96,
        windows=4,
        frames=len(results),
        pixel_pairs={
            group: sum(row[group]["pixels"] for row in results)
            for group in ("straight", "rounded")
        },
        max_channel_delta={
            group: max(row[group]["max_channel_delta"] for row in results)
            for group in ("straight", "rounded")
        },
        center_samples_order="top, right, bottom, left; closest to farthest",
        reports=results,
    )
    (ARTIFACTS / "scroll-area-focus-ring-comparison.json").write_text(
        json.dumps(output, indent=2) + "\n", encoding="utf-8",
    )
    print(output["frames"], "frames;", output["pixel_pairs"], "pixel pairs")
    print("Maximum channel deltas", output["max_channel_delta"])
    # Keep the 8-bit compositor quantization visible without accepting a larger paint shift.
    if max(output["max_channel_delta"].values()) > 2:
        raise SystemExit("Focus ring differs by more than two RGB code values")


if __name__ == "__main__":
    main()
