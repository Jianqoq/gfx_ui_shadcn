"""Compare the installed official nested Navigation Menu with real Windows DX12 windows."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

from capture_navigation_indicator import digest
from evidence_json import write_json
from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
EVIDENCE = ROOT / "docs/screenshots/navigation-menu-nested"
ORACLE = ARTIFACTS / "browser-navigation-menu-nested.json"

NATIVE_SOURCES = [
    "Cargo.lock",
    "examples/navigation_menu_nested.rs",
    "tests/support/navigation_menu_nested.rs",
    "tests/navigation_menu.rs",
    "src/navigation_menu.rs",
    "src/navigation_menu/action.rs",
    "src/navigation_menu/action/skin.rs",
    "src/navigation_menu/content.rs",
    "src/navigation_menu/hierarchy.rs",
    "src/navigation_menu/keyboard_scope.rs",
    "src/navigation_menu/model.rs",
    "src/navigation_menu/model/focus.rs",
    "src/navigation_menu/model/mount.rs",
    "src/navigation_menu/surface.rs",
    "tools/compare_navigation_menu_nested.py",
]


def key(case):
    return f"{case['style']}-{case['mode']}-{case['cancel'] or 'normal'}"


def compare(browser, native):
    name = key(browser)
    assert key(native) == name
    states = list(zip(browser["phases"], native["phases"], strict=True))
    maximum = 0.0
    rectangles = 0
    focus_variations = 0
    for web, desktop in states:
        phase = f"{name}/{web['phase']}"
        for field in ("phase", "expanded", "events"):
            assert desktop[field] == web[field], (phase, field, desktop[field], web[field])
        assert web["primary"] == "NAV" and desktop["primary"] == "Navigation", phase
        assert desktop["nested"] == ("Generic" if web["nested"] == "DIV" else None), phase
        if web["phase"] == "cascade-close" and not browser["cancel"]:
            # In Chromium both independently animated unmount handlers can run before the
            # outer trigger is restored. Windows consistently restores the outer trigger.
            assert web["focus"] in {None, "browse"} and desktop["focus"] == "browse", phase
            focus_variations += web["focus"] != desktop["focus"]
        else:
            assert desktop["focus"] == web["focus"], (phase, "focus", desktop["focus"], web["focus"])
        view = {node["id"]: node["box"] for node in desktop["nodes"]}
        for node in web["nodes"]:
            node_id = node["id"]
            assert node_id in view, (phase, node_id, "missing native node")
            for field, expected in node["box"].items():
                observed = view[node_id][field]
                error = abs(expected - observed)
                assert error <= 0.05, (phase, node_id, field, observed, expected)
                maximum = max(maximum, error)
            rectangles += 1
    return {
        "states": len(states), "rectangles": rectangles,
        "maximum_rectangle_delta": maximum, "browser_focus_fell_back_to_document": focus_variations,
    }


def capture(exe, case, path):
    env = os.environ.copy()
    env.update(SHADCN_CAPTURE="1", SHADCN_STYLE=case["style"], SHADCN_MODE=case["mode"],
               SHADCN_NAVIGATION_CANCEL=case["cancel"])
    path.unlink(missing_ok=True)
    result = subprocess.run([str(exe)], cwd=ROOT, env=env, timeout=55,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if result.returncode or not path.is_file():
        raise RuntimeError(result.stdout.decode(errors="replace"))
    return json.loads(path.read_text(encoding="utf-8"))


def compare_nested_list_focus(case, images):
    state = next(state for state in case["phases"] if state["phase"] == "nested-right")
    box = next(node["box"] for node in state["nodes"] if node["id"] == "settings")
    x, y = round(box["x"] + box["width"] + 2), round(box["y"] + box["height"] / 2)
    samples = []
    for backend in ("browser", "native"):
        path = ARTIFACTS / f"{backend}-navigation-menu-nested-{key(case)}-settings.png"
        size, pixel = read_png(path)
        assert size == (760, 540), (path.name, size)
        ring, panel = pixel(x, y), pixel(x + 10, y)
        assert max(abs(a - b) for a, b in zip(ring, panel, strict=True)) <= 3, (path.name, ring, panel)
        samples.append((ring, pixel(x - 11, y)))
        images[path.name] = digest(path)
    assert max(abs(a - b) for a, b in zip(samples[0][1], samples[1][1], strict=True)) <= 3, samples
    assert samples[0][0] != samples[0][1], samples
    return {"point": [x, y], "browser": samples[0], "native": samples[1]}


def run(exe, freeze):
    exe = exe.resolve(strict=True)
    browser = json.loads(ORACLE.read_text(encoding="utf-8"))
    for name, expected in browser["sources"].items():
        assert digest(ROOT / name) == expected, name
    inputs = {name: digest(ROOT / name) for name in NATIVE_SOURCES}
    binary = digest(exe)
    oracle = digest(ORACLE)
    evidence = []
    for case in browser["reports"]:
        name = key(case)
        journal = ARTIFACTS / f"native-navigation-menu-nested-{name}.json"
        report = capture(exe, case, journal)
        count = compare(case, report)
        images = {}
        if not case["cancel"]:
            for renderer in ("browser", "native"):
                source = ARTIFACTS / f"{renderer}-navigation-menu-nested-{name}.png"
                images[source.name] = digest(source)
        if name == "nova-light-normal":
            count["nested_list_ring_sample"] = compare_nested_list_focus(case, images)
        evidence.append({"scene": name, "journal": journal.name,
                         "journal_sha256": digest(journal), "images": images, **count})
        print(f"{name}: {count}", flush=True)
    assert digest(exe) == binary and digest(ORACLE) == oracle
    assert {name: digest(ROOT / name) for name in NATIVE_SOURCES} == inputs
    if freeze:
        EVIDENCE.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ORACLE, EVIDENCE / ORACLE.name)
        for case in evidence:
            for artifact in (case["journal"], *case["images"]):
                shutil.copyfile(ARTIFACTS / artifact, EVIDENCE / artifact)
        write_json(EVIDENCE / "evidence.json", {
            "chromium": browser["chromium"], "native_binary_sha256": binary,
            "native_sources": inputs, "browser_sha256": oracle, "scenes": evidence,
        })


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", required=True, type=Path)
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()
    run(args.exe, args.freeze)
