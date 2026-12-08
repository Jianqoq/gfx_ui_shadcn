"""Compare real native PreviewCard input and geometry with the pinned browser."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def desktop(directory, reference, freeze):
    source = load(reference)
    readings = boxes = 0
    maximum = 0.0
    for case in source:
        style, mode, kind = (case[key] for key in ("style", "mode", "kind"))
        prefix = f"native-hover-cards-{style}-{mode}-{kind}"
        state = directory / (prefix + "-state.json")
        actual = load(state)
        assert actual == case["steps"], (style, mode, kind, actual, case["steps"])
        readings += len(actual)
        if freeze:
            shutil.copyfile(state, ROOT / "docs/screenshots" / state.name)
        if kind != "default":
            continue
        geometry = directory / (prefix + ".json")
        native = {row["id"]: row for row in load(geometry)}
        for expected in case["nodes"]:
            for dimension, value in expected["box"].items():
                delta = abs(native[expected["id"]]["box"][dimension] - value)
                assert delta < 0.04, (style, mode, expected["id"], dimension, delta)
                maximum = max(maximum, delta)
            boxes += 1
        if freeze:
            for file in (
                geometry, directory / (prefix + ".png"),
                ARTIFACTS / f"browser-hover-cards-{style}-{mode}.png",
            ):
                shutil.copyfile(file, ROOT / "docs/screenshots" / file.name)
    print(f"Hover Card: {len(source)} inputs, {readings} exact readings; {boxes} boxes, max delta {maximum:.6f}px")


def touch(directory, freeze):
    native = load(directory / "native-hover-card-touch.json")
    browser = load(ARTIFACTS / "browser-hover-card-touch.json")
    expected = {(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")}
    assert {(case["style"], case["mode"]) for case in browser["profiles"]} == expected
    assert len(browser["profiles"]) == len(expected)
    assert native["profiles"] == browser["profiles"], (native["profiles"], browser["profiles"])
    assert len(native["executable"]) == 64
    result = {
        "scenes": len(native["profiles"]),
        "matched_states": sum(len(case["states"]) for case in native["profiles"]),
        "chromium": browser["chromium"],
        "executable": native["executable"],
    }
    print(json.dumps(result))
    if freeze:
        paths = (
            "Cargo.toml", "Cargo.lock", "examples/hover_cards.rs", "examples/support/hover_card_fixture.rs",
            "reference/capture-hover-card-touch.mjs", "reference/hover-cards.tsx", "src/hover_card/trigger.rs",
            "src/dialog/hover.rs", "src/dialog/hover/controller.rs", "src/passive_trigger.rs",
            "tools/capture_hover_card_touch.ps1", "tools/compare_hover_cards.py",
            "tools/windows_touch.cs", "upstream/base/hover-card.tsx",
        )
        result["sources"] = {
            name: hashlib.sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
            for name in paths
        }
        result["profiles"] = native["profiles"]
        (ROOT / "docs/hover-card-touch.json").write_text(
            json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n",
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", type=Path, nargs="?", default=ARTIFACTS)
    parser.add_argument("--reference", type=Path, default=ROOT / "tests/fixtures/hover-cards-browser.json")
    parser.add_argument("--touch", action="store_true")
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()
    if args.touch:
        touch(args.directory, args.freeze)
    else:
        desktop(args.directory, args.reference, args.freeze)
