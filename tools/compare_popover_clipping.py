"""Compare the pinned Popover clipping fixture against Windows DX12."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

from evidence_json import write_json
from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
EVIDENCE = ROOT / "docs/screenshots/popover-clipping"
ORACLE = ARTIFACTS / "browser-popover-clipping.json"
NATIVE = [
    "Cargo.lock",
    "Cargo.toml",
    "examples/popover_clipping.rs",
    "examples/popovers/body.rs",
    "src/anchored_panel.rs",
    "src/anchored_view.rs",
    "src/dialog/model.rs",
    "src/dialog/popover_focus.rs",
    "src/dialog/hover/registration.rs",
    "src/dialog/lifecycle.rs",
    "src/dialog/root.rs",
    "src/dialog/surface.rs",
    "src/popup_retirement.rs",
    "src/popover/trigger.rs",
    "src/popover/parts.rs",
    "tests/popover.rs",
    "tools/compare_popover_clipping.py",
]


def digest(path):
    with path.open("rb") as data:
        return hashlib.file_digest(data, "sha256").hexdigest()


def capture(exe, late, journal):
    env = os.environ | {"SHADCN_CAPTURE": "1"}
    env.pop("SHADCN_POPOVER_LATE_ANCHOR", None)
    if late:
        env["SHADCN_POPOVER_LATE_ANCHOR"] = "1"
    journal.unlink(missing_ok=True)
    result = subprocess.run([str(exe)], env=env, cwd=ROOT, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, timeout=55)
    if result.returncode or not journal.is_file():
        raise RuntimeError(result.stdout.decode(errors="replace"))
    return json.loads(journal.read_text(encoding="utf-8"))


def compare(browser, native):
    maximum = 0.0
    boxes = 0
    for web, own in zip(browser, native, strict=True):
        phase = web["phase"]
        for field in ("phase", "focus", "actionHit", "events"):
            assert own[field] == web[field], (phase, field, own[field], web[field])
        assert bool(own["anchorHidden"]) == web["anchorHidden"], (phase, own, web)
        assert own["expanded"] == (None if web["expanded"] is None else web["expanded"] == "true"), phase
        for field in ("anchor", "clip", "popup"):
            if web[field] is None:
                assert own[field] is None, (phase, field, own[field])
                continue
            for prop, value in web[field].items():
                difference = abs(own[field][prop] - value)
                assert difference < 0.06, (phase, field, prop, own[field][prop], value)
                maximum = max(maximum, difference)
            boxes += 1
    return {"states": len(native), "rectangles": boxes, "maximum_delta": maximum}


def run(exe, freeze):
    exe = exe.resolve(strict=True)
    binary = digest(exe)
    source = digest(ORACLE)
    oracle = json.loads(ORACLE.read_text(encoding="utf-8"))
    for name, expected in oracle["sources"].items():
        assert digest(ROOT / name) == expected, name
    inputs = {name: digest(ROOT / name) for name in NATIVE}
    reports = []
    for browser in oracle["reports"]:
        late = browser["late"]
        identity = "late" if late else "normal"
        native = ARTIFACTS / f"native-popover-clipping-{identity}.json"
        report = capture(exe, late, native)
        counts = compare(browser["phases"], report)
        images = {}
        for backend in ("browser", "native"):
            image = ARTIFACTS / f"{backend}-popover-{'late-anchor' if late else 'clipping'}.png"
            size, pixel = read_png(image)
            assert size == (640, 480), image
            if late:
                # Initial content overlaps this point but has no paint until positioned.
                assert pixel(30, 36) == pixel(430, 36), (image, pixel(30, 36), pixel(430, 36))
            images[image.name] = digest(image)
        reports.append({"case": identity, **counts, "journal": native.name,
                        "journal_sha256": digest(native), "images": images})
        print(identity, counts, flush=True)
    assert digest(exe) == binary and digest(ORACLE) == source
    assert inputs == {name: digest(ROOT / name) for name in NATIVE}
    if freeze:
        EVIDENCE.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ORACLE, EVIDENCE / ORACLE.name)
        for report in reports:
            for name in (report["journal"], *report["images"]):
                shutil.copyfile(ARTIFACTS / name, EVIDENCE / name)
        write_json(EVIDENCE / "evidence.json", {
            "chromium": oracle["chromium"], "browser_sha256": source,
            "native_binary_sha256": binary, "native_sources": inputs, "scenes": reports,
        })


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", required=True, type=Path)
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()
    run(args.exe, args.freeze)
