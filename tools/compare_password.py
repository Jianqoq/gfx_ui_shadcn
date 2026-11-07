"""Compare real native password states with the independently captured official Input."""
import argparse
import hashlib
import json
import math
import os
import shutil
from pathlib import Path
from PIL import Image, ImageChops, ImageStat
ROOT = Path(__file__).resolve().parents[1]
def load(path):
    return json.loads(path.read_text(encoding="utf-8"))
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def compare_scene(source, native, strict_pointer=True):
    assert native["arrows"] == source["arrows"], (native["name"], "Unicode arrows")
    assert len(native["hits"]) == len(source["hits"]), (native["name"], "pointer coverage")
    pointer_mismatches = [{"index":index,"native":own,"browser":official} for index,(own,official) in enumerate(zip(native["hits"],source["hits"],strict=True)) if own!=official]
    if strict_pointer:
        assert not pointer_mismatches, (native["name"], "pointer selection", pointer_mismatches[:2])
    assert [phase["op"] for phase in native["phases"]] == [phase["op"] for phase in source["phases"]]
    identity = native["phases"][0]["state"]["id"]
    largest = 0.0
    for own, official in zip(native["phases"], source["phases"], strict=True):
        a, b = own["state"], official["state"]
        label = f'{native["style"]}/{native["mode"]}/{native["name"]}/{own["op"]}'
        for field in ("value", "dom_value", "hidden", "selection", "events", "entries", "focused", "disabled", "read_only", "copy_enabled", "cut_enabled"):
            assert a[field] == b[field], (label, field, a[field], b[field])
        assert a["protected"] is b["hidden"], (label, "password semantics")
        assert a["value_settable"] is (not b["disabled"] and not b["read_only"]), (label, "setter")
        assert a["accessible_value"] == b["ax"][0].get("value", ""), (label, "unmasked accessibility value")
        assert a["id"] == identity, (label, "field remounted")
        for field in ("x", "y", "width", "height"):
            actual, expected = a["box"][field], b["box"][field]
            assert type(actual) in (int, float) and math.isfinite(actual), (label, field)
            largest = max(largest, abs(actual - expected))
    extensions = native["extensions"]
    if not source["phases"][0]["state"]["disabled"] and not source["phases"][0]["state"]["read_only"]:
        assert [row["op"] for row in extensions] == ["preedit-after-reset", "same-value-reset", "undo-after-reset"]
        for row in extensions:
            assert row["state"]["id"] == identity and row["state"]["protected"] is True
    else:
        assert not extensions
    assert largest <= 0.025, (native["name"], "geometry", largest)
    return {"maximum_geometry_delta_px":largest,"exact_pointer_parity":not pointer_mismatches,"pointer_mismatches":pointer_mismatches}
def ink_columns(image, box, dark):
    # Inspect only the inner text band; border/ring paint is reported separately below.
    x, y, w, h = (int(box[field]) for field in ("x", "y", "width", "height"))
    xs = []
    for column in range(x+4, x+w-4):
        for row in range(y+6, y+h-6):
            r, g, b = image.getpixel((column, row))
            if (min(r, g, b) > 85 if dark else max(r, g, b) < 180):
                xs.append(column)
                break
    groups = []
    for column in xs:
        if not groups or column > groups[-1][-1]+1:
            groups.append([column])
        else:
            groups[-1].append(column)
    return [[group[0], group[-1]] for group in groups]
def paint_report(source, native):
    actual = Image.open(ROOT / native["picture"]).convert("RGB")
    expected = Image.open(ROOT / source["picture"]).convert("RGB")
    assert actual.size == expected.size == (600, 240)
    assert sha(ROOT / source["picture"]) == source["picture_sha256"], "changed official screenshot"
    box = source["phases"][0]["state"]["box"]
    own = ink_columns(actual, box, source["mode"] == "dark")
    official = ink_columns(expected, box, source["mode"] == "dark")
    difference = ImageChops.difference(actual, expected)
    return {"native_ink_columns": own, "browser_ink_columns": official,
            "same_visible_mask_count":len(own) == len(official), "mean_rgb_error": ImageStat.Stat(difference).mean, "different_bounds": difference.getbbox()}
