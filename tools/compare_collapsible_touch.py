"""Verify Windows single-contact Collapsible behavior against the installed browser."""
from hashlib import sha256
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def main():
    browser = read(ARTIFACTS / "browser-collapsible-touch.json")
    native = read(ARTIFACTS / "native-collapsible-touch.json")
    count = 0
    for web, windows in zip(browser["scenes"], native["scenes"], strict=True):
        assert web["style"] == windows["style"]
        for expected, actual in zip(web["states"], windows["states"], strict=True):
            assert expected == actual, (web["style"], expected, actual)
            count += 1
    assert count == 96
    sources = (
        "Cargo.lock", "cli/tests/source_install.rs", "examples/collapsibles.rs",
        "examples/support/collapsible_fixture.rs", "reference/capture-collapsible-touch.mjs",
        "reference/collapsibles.tsx", "reference/package-lock.json", "src/collapsible.rs",
        "src/collapsible/trigger.rs", "tests/fixtures/collapsible-cases.json",
        "tests/fixtures/collapsible-touch.json", "tools/capture_collapsible_touch.ps1",
        "tools/compare_collapsible_touch.py", "tools/windows_touch.cs", "upstream/base/collapsible.tsx",
    )
    inputs = {name: sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
              for name in sources}
    report = {"browser": browser["browser"], "scenes": native["scenes"], "sources": inputs}
    (ARTIFACTS / "collapsible-touch-comparison.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8", newline="\n",
    )
    print(f"{count} Windows Collapsible touch, callback and state observations match Chromium")


if __name__ == "__main__":
    main()
