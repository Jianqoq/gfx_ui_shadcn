"""Fresh native RGBA windows and encoded-sRGB SV pixel checks; no browser oracle is claimed."""
import argparse
import hashlib
import json
import os
import tomllib
import shutil
import subprocess
import uuid
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def sv_pixels(packet):
    image = Image.open(ROOT / packet["pictures"][1]).convert("RGB")
    scale = image.width / 600
    area = packet["area"]
    samples = []
    for sx, sy in [(0.25, 0.25), (0.5, 0.5), (0.75, 0.75), (0.75, 0.25)]:
        x = int((area["x"] + area["width"] * sx) * scale)
        y = int((area["y"] + area["height"] * sy) * scale)
        s = (x + 0.5 - area["x"] * scale) / (area["width"] * scale)
        v = 1 - (y + 0.5 - area["y"] * scale) / (area["height"] * scale)
        expected = [round(255 * v), round(255 * v * (1 - s)), round(255 * v * (1 - s))]
        actual = list(image.getpixel((x, y)))
        error = max(abs(a - b) for a, b in zip(actual, expected))
        assert error <= 2, ("SV encoded-sRGB mismatch", actual, expected, error)
        samples.append(dict(point=[x, y], actual=actual, expected=expected, maximum_error=error))
    return samples

def source_identity(paths):
    committed, captured = {}, {}
    for name in sorted(set(paths)):
        data = (ROOT / name).read_bytes()
        captured[name] = hashlib.sha256(data).hexdigest()
        # Git's eol=lf clean rule normalizes text CRLF, not binary font/image bytes.
        # Keep actual compiler-input bytes separately instead of silently changing their identity.
        canonical = data.replace(b"\r\n", b"\n") if Path(name).suffix in {".rs", ".toml", ".lock", ".json", ".py"} else data
        committed[name] = hashlib.sha256(canonical).hexdigest()
    return committed, captured

def freeze(reports, executable):
    assert {r["scene"] for r in reports} == {"nova-light", "nova-dark", "vega-light", "vega-dark"}, "freeze requires the complete fresh matrix"
    screenshots = {}
    for report in reports:
        for picture in report["pictures"]:
            source = ROOT / picture["path"]
            target = ROOT / "docs/screenshots" / source.name
            shutil.copyfile(source, target)
            screenshots[target.relative_to(ROOT).as_posix()] = sha(source)
        report["packet"] = json.loads((ARTIFACTS / f"native-color-picker-{report['scene']}.json").read_text(encoding="utf-8"))
    sources = [p.relative_to(ROOT).as_posix() for p in (ROOT / "src").rglob("*.rs")]
    sources += ["Cargo.toml", "Cargo.lock", "upstream/manifest.json", "assets/Inter.ttf",
                "examples/color_picker.rs", "examples/color_picker/capture.rs", "tools/run_color_picker.py", "tools/test_run_color_picker.py"]
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    renderer = tomllib.loads(manifest)["dependencies"]["gfx_ui"]["rev"]
    committed, captured = source_identity(sources)
    packet = dict(
        scope="Native Appearance RGBA extension; not a pinned official shadcn component.",
        official_registry_entry=False, full_component_parity=False,
        renderer_revision=renderer, native_executable_sha256=sha(executable),
        scenes=reports, screenshots=screenshots,
        source_hash_policy="sources are Git eol=lf text bytes; captured_source_bytes are exact working-tree/compiler inputs",
        sources=committed, captured_source_bytes=captured,
    )
    (ROOT / "docs/screenshots/color-picker-native.json").write_text(
        json.dumps(packet, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")

def main(executable, scene, freeze_report=False):
    reports = []
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            key = f"{style}-{mode}"
            if scene and key != scene:
                continue
            token = uuid.uuid4().hex
            env = dict(os.environ, SHADCN_CAPTURE="1", SHADCN_CAPTURE_ID=token,
                       SHADCN_STYLE=style, SHADCN_MODE=mode)
            result = subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT, timeout=90)
            (ARTIFACTS / f"native-color-picker-{key}.log").write_bytes(result.stdout)
            assert result.returncode == 0, (key, result.returncode, result.stdout[-3500:])
            path = ARTIFACTS / f"native-color-picker-{key}.json"
            packet = json.loads(path.read_text(encoding="utf-8"))
            assert packet["capture_completed"] and packet["capture_id"] == token, (key, "stale run")
            assert packet["native_executable_sha256"] == sha(executable), (key, "stale executable")
            samples = sv_pixels(packet)
            reports.append(dict(scene=key, capture_id=token, executable_sha256=sha(executable),
                                phases=len(packet["phases"]), samples=samples,
                                pictures=[dict(path=p, sha256=sha(ROOT / p)) for p in packet["pictures"]]))
            print(f"{key}: {len(packet['phases'])} native phases, 4 SV pixel samples passed", flush=True)
    (ARTIFACTS / "color-picker-native-validation.json").write_text(json.dumps(reports, indent=2) + "\n", encoding="utf-8")
    if freeze_report:
        freeze(reports, executable)

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    parser.add_argument("--exe", type=Path, default=target / "release/examples/color_picker.exe")
    parser.add_argument("--scene", choices=["nova-light", "nova-dark", "vega-light", "vega-dark"])
    parser.add_argument("--freeze", action="store_true", help="freeze only a complete fresh native matrix")
    args = parser.parse_args()
    main(args.exe.resolve(), args.scene, args.freeze)
