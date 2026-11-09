"""Capture the full real-window selection matrix against the locked Git SDK."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib
from evidence_json import write_json

ROOT = Path(__file__).resolve().parents[1]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def capture(executable, artifacts):
    executable = executable.resolve(strict=True)
    artifacts = artifacts.resolve()
    artifacts.mkdir(parents=True, exist_ok=True)
    logs = artifacts / "logs"
    logs.mkdir(exist_ok=True)
    specs = json.loads((ROOT / "tests/fixtures/selection-paint-cases.json").read_text(encoding="utf-8"))
    ids = [c["id"] for c in specs]
    if len(ids) != len(set(ids)) or not all(re.fullmatch(r"[a-z0-9-]+", c) for c in ids):
        raise ValueError("invalid or repeated capture identity")
    # The example writes its canonical artifact paths; do not silently collect another folder.
    if artifacts != (ROOT / "artifacts/selection-paint").resolve():
        raise ValueError("the native example requires its canonical artifact directory")
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    sdk = manifest["dependencies"]["gfx_ui"]
    if "path" in sdk or not re.fullmatch(r"[a-f0-9]{40}", sdk["rev"]):
        raise ValueError("capture requires an immutable Git SDK")
    locked = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    packages = [p for p in locked["package"] if p["name"] == "gfx_ui"]
    expected = "git+" + sdk["git"] + "?rev=" + sdk["rev"] + "#" + sdk["rev"]
    if len(packages) != 1 or packages[0].get("source") != expected:
        raise ValueError("the SDK lock is not the declared immutable Git source")
    sources = ["Cargo.toml", "Cargo.lock", "examples/selection_paint.rs",
               "examples/selection_paint/scene.rs", "examples/selection_paint/capture.rs",
               "tests/fixtures/selection-paint-cases.json", "tools/capture_selection_paint.py"]
    receipt = {"schema": 1, "sdk_git": sdk["rev"], "executable_sha256": sha(executable),
               "sources": {p: sha(ROOT / p) for p in sources}, "cases": []}
    for style in ["nova", "vega"]:
        for mode in ["light", "dark"]:
            for case in ids:
                name = "native-" + style + "-" + mode + "-" + case
                names = [name + ".png", name + "-none.png", name + ".json"]
                for name_ in names:
                    path = artifacts / name_
                    if path.exists():
                        path.unlink()
                env = dict(os.environ, SHADCN_CAPTURE="1", SHADCN_STYLE=style, SHADCN_MODE=mode,
                           SHADCN_SELECTION_PAINT=case)
                with (logs / (name + ".log")).open("wb") as log:
                    result = subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                                            stderr=subprocess.STDOUT, timeout=90)
                if result.returncode:
                    raise RuntimeError(name + " failed; see " + str(logs / (name + ".log")))
                hashes = {n: sha(artifacts / n) for n in names}
                receipt["cases"].append({"style": style, "mode": mode, "case": case,
                                         "exit_code": result.returncode, "captures": hashes})
    write_json(artifacts / "native-receipt.json", receipt)
    print(str(len(receipt["cases"])) + " real-window captures against SDK " + sdk["rev"])

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", type=Path, required=True)
    args = parser.parse_args()
    capture(args.executable, ROOT / "artifacts/selection-paint")
