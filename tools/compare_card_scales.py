"""Compare Card structure and physical edge paint at four explicit device scales."""
import json
from math import ceil, floor
from pathlib import Path

from png_pixels import read_png


def load_png(path):
    try:
        from PIL import Image
    except ImportError:
        return read_png(path)
    with Image.open(path) as source:
        image = source.convert("RGB")
    return image.size, lambda x, y: image.getpixel((x, y))


def cards(path):
    return {
        row["id"]: row["box"]
        for row in json.loads(path.read_text(encoding="utf-8"))
        if row["box"]["width"] > 0 and row["box"]["height"] > 0
    }


def point(box, scale, x, y):
    return floor((box["x"] + x) * scale), floor((box["y"] + y) * scale)


def edge_profile(box, scale, edge, along):
    width, height = box["width"], box["height"]
    if edge in {"top", "bottom"}:
        x, y = point(box, scale, along, 0 if edge == "top" else height)
        return [(x, y + n) for n in range(-4, 5)]
    x, y = point(box, scale, 0 if edge == "left" else width, along)
    return [(x + n, y) for n in range(-4, 5)]


def channel_delta(a, b):
    return max(abs(x - y) for x, y in zip(a, b, strict=True))


def corner_ink(box, scale, x_side, y_side, reference, native):
    width, height = box["width"], box["height"]
    x, y = point(box, scale, x_side * width, y_side * height)
    extent = ceil(19 * scale)
    region = [
        (x + dx, y + dy)
        for dx in (range(-extent, 3) if x_side else range(-2, extent + 1))
        for dy in (range(-extent, 3) if y_side else range(-2, extent + 1))
    ]

    def mask(image):
        return {p for p in region if channel_delta(image(*p), (80, 150, 200)) <= 48}

    a, b = mask(reference), mask(native)
    assert 0 < len(a) < len(region), "the corner must contain both paint and clipping"

    def outside(shape, pixels):
        return sum(
            all((x + dx, y + dy) not in shape for dx in (-1, 0, 1) for dy in (-1, 0, 1))
            for x, y in pixels - shape
        )

    # Raster coverage algorithms can shift the threshold crossing at a curved edge
    # by one physical pixel. This still rejects a squared or differently sized clip.
    return outside(a, b) + outside(b, a)


def compare():
    artifacts = Path(__file__).resolve().parent.parent / "artifacts"
    frame_count = box_count = sample_count = corner_count = 0
    max_layout = max_color = max_shadow_color = 0
    issues = []
    for dpi in (100, 125, 150, 200):
        scale = dpi / 100
        target = int(1040 * scale), int(1000 * scale)
        for style in ("nova", "vega"):
            for group in ("composition", "media", "raster"):
                stem = f"card-scale-{style}-{group}-{dpi}"
                browser_file = artifacts / f"browser-{stem}"
                native_file = artifacts / f"native-{stem}"
                expected, actual = cards(browser_file.with_suffix(".json")), cards(native_file.with_suffix(".json"))
                assert actual.keys() == expected.keys(), (stem, actual.keys() ^ expected.keys())
                for name, box in expected.items():
                    delta = max(abs(value - actual[name][key]) for key, value in box.items())
                    assert delta < 0.03, (stem, name, actual[name], box)
                    max_layout = max(max_layout, delta)
                    box_count += 1
                b_size, browser = load_png(browser_file.with_suffix(".png"))
                n_size, native = load_png(native_file.with_suffix(".png"))
                assert b_size == n_size == target, stem
                frame_count += 1
                for mode in ("light", "dark"):
                    def get(part):
                        return expected[f"{mode}-{part}"]

                    probes = []
                    shadow_probes = []
                    surface_edges = shadow_probes if style == "vega" else probes
                    corners = []
                    if group == "composition":
                        for part in ("default", "small"):
                            box = get(part)
                            surface_edges += edge_profile(box, scale, "top", box["width"] / 2)
                            footer = get(part + "-footer")
                            probes.append(point(footer, scale, footer["width"] - 25, 10))
                    elif group == "media":
                        for part in ("leading", "trailing", "second"):
                            box = get(part + "-image")
                            probes.append(point(box, scale, box["width"] / 2, box["height"] / 2))
                            corners.extend((box, x, int(part == "trailing")) for x in (0, 1))
                    else:
                        surface = get("fractional-surface")
                        leading = get("fractional-image-leading")
                        footer = get("fractional-image-footer")
                        for edge in ("top", "bottom", "left", "right"):
                            along = surface["width" if edge in {"top", "bottom"} else "height"] / 2
                            surface_edges += edge_profile(surface, scale, edge, along)
                        probes += edge_profile(leading, scale, "top", leading["width"] / 2)
                        probes += edge_profile(leading, scale, "left", leading["height"] / 2)
                        probes += edge_profile(footer, scale, "top", footer["width"] / 2)
                        corners.extend((leading, x, 0) for x in (0, 1))

                    # An additional Gaussian shadow is composited at Vega's outer
                    # edge. Preserve an extra 8-bit level there for filter coverage.
                    for points, limit in ((probes, 2), (shadow_probes, 3)):
                        for x, y in points:
                            a, b = native(x, y), browser(x, y)
                            delta = channel_delta(a, b)
                            if delta > limit:
                                issues.append((stem, mode, (x, y), a, b))
                            if limit == 2:
                                max_color = max(max_color, delta)
                            else:
                                max_shadow_color = max(max_shadow_color, delta)
                            sample_count += 1
                    for box, x, y in corners:
                        misses = corner_ink(box, scale, x, y, browser, native)
                        if misses:
                            issues.append((stem, mode, "corner", box, x, y, misses))
                        corner_count += 1
    assert not issues, f"{len(issues)} Card paint differences; first failures:\n" + "\n".join(map(str, issues[:24]))
    print(f"Card scale matrix: {frame_count} frame pairs, {box_count} layout boxes (max {max_layout:.6f}px), "
          f"{sample_count} paint samples (max {max_color} RGB levels, {max_shadow_color} at shadowed edges), "
          f"{corner_count} corner masks")
    report = {
        "frame_pairs": frame_count,
        "layout_boxes": box_count,
        "largest_layout_delta": max_layout,
        "paint_samples": sample_count,
        "largest_channel_delta": max_color,
        "largest_shadow_edge_channel_delta": max_shadow_color,
        "image_corner_masks": corner_count,
    }
    (artifacts / "card-scale-comparison.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8", newline="\n"
    )


if __name__ == "__main__":
    compare()
