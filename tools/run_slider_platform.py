
"""Capture only newly spawned owned Windows examples, then compare actual UIA properties."""
import argparse
import os
import shutil
from pathlib import Path
import subprocess
import sys

from compare_slider_platform import ROOT, SOURCE, load

def capture_shell():
    # Prefer the supported modern desktop host. The actual legacy host failed
    # before window launch because it could not load the required Get-FileHash cmdlet.
    shell = shutil.which("pwsh") or shutil.which("powershell")
    if shell is None:
        raise FileNotFoundError("Windows UIA capture requires PowerShell")
    return shell


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--exe", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/slider-platform-uia")
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    reference = load(SOURCE)
    for index, scene in enumerate(reference["reports"], 1):
        key = "-".join(scene[k] for k in ("style", "mode", "name"))
        subprocess.run([capture_shell(), "-NoProfile", "-NonInteractive", "-File",
                        str(ROOT / "tools/capture_slider_uia.ps1"), "-Executable", str(args.exe.resolve()),
                        "-TargetCase", scene["name"], "-Style", scene["style"], "-Mode", scene["mode"],
                        "-Output", str((args.output / (key + ".json")).resolve())],
                       check=True, cwd=ROOT, timeout=30, env={**os.environ, "PYTHONUTF8": "1"})
        print(f"UIA {index}/{len(reference['reports'])}: {key}", flush=True)
    subprocess.run([sys.executable, str(ROOT / "tools/compare_slider_platform.py"), str(args.output),
                    "--exe", str(args.exe), "--output", str(args.output / "comparison.json")],
                   cwd=ROOT, check=True)
