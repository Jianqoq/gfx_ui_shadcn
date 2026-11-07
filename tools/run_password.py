"""Run fresh real native windows; completion, source and executable identity are mandatory."""
import argparse
import hashlib
import json
import os
import subprocess
import uuid
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def main(executable, selected):
    cases = json.loads((ROOT / "tests/fixtures/password-cases.json").read_text(encoding="utf-8"))
    reference = ROOT / "tests/fixtures/password-browser.json"
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            count = 0
            for case in cases:
                name = case["name"]
                key = f"{style}-{mode}-{name}"
                if selected and key != selected:
                    continue
                token = uuid.uuid4().hex
                environment = dict(os.environ, SHADCN_CAPTURE="1", SHADCN_STYLE=style, SHADCN_MODE=mode,
                                   SHADCN_PASSWORD_CASE=name, SHADCN_CAPTURE_ID=token)
                result = subprocess.run([str(executable)], cwd=ROOT, env=environment,
                                        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=90)
                (ARTIFACTS / f"native-password-{key}.log").write_bytes(result.stdout)
                assert result.returncode == 0, (key, result.returncode, result.stdout[-2500:])
                packet = json.loads((ARTIFACTS / f"native-password-{key}.json").read_text(encoding="utf-8"))
                assert packet["capture_completed"] is True and packet["capture_id"] == token, (key, "incomplete/stale run")
                assert packet["reference_sha256"] == sha(reference), (key, "stale browser reference")
                assert packet["optical_none_reference_sha256"] == sha(ROOT / "tests/fixtures/password-browser-optical-none.json"), (key, "stale optical-none reference")
                assert packet["native_executable_sha256"] == sha(executable), (key, "stale native executable")
                count += 1
            if count:
                print(f"{style}/{mode}: {count} fresh native password windows", flush=True)
if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    parser.add_argument("--exe", type=Path, default=target / "release/examples/password.exe")
    parser.add_argument("--scene", help="one style-mode-case for a focused rerun")
    args = parser.parse_args()
    main(args.exe.resolve(), args.scene)
