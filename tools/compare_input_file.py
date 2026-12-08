"""Check the native file Input against the official shadcn browser fixture."""

import argparse
from hashlib import sha256
from itertools import product
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EVIDENCE = ROOT / "artifacts/input-desktop"
SHARED_KEYS = (
    "files", "entries", "missing", "focus", "changes", "submits", "accessible"
)
STYLES = ("nova", "vega")
MODES = ("light", "dark")
NATIVE_SOURCES = (
    "Cargo.lock", "Cargo.toml", "src/input.rs", "src/input/file.rs",
    "src/input/file/model.rs", "src/input/file/view.rs", "src/style.rs",
    "src/text_field/view.rs", "tests/input_file.rs", "examples/input_file.rs",
    "tools/capture_input_file.ps1", "tools/compare_input_file.py",
)


def read(path):
    return json.loads(path.read_bytes())


def sha(path):
    return sha256(path.read_bytes()).hexdigest()


def profile_key(profile):
    return (profile["style"], profile["mode"], profile["multiple"])


def compare(executable, freeze):
    browser = read(EVIDENCE / "browser.json")
    windows = read(EVIDENCE / "windows-dialogs.json")
    if sha(executable) != windows["executable"]:
        raise ValueError("The Windows evidence used a different executable")
    for name, expected in browser["sources"].items():
        if sha(ROOT / name) != expected:
            raise ValueError(f"The browser source changed after capture: {name}")
    profiles = list(product(STYLES, MODES, (False, True)))
    if list(map(profile_key, browser["reports"])) != profiles:
        raise ValueError("A browser file input profile is missing or duplicated")
    if list(map(profile_key, windows["profiles"])) != profiles:
        raise ValueError("A Windows file dialog profile is missing or duplicated")

    output = []
    differences = []
    pictures = {}
    for baseline, native_dialog in zip(browser["reports"], windows["profiles"], strict=True):
        if not (native_dialog["picked"] and native_dialog["cancelled"]):
            raise ValueError(f"Missing a Windows selection or cancellation for {profile_key(baseline)}")
        style, mode, multiple = profile_key(baseline)
        key = f"file-input-{style}-{mode}-{str(multiple).lower()}"
        native = read(EVIDENCE / f"native-{key}.json")
        observed = [state["name"] for state in native]
        expected = [state["name"] for state in baseline["states"]]
        expected.insert(expected.index("selected") + 1, "cancelled")
        if observed != expected:
            raise ValueError(f"Unexpected native interaction sequence for {key}: {observed}")
        actual = {state["name"]: state for state in native}
        reports = []
        for reference in baseline["states"]:
            phase = reference["name"]
            state = actual[phase]
            state["accessible"]["role"] = state["accessible"]["role"].lower()
            for field in SHARED_KEYS:
                if state[field] != reference[field]:
                    differences.append(f"{key}/{phase}/{field}: {state[field]!r} != {reference[field]!r}")
            for field in ("bounds", "disabled_bounds"):
                left, right = state[field], reference[field]
                delta = max(abs(a - b) for a, b in zip(left, right, strict=True))
                if delta > 1 / 64:
                    differences.append(f"{key}/{phase}/{field}: {left} != {right}")
            reports.append({"browser": reference, "native": state})

        cancelled = actual["cancelled"]
        cancelled["accessible"]["role"] = cancelled["accessible"]["role"].lower()
        for field in (*SHARED_KEYS, "bounds", "disabled_bounds"):
            if cancelled[field] != actual["selected"][field]:
                differences.append(f"{key}/cancelled/{field}: native cancellation changed the selection")
        for phase in ("empty", "selected"):
            for side in ("browser", "native"):
                name = f"{side}-{key}-{phase}.png"
                captured = EVIDENCE / name
                pictures[name] = sha(captured)
        output.append({"style": style, "mode": mode, "multiple": multiple,
                       "states": reports, "cancelled": cancelled})

    if differences:
        raise ValueError("\n".join(differences))
    if freeze:
        screenshots = ROOT / "docs/screenshots"
        for name in pictures:
            (screenshots / name).write_bytes((EVIDENCE / name).read_bytes())
        receipt = {
            "chromium": browser["chromium"], "windows": windows,
            "browser_sources": browser["sources"],
            "native_sources": {
                name: sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
                for name in NATIVE_SOURCES
            },
            "paint": pictures, "reports": output,
        }
        (ROOT / "docs/input-file-native.json").write_text(
            json.dumps(receipt, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    count = sum(len(report["states"]) for report in output)
    print(f"{count} matched browser input states, {count * 2} geometry boxes, and {len(output)} Windows cancellations")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", type=Path, required=True)
    parser.add_argument("--freeze", action="store_true")
    options = parser.parse_args()
    compare(options.executable, options.freeze)
