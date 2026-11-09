"""Capture the real native fixture while checking input and executable identity."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from evidence_json import write_json
ROOT=Path(__file__).resolve().parents[1]
def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()
if __name__ == "__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--exe", type=Path, required=True)
    args=parser.parse_args()
    exe=args.exe.resolve(strict=True)
    before=digest(exe)
    oracle=ROOT/"tests/fixtures/card-portal-browser.json"
    source_hash=digest(oracle)
    directory=ROOT/"artifacts"
    directory.mkdir(exist_ok=True)
    for case in json.loads(oracle.read_text(encoding="utf-8")):
        identity=case["style"]+"-"+case["mode"]
        (directory/f"native-card-portal-{identity}.json").unlink(missing_ok=True)
        env=os.environ.copy()
        env.update(SHADCN_CAPTURE="1", SHADCN_STYLE=case["style"], SHADCN_MODE=case["mode"])
        with (directory/f"native-card-portal-{identity}.log").open("w",encoding="utf-8") as log:
            subprocess.run([str(exe)],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=60)
        print(identity, "captured", flush=True)
    assert digest(exe)==before
    assert digest(oracle)==source_hash
    subprocess.run([sys.executable,str(ROOT/"tools/compare_card_portal.py")],cwd=ROOT,check=True)
    write_json(directory/"card-portal-binary.json", {
        "native_binary_sha256":before, "official_oracle_sha256":source_hash
    })
