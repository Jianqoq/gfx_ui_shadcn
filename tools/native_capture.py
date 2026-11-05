"""Shared process/file discipline for component-specific native acceptance matrices."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"


def binary_hash(path):
    with path.open("rb") as binary:
        return hashlib.file_digest(binary, "sha256").hexdigest()


def run_matrix(source_name, prefix, key_fields, comparator, *, case_env=None):
    parser = argparse.ArgumentParser(description="Capture and compare the complete native matrix.")
    parser.add_argument("--exe", required=True, type=Path, help="Release native example binary")
    args = parser.parse_args()
    exe = args.exe.resolve(strict=True)
    initial_hash = binary_hash(exe)
    ARTIFACTS.mkdir(exist_ok=True)
    source = json.loads((ROOT / "tests/fixtures" / source_name).read_text(encoding="utf-8"))
    paths = []
    for case in source["reports"]:
        identity = "-".join(case[field] for field in key_fields)
        report = ARTIFACTS / f"{prefix}-{identity}.json"
        if not report.resolve().is_relative_to(ARTIFACTS.resolve()):
            raise ValueError("native report path escapes artifacts")
        report.unlink(missing_ok=True)
        env = os.environ.copy()
        env.update(SHADCN_CAPTURE="1", SHADCN_STYLE=case["style"], SHADCN_MODE=case["mode"])
        if case_env is not None:
            env[case_env] = case["name"]
        with (ARTIFACTS / f"{prefix}-{identity}.log").open("w", encoding="utf-8") as log:
            subprocess.run([str(exe)], cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT,
                           check=True, timeout=60)
        paths.append(str(report))
        if len(paths) % 5 == 0:
            print(f"{len(paths)}/{len(source['reports'])} native scenes captured", flush=True)
    if binary_hash(exe) != initial_hash:
        raise ValueError("native binary changed during capture")
    output = ARTIFACTS / f"{prefix}-comparison.json"
    subprocess.run([sys.executable, str(ROOT / "tools" / comparator), "--complete",
                    "--output", str(output), *paths], cwd=ROOT, check=True)
    result = json.loads(output.read_text(encoding="utf-8"))
    result["native_binary_sha256"] = initial_hash
    output.write_text(json.dumps(result, ensure_ascii=False, indent=2)+"\n", encoding="utf-8")
