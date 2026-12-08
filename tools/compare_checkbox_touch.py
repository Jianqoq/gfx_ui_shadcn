"""Compare Chromium touch with Windows touch and UI Automation TogglePattern."""
from hashlib import sha256
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"


def read(name):
    return json.loads((ARTIFACTS / name).read_text(encoding="utf-8"))


def scenes(report):
    return {(scene["style"], scene["mode"], scene["kind"]): scene["states"] for scene in report["scenes"]}


def main():
    browser = read("browser-checkbox-touch.json")
    native = read("native-checkbox-touch.json")
    browser_scenes = scenes(browser)
    native_scenes = scenes(native)
    assert len(browser_scenes) == len(browser["scenes"]) == 8
    assert len(native_scenes) == len(native["scenes"]) == 8
    assert browser_scenes.keys() == native_scenes.keys()
    adjustments = []
    matches = 0
    for key, expected in browser_scenes.items():
        for index, (web, windows) in enumerate(zip(expected, native_scenes[key], strict=True)):
            if web["phase"] != "near-outside-extension":
                assert web == windows, (key, web, windows)
                matches += 1
                continue
            assert key[-1] == "surface"
            # Blink adjusts this contact to a nearby clickable target. Windows
            # forwards the contact center and keeps the expanded box half-open.
            prior = expected[index - 1]
            phase = web["phase"]
            assert windows == {**prior, "phase": phase}, (key, prior, windows)
            assert prior["checked"][0] == "true"
            assert web == {
                **windows,
                "checked": ["false", *prior["checked"][1:]],
                "changes": [prior["changes"][0] + 1, *prior["changes"][1:]],
            }, (key, web, windows)
            adjustments.append({"style": key[0], "mode": key[1], "browser": web, "windows": windows})
    assert matches == 52
    assert len(adjustments) == 4
    sources = (
        "Cargo.lock", "cli/tests/source_install.rs", "examples/checkbox_surface.rs", "examples/checkbox_group.rs",
        "reference/capture-checkbox-touch.mjs", "reference/checkbox-surface.tsx",
        "reference/checkbox-group.tsx", "reference/package-lock.json",
        "src/checkbox.rs", "src/checkbox/root.rs", "src/checkbox/group/selection.rs",
        "tests/fixtures/checkbox-touch.json", "tools/capture_checkbox_touch.ps1",
        "tools/compare_checkbox_touch.py", "tools/windows_touch.cs", "upstream/base/checkbox.tsx",
    )
    hashes = {name: sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
              for name in sources}
    result = {
        "browser": browser["browser"], "scenes": native["scenes"], "matchingStates": matches,
        "browserTouchAdjustments": adjustments, "sources": hashes,
    }
    (ARTIFACTS / "checkbox-touch-comparison.json").write_text(
        json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n",
    )
    print(f"{len(native_scenes)} Checkbox scenes, {matches} matching states and "
          f"{len(adjustments)} documented browser touch adjustments")


if __name__ == "__main__":
    main()
