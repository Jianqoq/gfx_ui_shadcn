"""Actual native Card geometry and structural paint against the pinned installed browser source."""
import json
import sys
from pathlib import Path
from png_pixels import read_png
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1]/"artifacts"
source=json.loads((root/"browser-cards.json").read_text(encoding="utf-8"))
boxes=0;maximum=0.0;samples=0;anchors=0;spacing_boxes=0;query_boxes=0

def compare_box(style, group, identifier, actual, expected):
    delta = max(abs(actual[key] - value) for key, value in expected.items())
    assert delta < 0.03, (style, group, identifier, delta)
    return delta

def spacing_samples(rows):
    points = []
    for mode in ("light", "dark"):
        sheet = rows[f"{mode}-spacing-sheet"]["box"]
        left, top = int(sheet["x"]), int(sheet["y"])
        right = int(sheet["x"] + sheet["width"])
        bottom = int(sheet["y"] + sheet["height"])
        points.extend([(left + 1, top + 2), (right - 2, top + 2),
                       (left + 1, bottom - 2), (right - 2, bottom - 2)])
    return points

def compare_pixels(points, actual, expected, label):
    for x, y in points:
        a, b = actual(x, y), expected(x, y)
        assert max(abs(v - w) for v, w in zip(a, b)) <= 2, (label, x, y, a, b)
    return len(points)

for scene in source:
    style,group=scene["style"],scene["group"]
    native=json.loads((root/f"native-cards-{style}-{group}.json").read_text(encoding="utf-8"))
    actual={row["id"]:row for row in native};expected={row["id"]:row for row in scene["rows"]}
    assert actual.keys()<=expected.keys(),(style,group,"unexpected native automation nodes")
    for identifier,row in expected.items():
        b=row["box"]
        if b["width"]==0 or b["height"]==0:continue
        assert identifier in actual,(style,group,identifier,"missing native part")
        maximum=max(maximum,compare_box(style,group,identifier,actual[identifier]["box"],b))
        if identifier.endswith(("-title","-description","-header","-content","-footer","-action")):
            assert actual[identifier]["heading"] is None,(style,group,identifier,"invented heading")
        boxes+=1
    if group in ("inline", "direction"):
        links = json.loads((root / f"native-cards-{style}-{group}-anchors.json").read_text(encoding="utf-8"))
        source_links = scene[group]
        assert links["keyboard"] and links["keyboard"] == source_links["keyboard"], (style, group, "keyboard")
        actual_anchors = {anchor["id"]: anchor for anchor in links["anchors"]}
        assert actual_anchors.keys() == {anchor["id"] for anchor in source_links["anchors"]}
        for anchor in source_links["anchors"]:
            node = actual_anchors[anchor["id"]]
            assert (node["name"], node["href"]) == (anchor["name"], anchor["href"]), (style, node)
            maximum = max(maximum, compare_box(style, group, anchor["id"], node["box"], anchor["box"]))
            anchors += 1
    size,reference=read_png(root/f"browser-cards-{style}-{group}.png")
    native_size,paint=read_png(root/f"native-cards-{style}-{group}.png");assert size==native_size==(1040,1000)
    # Straight outside ring and border/background samples avoid glyph and rounded-edge raster
    # differences. They still catch layout-consuming rings, lost Vega shadows and tinted interiors.
    if group == "spacing":
        actual_phases = json.loads(
            (root / f"native-cards-{style}-spacing-phases.json").read_text(encoding="utf-8")
        )
        samples += compare_pixels(spacing_samples(expected), paint, reference, (style, "spacing"))
        for current, source_phase in zip(actual_phases, scene["spacing"], strict=True):
            name = source_phase["name"]
            assert current["name"] == name
            native_rows = {row["id"]: row for row in current["boxes"]}
            source_rows = {row["id"]: row for row in source_phase["boxes"]}
            for identifier, row in source_rows.items():
                maximum = max(maximum, compare_box(
                    style, name, identifier, native_rows[identifier]["box"], row["box"],
                ))
                spacing_boxes += 1
            if name == "both-32":
                browser_size, browser_pixels = read_png(root / f"browser-cards-{style}-spacing-32.png")
                dx12_size, dx12_pixels = read_png(root / f"native-cards-{style}-spacing-32.png")
                assert browser_size == dx12_size == size
                samples += compare_pixels(
                    spacing_samples(source_rows), dx12_pixels, browser_pixels, (style, name),
                )
    if group == "containment":
        phases = json.loads(
            (root / f"native-cards-{style}-containment-phases.json").read_text(encoding="utf-8")
        )
        for current, baseline in zip(phases, scene["containment"], strict=True):
            name = baseline["name"]
            assert current["name"] == name
            current_pixels, baseline_pixels = paint, reference
            if name == "compact":
                browser_size, baseline_pixels = read_png(root / f"browser-cards-{style}-containment-compact.png")
                native_size, current_pixels = read_png(root / f"native-cards-{style}-containment-compact.png")
                assert native_size == browser_size == size
            for row, expected_row in zip(current["boxes"], baseline["boxes"], strict=True):
                assert row["id"] == expected_row["id"]
                assert row["outerWidth"] == expected_row["outerWidth"]
                assert row["inlineSize"] == expected_row["inlineSize"]
                box = expected_row["box"]
                maximum = max(maximum, compare_box(style, name, row["id"], row["box"], box))
                query_boxes += 1
                if name != "restored":
                    points = [(int(box["x"] + box["width"] / 2), int(box["y"] + box["height"] / 2))]
                    samples += compare_pixels(points, current_pixels, baseline_pixels, (style, name, row["id"]))
    if group not in ("composition", "attributes", "inline"):
        continue
    for mode in ("light", "dark"):
        if group == "composition":
            card = expected[f"{mode}-default"]["box"]
            footer = expected[f"{mode}-default-footer"]["box"]
            x, y = int(card["x"]), int(card["y"]) + 40
            right = int(card["x"] + card["width"])
            points = [(x - 1, y), (right, y), (x + 4, y),
                      (int(footer["x"] + footer["width"] - 30), int(footer["y"]) + 10)]
            if style == "vega":
                points.append((x + 100, int(card["y"] + card["height"]) + 2))
        elif group == "attributes":
            card = expected[f"{mode}-effective-small"]["box"]
            footer = expected[f"{mode}-renamed-footer"]["box"]
            points = [(int(card["x"]) + 5, int(card["y"]) + 32),
                      (int(footer["x"] + footer["width"] - 30), int(footer["y"] + footer["height"] / 2))]
        else:
            image = expected[f"{mode}-literal-image"]["box"]
            left, top = int(image["x"]), int(image["y"])
            right = int(image["x"] + image["width"])
            bottom = int(image["y"] + image["height"])
            points = [(left + 1, top + 1), (right - 2, top + 1),
                      (left + 1, bottom - 2), (right - 2, bottom - 2),
                      ((left + right) // 2, (top + bottom) // 2)]
        samples += compare_pixels(points, paint, reference, (style, mode, group))
print(f"{boxes} Card boxes, {anchors} inline anchors, {spacing_boxes} live spacing boxes and {query_boxes} query boxes match")
print(f"Max difference {maximum:.6f}px; {samples} structural paint samples match")
