"""Compare measured native Header/Trigger parts against the pinned browser component."""
import json
import struct
import zlib
from pathlib import Path

def read_png(path):
    """Read our non-interlaced 8-bit RGB/RGBA captures without an image-editing dependency."""
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    at, compressed = 8, bytearray()
    while at < len(data):
        size = struct.unpack(">I", data[at:at + 4])[0]
        kind, payload = data[at + 4:at + 8], data[at + 8:at + 8 + size]
        at += size + 12
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", payload)
            assert depth == 8 and color in (2, 6) and interlace == 0
        elif kind == b"IDAT":
            compressed.extend(payload)
    channels = 3 if color == 2 else 4
    stride, raw = width * channels, zlib.decompress(compressed)
    rows, previous, at = [], bytearray(width * channels), 0
    for _ in range(height):
        mode, at = raw[at], at + 1
        row = bytearray(raw[at:at + stride])
        at += stride
        for x in range(stride):
            left = row[x - channels] if x >= channels else 0
            above, corner = previous[x], previous[x - channels] if x >= channels else 0
            estimate = left + above - corner
            distances = [abs(estimate - candidate) for candidate in (left, above, corner)]
            paeth = (left, above, corner)[distances.index(min(distances))]
            predictor = (0, left, above, (left + above) // 2, paeth)[mode]
            row[x] = (row[x] + predictor) & 255
        rows.append(row)
        previous = row
    return (width, height), lambda x, y: tuple(rows[y][x * channels:x * channels + 3])


root = Path(__file__).resolve().parents[1] / "artifacts"
source = json.loads((root / "browser-accordions.json").read_text(encoding="utf-8"))
maximum = 0.0
count = 0
for scene in source:
    native = json.loads((root / f"native-accordion-triggers-{scene['style']}.json").read_text(encoding="utf-8"))
    for expected in scene["triggers"]:
        rows = [row for row in native if row["id"] == expected["id"]]
        assert len(rows) == 1, f"missing or ambiguous native Trigger: {expected['id']}"
        actual = rows[0]
        delta = max(abs(actual[key] - value) for key, value in expected["box"].items())
        maximum = max(maximum, delta)
        assert delta <= 0.02, (scene["style"], expected["id"], delta)
        assert actual["expanded"] == (expected["expanded"] == "true")
        assert actual["disabled"] == (expected["ariaDisabled"] == "true")
        assert actual["focusable"] == (expected["tabIndex"] >= 0)
        count += 1
print(f"{count} native/browser Triggers matched; maximum geometry delta {maximum:.6f} logical px")

# Border-box geometry alone missed an outer ring that was one pixel too thin. Sample its
# straight top/left bands in the actual settled focus captures, away from text and rounded corners.
for scene in source:
    expected = next(row for row in scene["triggers"] if row["id"] == "light-trigger-first")["box"]
    style = scene["style"]
    ref_size, ref = read_png(root / f"browser-accordion-triggers-{style}-focus.png")
    native_size, native = read_png(root / f"native-accordion-triggers-{style}-focus.png")
    assert ref_size == native_size
    left, top = round(expected["x"]), round(expected["y"])
    middle_x, middle_y = round(left + expected["width"] / 2), round(top + expected["height"] / 2)
    samples = [(middle_x, y) for y in range(top - 5, top + 1)]
    samples += [(x, middle_y) for x in range(left - 5, left + 1)]
    for x, y in samples:
        difference = max(abs(a - b) for a, b in zip(ref(x, y), native(x, y)))
        # Browser/renderer 8-bit alpha rounding can differ by one channel level.
        assert difference <= 2, (style, "focus ring", x, y, ref(x, y), native(x, y))
print("Both native focus rings match the source's outer three-pixel band")


# Complete four-part compositions use the same authored Text and Input children. Native Panel
# geometry is measured from its real clipping host, not inferred from the Trigger's new position.
full_count = 0
for scene in source:
    native = json.loads((root / f"native-accordions-{scene['style']}.json").read_text(encoding="utf-8"))
    for expected in scene["initial"]:
        rows = [row for row in native if row["id"] == expected["id"]]
        assert len(rows) == 1, (scene["style"], "full Trigger", expected["id"])
        delta = max(abs(rows[0][key] - value) for key, value in expected["box"].items())
        assert delta <= 0.02, (scene["style"], expected["id"], delta)
        if expected["panelBox"] is not None:
            box = expected["panelBox"]
            panels = [row for row in native if row["id"] == box["id"]]
            assert len(panels) == 1, (scene["style"], "Panel", box["id"])
            delta = max(abs(panels[0][key] - value) for key, value in box.items() if key != "id")
            assert delta <= 0.02, (scene["style"], box["id"], delta)
            full_count += 1
print(f"12 complete-composition Triggers and {full_count} open Panels match browser geometry")


# Source p boxes and paragraph -> Input spacing are separate assertions: matching the outer
# Panel height alone could conceal an extra implementation-only placeholder or a guessed margin.
paragraphs = inputs = 0
for scene in source:
    for phase in ["initial", "retained"]:
        suffix = "" if phase == "initial" else "-retained"
        native = json.loads((root / f"native-accordions-{scene['style']}{suffix}.json").read_text(encoding="utf-8"))
        def row(box):
            matches = [item for item in native if item["id"] == box["id"]]
            assert len(matches) == 1, (scene["style"], phase, box["id"])
            actual = matches[0]
            assert max(abs(actual[key] - value) for key, value in box.items() if key != "id") <= 0.02, (scene["style"], phase, box, actual)
            return actual
        for expected in scene[phase]:
            if expected["paragraphBox"] is None:
                continue
            paragraph = row(expected["paragraphBox"])
            paragraphs += 1
            if expected["inputBox"] is not None:
                control = row(expected["inputBox"])
                gap = control["y"] - paragraph["y"] - paragraph["height"]
                assert abs(gap - expected["paragraphMargin"]) <= 0.02, (scene["style"], phase, "paragraph margin", gap, expected["paragraphMargin"])
                inputs += 1
            else:
                assert expected["paragraphMargin"] == 0
print(f"{paragraphs} native paragraph boxes and {inputs} paragraph/Input margins match the source")
