"""Run the real native matrix, keeping executable and official-input identities fixed."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
ROOT=Path(__file__).resolve().parents[1]
ARTIFACTS=ROOT/"artifacts"
def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f,"sha256").hexdigest()
if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--exe",type=Path,required=True)
    args=parser.parse_args()
    exe=args.exe.resolve(strict=True)
    before=digest(exe)
    oracle=ROOT/"tests/fixtures/native-action-focus.json"
    oracle_hash=digest(oracle)
    ARTIFACTS.mkdir(exist_ok=True)
    for case in json.loads(oracle.read_text(encoding="utf-8")):
        identity=f"{case['style']}-{case['mode']}"
        (ARTIFACTS/f"native-action-focus-{identity}.json").unlink(missing_ok=True)
        env=os.environ.copy()
        env.update(SHADCN_CAPTURE="1",SHADCN_STYLE=case["style"],SHADCN_MODE=case["mode"],SHADCN_AXIS="none")
        with (ARTIFACTS/f"native-action-focus-{identity}.log").open("w",encoding="utf-8") as log:
            subprocess.run([str(exe)],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=60)
        print(identity,"captured",flush=True)
    assert digest(exe)==before
    assert digest(oracle)==oracle_hash
    subprocess.run([sys.executable,str(ROOT/"tools/compare_native_action_focus.py")],cwd=ROOT,check=True)
    receipt={"native_binary_sha256":before,"official_oracle_sha256":oracle_hash}
    (ARTIFACTS/"native-action-focus-binary.json").write_text(json.dumps(receipt,indent=2)+"\n",encoding="utf-8")
