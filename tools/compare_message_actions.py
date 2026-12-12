"""Compare caller-owned Message actions and their real Windows hit and focus positions."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import struct
import subprocess


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
PROFILES = [(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")]
FIELDS = ("x", "y", "width", "height")
PHASES = (
    "first-tab", "copy-tab", "copy-enter", "end", "profile-back", "profile-space",
    "profile-click", "footer-hidden", "profile-hidden-click", "past-hidden",
    "footer-disabled", "skip-disabled", "copy-again",
    "quote-start", "quote-click", "quote-end", "host-start", "quote-enter",
)


def hash_file(path):
    return sha256(path.read_bytes()).hexdigest()


def capture_windows(executable):
    ARTIFACTS.mkdir(exist_ok=True)
    for style, mode in PROFILES:
        result = ARTIFACTS / f"native-message-actions-{style}-{mode}.json"
        result.unlink(missing_ok=True)
        env = dict(os.environ, SHADCN_STYLE=style, SHADCN_MODE=mode)
        log_path = result.with_suffix(".log")
        with log_path.open("w", encoding="utf-8") as log:
            subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                           stderr=subprocess.STDOUT, check=True, timeout=60)
        if not result.is_file():
            raise RuntimeError(f"No native Message actions report. See {log_path}")


def compare(executable, freeze):
    browser = json.loads((ARTIFACTS / "browser-message-actions.json").read_bytes())
    for path, expected in browser["sources"].items():
        assert hash_file(ROOT / path) == expected, path
    assert [(r["style"], r["mode"]) for r in browser["reports"]] == PROFILES
    executable_hash = hash_file(executable)
    states = boxes = 0
    maximum = 0.
    captured = {}
    for p in browser["reports"]:
        identity = f"{p['style']}-{p['mode']}"
        native = json.loads((ARTIFACTS / f"native-message-actions-{identity}.json").read_bytes())
        assert native["executable"] == executable_hash, identity
        assert (native["style"], native["mode"]) == (p["style"], p["mode"]), identity
        assert tuple(frame["phase"] for frame in p["phases"]) == PHASES, identity
        for web, window in zip(p["phases"], native["phases"], strict=True):
            phase = web["phase"]
            for field in ("phase", "focus", "events", "retryEnabled"):
                assert web[field] == window[field], (identity, phase, field, web[field], window[field])
            assert web["boxes"].keys() == window["boxes"].keys(), (identity, phase, web["boxes"].keys() ^ window["boxes"].keys())
            for key, expected in web["boxes"].items():
                got = window["boxes"][key]
                difference = max(abs(expected[field] - got[field]) for field in FIELDS)
                assert difference <= 0.07, (identity, phase, key, expected, got)
                maximum = max(maximum, difference)
                boxes += 1
            web["native_boxes"] = window["boxes"]
            states += 1
        for side in ("browser", "native"):
            for suffix, height in [("", 180), ("-portal", 308)]:
                name = f"{side}-message-actions-{identity}{suffix}.png"
                data = (ARTIFACTS / name).read_bytes()
                assert data[:8] == b"\x89PNG\r\n\x1a\n" and struct.unpack(">II", data[16:24]) == (376, height), name
                captured[name] = data
    if freeze:
        for name, data in captured.items():
            (ROOT / "docs/screenshots" / name).write_bytes(data)
        browser.update(executable=executable_hash, states=states, boxes=boxes,
                       maximum_geometry_error_px=maximum,
                       screenshots={name: sha256(data).hexdigest() for name, data in captured.items()})
        sources = ("Cargo.lock", "examples/message_actions.rs", "src/message.rs", "src/message/skin.rs",
                   "src/message/context.rs", "src/layout_direction.rs", "src/scoped.rs", "src/button.rs",
                   "src/data.rs", "src/data/source.rs", "src/dialog/portal.rs", "src/portal_boundary.rs",
                   "tools/compare_message_actions.py")
        browser["native_sources"] = {
            p: sha256((ROOT / p).read_bytes().replace(b"\r\n", b"\n")).hexdigest() for p in sources
        }
        (ROOT / "docs/message-actions-native.json").write_text(
            json.dumps(browser, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{states} Message interaction states, {boxes} bounds, maximum error {maximum:.5f}px")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", type=Path, required=True)
    parser.add_argument("--capture", action="store_true", help="Run the four Windows fixtures before comparing")
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()
    executable = args.executable.resolve(strict=True)
    if args.capture:
        capture_windows(executable)
    compare(executable, args.freeze)