def main(executable, selected, freeze):
    reference_path = ROOT / "tests/fixtures/password-browser.json"
    reference = load(reference_path)
    optical_path = ROOT / "tests/fixtures/password-browser-optical-none.json"
    optical = load(optical_path)
    assert reference["condition"] == "default-auto" and optical["condition"] == "optical-none"
    history = load(ROOT / "tests/fixtures/input-history-browser.json")
    assignments = load(ROOT / "tests/fixtures/text-value-browser.json")
    for capture in (reference,optical,history,assignments):
        assert capture["browser"] == reference["browser"], "reference browser versions differ"
        for name, digest in capture["sources"].items():
            assert sha(ROOT / name) == digest, ("changed official source", name)
    optical_scenes = {(row["style"],row["mode"],row["name"]):row for row in optical["reports"]}
    reports, shots = [], {}
    for source in reference["reports"]:
        key = "-".join(source[field] for field in ("style", "mode", "name"))
        if selected and key != selected:
            continue
        packet = load(ROOT / f"artifacts/native-password-{key}.json")
        assert packet["capture_completed"] is True and packet["capture_id"], ("incomplete capture", key)
        assert packet["reference_sha256"] == sha(reference_path), ("stale reference", key)
        assert packet["native_executable_sha256"] == sha(executable), ("stale executable", key)
        assert packet["optical_none_reference_sha256"] == sha(optical_path), ("stale optical-none reference", key)
        default = compare_scene(source,packet,strict_pointer=False)
        optical_source = optical_scenes[(source["style"],source["mode"],source["name"])]
        authored = compare_scene(optical_source,packet)
        paint = {"default_auto":paint_report(source,packet),"optical_none":paint_report(optical_source,packet)}
        # Default optical sizing changes how many mask glyphs fit before the viewport clips.
        # Report that existing upstream gap; only the isolated authored condition is strict.
        assert paint["optical_none"]["same_visible_mask_count"], (key, "optical-none visible mask count", paint["optical_none"])
        source_picture = ROOT / packet["picture"]
        target = ROOT / "docs/screenshots" / source_picture.name
        if freeze:
            shutil.copyfile(source_picture, target)
        shots[target.relative_to(ROOT).as_posix()] = sha(source_picture)
        reports.append({"scene":key,"packet":packet,"maximum_geometry_delta_px":default["maximum_geometry_delta_px"],"default_auto":default,"optical_none":authored,"paint":paint})
    assert reports, "no compared scenes"
    if freeze:
        assert not selected and len(reports) == 48, "only a complete fresh matrix can be frozen"
        paths = [path.relative_to(ROOT).as_posix() for path in (ROOT / "src/text_field").rglob("*.rs")]
        paths += ["src/input.rs", "src/text_field.rs", "src/form.rs", "src/bindings.rs", "src/theme.rs",
                  "src/style.rs", "src/animation_cycle.rs", "src/motion.rs", "src/fieldset.rs", "src/button_group.rs",
                  "Cargo.toml", "Cargo.lock", "examples/password.rs", "tests/password.rs",
                  "tests/fixtures/password-cases.json", "tests/fixtures/password-browser.json", "tests/fixtures/password-browser-optical-none.json",
                  "tests/fixtures/input-history-cases.json", "tests/fixtures/input-history-browser.json",
                  "tests/fixtures/text-value-browser.json", "reference/text-value.html", "reference/text-value.tsx",
                  "reference/capture-text-value.mjs", "reference/password.html", "reference/password.tsx", "reference/capture-password.mjs",
                  "reference/capture-input-history.mjs", "tools/compare_password.py", "tools/run_password.py", "tools/test_compare_password.py"]
        output = {"scope": "Actual native password presentation, source/form values, Unicode keyboard selection, editing/undo, privacy, identity, geometry and unmodified native/browser paint. Input remains in progress; no full HTML input-type or pixel-raster parity claim.",
                  "full_component_parity": False, "default_auto_pointer_parity":all(row["default_auto"]["exact_pointer_parity"] for row in reports),
                  "optical_none_pointer_parity":True,
                  "default_auto_visible_mask_count_parity":all(row["paint"]["default_auto"]["same_visible_mask_count"] for row in reports),
                  "optical_none_visible_mask_count_parity":True, "native_executable_sha256": sha(executable),
                  "renderer_revision": "2a967fb29f9d77332440c558a249c344d12a86f8",
                  "scenes": reports, "screenshots": shots,
                  "sources": {name: sha(ROOT / name) for name in sorted(set(paths))}}
        (ROOT / "docs/screenshots/password-native.json").write_text(json.dumps(output, indent=2, ensure_ascii=False)+"\n", encoding="utf-8", newline="\n")
    print(f'{len(reports)} native scenes / {sum(len(report["packet"]["phases"]) for report in reports)} states; maximum geometry delta {max(report["maximum_geometry_delta_px"] for report in reports):.6f}px')
    print("Unmatched default-auto:", sum(len(row["default_auto"]["pointer_mismatches"]) for row in reports), "pointer samples;",
          sum(not row["paint"]["default_auto"]["same_visible_mask_count"] for row in reports), "visible mask-clipping scenes")
if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    parser.add_argument("--exe", type=Path, default=target / "release/examples/password.exe")
    parser.add_argument("--scene")
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()
    main(args.exe.resolve(), args.scene, args.freeze)
