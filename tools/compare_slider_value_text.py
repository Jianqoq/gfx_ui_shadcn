"""Compare actual native explicit/default value text with the frozen unmodified Slider inputs."""
import argparse
import hashlib
import json
import math
import os
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
BOX_EPSILON = 0.025

def load(path):
    return json.loads(path.read_text(encoding="utf-8"))

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def compare_box(actual, expected, label):
    errors = []
    for field in ("x", "y", "width", "height"):
        a, b = actual[field], expected[field]
        assert type(a) in (int, float) and math.isfinite(a), (label, field, a)
        assert type(b) in (int, float) and math.isfinite(b), (label, field, b)
        errors.append(abs(a - b))
    error = max(errors)
    assert error <= BOX_EPSILON, (label, actual, expected, error)
    return error

def compare_scene(scene, native):
    assert [phase["op"] for phase in native["phases"]] == ["initial", "locale", "format", "clear", "values"]
    reports = []
    initial = None
    for actual, expected in zip(native["phases"], scene["phases"], strict=True):
        assert actual["op"] == expected["op"]
        a, b = actual["state"], expected["state"]
        label = f'{native["style"]}/{native["mode"]}/{native["name"]}/{actual["op"]}'
        assert a["events"] == 0, (label, a["events"])
        assert a["raw_bits"] == b["value_bits"], (label, a["raw_bits"], b["value_bits"])
        assert a["entries"] == b["entries"], (label, a["entries"], b["entries"])
        assert len(a["thumbs"]) == len(b["thumbs"]), label
        largest = compare_box(a["root"], b["root"], label + "/root")
        for own, source in zip(a["thumbs"], b["thumbs"], strict=True):
            assert own["text"] == source["text"], (label, own["text"], source["text"])
            assert type(own["value"]) in (int, float) and math.isfinite(own["value"]), label
            assert own["value"] == source["now"], (label, own["value"], source["now"])
            assert own["focused"] is source["focused"], (label, own, source)
            assert own["value_settable"] is (not source["disabled"]), label
            largest = max(largest, compare_box(own["box"], source["box"], label + "/thumb"))
        if initial is None:
            initial = a
        else:
            assert [thumb["id"] for thumb in a["thumbs"]] == [
                thumb["id"] for thumb in initial["thumbs"]
            ], (label, "locale remounted thumbs")
            if actual["op"] != "values":
                assert [thumb["box"] for thumb in a["thumbs"]] == [
                    thumb["box"] for thumb in initial["thumbs"]
                ], (label, "formatting changed native geometry")
        reports.append({"op": actual["op"], "state": a, "maximum_geometry_delta_px": largest})
    return reports

def main(executable, freeze):
    reference = load(ROOT / "tests/fixtures/slider-value-text-browser.json")
    for name, digest in reference["sources"].items():
        assert sha(ROOT / name) == digest, f"Official source changed: {name}"
    cases = load(ROOT / "tests/fixtures/slider-value-text-cases.json")
    eligible = {case["name"] for case in cases if "error" not in case and "phase_error" not in case}
    assert len(eligible) == 49
    evidence_dir = ROOT / "docs/screenshots/slider-format"
    if freeze:
        evidence_dir.mkdir(parents=True, exist_ok=True)
    reports = []
    shots = {}
    for source in reference["reports"]:
        if source["name"] not in eligible:
            continue
        key = "-".join(source[field] for field in ("style", "mode", "name"))
        native = load(ARTIFACTS / f"native-slider-format-{key}.json")
        assert native["capture_completed"], (key, "incomplete native capture")
        assert native["reference_sha256"] == sha(ROOT / "tests/fixtures/slider-value-text-browser.json"), (key, "stale reference")
        assert native["native_executable_sha256"] == sha(executable), (key, "stale executable")
        for field in ("style", "mode", "name"):
            assert native[field] == source[field], (key, field)
        phases = compare_scene(source, native)
        images = [ROOT / phase["frame"] for phase in native["phases"]]
        assert len(images) == 5
        assert all(sha(image) == sha(images[0]) for image in images[1:4]), (key, "formatting changed native paint")
        for image in images:
            target = evidence_dir / image.name
            if freeze:
                shutil.copyfile(image, target)
            shots[target.relative_to(ROOT).as_posix()] = sha(image)
        reports.append({"scene": key, "phases": phases})
    assert len(reports) == 4 * len(eligible)
    paths = [
        p.relative_to(ROOT).as_posix()
        for base in ("src", "assets")
        for p in (ROOT / base).rglob("*")
        if p.is_file()
    ]
    paths += [
        "src/slider.rs", "src/number_format.rs", "src/bindings.rs", "src/fieldset.rs",
        "Cargo.lock", "Cargo.toml", "upstream/manifest.json", "examples/slider_value_text.rs",
        "tests/slider_value_text.rs", "tests/slider_format.rs", "tests/support/slider_format.rs",
        "tools/compare_slider_value_text.py", "tools/run_slider_value_text.py",
        "tests/fixtures/slider-value-text-cases.json",
        "tests/fixtures/slider-value-text-browser.json",
        "tests/fixtures/number-defaults-browser.json", "tests/fixtures/number-defaults-cldr.json",
        "tools/generate_cldr_number_defaults.py",
        "reference/capture-number-defaults.mjs", "tools/test_compare_slider_value_text.py",
        "tools/generate_number_symbols.py", "upstream/cldr/manifest.json",
        "upstream/cldr/number-locales.json", "upstream/cldr/root-number-symbols.xml",
        "upstream/cldr/digits.json", "upstream/cldr/symbol-overrides.json", "upstream/cldr/locale-policies.json",
        "assets/Unicode-CLDR-LICENSE.txt",
    ]
    result = {
        "browser": reference["browser"],
        "scope": "Actual native default and explicit currency/percent/unit/digit/notation value text through initial, locale, format, clear and values; raw numeric bits, entries, focus, retained identity, geometry and unchanged paint before numeric changes. 49 valid cases in four profiles; 24 source rejection states are verified separately in tests/slider_format.rs, not claimed as native raster evidence. No full-component or browser-raster parity claim.",
        "full_component_parity": False,
        "native_executable_sha256": sha(executable),
        "scenes": reports, "screenshots": shots,
        "sources": {name: sha(ROOT / name) for name in sorted(set(paths))},
    }
    if freeze:
        (evidence_dir / "evidence.json").write_text(
            json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n"
        )
    print(f'{len(reports)} actual native scenes / {sum(len(report["phases"]) for report in reports)} states, '
          f'{len(shots)} captures; maximum geometry difference '
          f'{max(phase["maximum_geometry_delta_px"] for report in reports for phase in report["phases"]):.6f}px')

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    default_target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    suffix = ".exe" if os.name == "nt" else ""
    parser.add_argument("--exe", type=Path, default=default_target / f"release/examples/slider_value_text{suffix}")
    parser.add_argument("--freeze", action="store_true")
    arguments = parser.parse_args()
    main(arguments.exe, arguments.freeze)
