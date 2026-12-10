"""Compare native optical typography to default source and an optical-none control."""
import argparse
import hashlib
import json
from pathlib import Path

from png_pixels import read_png

REPO = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("directory", nargs="?", type=Path, default=REPO / "artifacts")
args = parser.parse_args()


def reference(suffix, condition):
    path = REPO / f"tests/fixtures/text-style-browser{suffix}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    assert data["condition"] == condition
    assert data["commit"] == json.loads(
        (REPO / "upstream/manifest.json").read_text(encoding="utf-8")
    )["commit"]
    for name, digest in data["sources"].items():
        assert hashlib.sha256((REPO / name).read_bytes()).hexdigest() == digest
    return data, hashlib.sha256(path.read_bytes()).hexdigest()


def delta(actual, expected):
    return max(abs(actual[key] - value) for key, value in expected.items())


def ink_bounds(pixels, box, color):
    columns = [
        x
        for x in range(round(box["x"]), int(box["x"] + box["width"]))
        if any(
            max(abs(a - b) for a, b in zip(pixels(x, y)[:3], color, strict=True)) < 50
            for y in range(round(box["y"]), int(box["y"] + box["height"]))
        )
    ]
    assert columns, (box, color)
    return columns[0], columns[-1] + 1


def widths(image, rows):
    size, pixels = read_png(image)
    assert size == (480, 300)
    result = {}
    for row in rows:
        left, right = ink_bounds(pixels, row["box"], row["color"])
        result[row["part"]] = right - left
    return result


source, digest = reference("", "default-auto")
control, control_digest = reference("-optical-none", "optical-none")
phases = boxes = rows = font_sets = serif_font_sets = 0
maximum = auto_ink_delta = none_ink_delta = 0.
worst_auto = None
auto_ink_by_size = {}
for expected, isolated in zip(source["reports"], control["reports"], strict=True):
    style, mode = expected["style"], expected["mode"]
    assert (style, mode) == (isolated["style"], isolated["mode"])
    actual = json.loads(
        (args.directory / f"native-text-style-{style}-{mode}.json").read_text(encoding="utf-8")
    )
    assert (actual["style"], actual["mode"], actual["capture_completed"]) == (style, mode, True)
    for phase, oracle, none in zip(
        actual["phases"], expected["phases"], isolated["phases"], strict=True
    ):
        name = phase["phase"]
        assert name == oracle["phase"] == none["phase"]
        native_ink = widths(
            args.directory / f"native-text-style-{style}-{mode}-{name}.png", phase["rows"]
        )
        auto_ink = widths(
            args.directory / f"browser-text-style-{style}-{mode}-{name}.png", oracle["rows"]
        )
        control_ink = widths(
            args.directory / f"browser-text-style-optical-none-{style}-{mode}-{name}.png",
            none["rows"],
        )
        actual_boxes = {row["id"]: row["box"] for row in phase["boxes"]}
        for condition in (oracle, none):
            for part in condition["boxes"]:
                error = delta(actual_boxes[part["id"]], part["box"])
                assert error < .03, (style, mode, name, part["id"], error)
                maximum = max(maximum, error)
        boxes += len(oracle["boxes"])
        for row, normal, isolated_row in zip(
            phase["rows"], oracle["rows"], none["rows"], strict=True
        ):
            for condition in (normal, isolated_row):
                for key in ("part", "family", "weight", "font_size", "line_height", "color"):
                    assert row[key] == condition[key], (style, mode, name, key, row, condition)
                error = delta(row["box"], condition["box"])
                assert error < .03, (style, mode, name, row["part"], error)
                maximum = max(maximum, error)
            part = row["part"]
            default_error = abs(native_ink[part] - auto_ink[part])
            if worst_auto is None or default_error > auto_ink_delta:
                worst_auto = {
                    "style": style, "mode": mode, "phase": name, "part": part,
                    "native_width": native_ink[part], "default_browser_width": auto_ink[part],
                }
            auto_ink_delta = max(auto_ink_delta, default_error)
            size = row["font_size"]
            size_report = auto_ink_by_size.setdefault(size, {"rows": 0, "max_width_delta": 0})
            size_report["rows"] += 1
            size_report["max_width_delta"] = max(size_report["max_width_delta"], default_error)
            control_error = abs(native_ink[part] - control_ink[part])
            none_ink_delta = max(none_ink_delta, control_error)
            assert row["fonts"], (style, mode, name, part, "missing prepared glyph fonts")
            physical_families = {font["family"] for font in row["fonts"]}
            if row["family"] == "Inter":
                assert physical_families == {row["face"]}, (style, mode, name, part, row)
                families = {"Inter"}
            else:
                families = physical_families
            for condition in (normal, isolated_row):
                assert families == {
                    font["family"] for font in condition["fonts"]
                }, (style, mode, name, part, row["fonts"], condition["fonts"])
                if row["family"] == "serif":
                    assert row["fonts"] == condition["fonts"]
            if row["family"] == "serif":
                serif_font_sets += 1
            font_sets += 1
            rows += 1
        phases += 1

report = {
    "profiles": len(source["reports"]), "retained_phases": phases,
    "part_boxes_per_condition": boxes, "text_rows_per_condition": rows,
    "max_box_delta": maximum,
    "default_auto_max_ink_width_delta": auto_ink_delta,
    "default_auto_ink_bound_passes": auto_ink_delta <= 2,
    "worst_default_auto_ink": worst_auto,
    "default_auto_ink_by_font_size": dict(sorted(auto_ink_by_size.items())),
    "optical_none_control_max_ink_width_delta": none_ink_delta,
    "actual_font_sets": font_sets, "serif_font_sets": serif_font_sets,
    "reference_sha256": digest, "optical_none_reference_sha256": control_digest,
    "scope": (
        "Retained identity, sparse declarations, root/descendant size inheritance, "
        "small-size leading, palette and font-family selection compared with default source. "
        "Ink bounds are gated against default optical-auto. The separately labelled optical-none "
        "condition is retained to measure the effect of selecting the optical instances."
    ),
    "not_claimed": (
        "Exact glyph raster equality, arbitrary optical coordinates, and broader "
        "script/platform fallback."
    ),
}
assert (phases, boxes, rows) == (48, 288, 96), report
assert (font_sets, serif_font_sets) == (rows, 24), report
assert report["default_auto_ink_bound_passes"], report
(args.directory / "text-style-comparison.json").write_text(
    json.dumps(report, indent=2) + "\n", encoding="utf-8"
)
print(json.dumps(report, indent=2))
