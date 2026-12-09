"""Compare the bound native radio inputs with the pinned browser form and its reset sequence."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import time

from evidence_json import write_json
from native_capture import ARTIFACTS, ROOT, binary_hash


def compare(executable):
    reports = {}
    for style in ("nova", "vega"):
        browser_path = ARTIFACTS / f"browser-radio-groups-{style}.json"
        browser = json.loads(browser_path.read_text(encoding="utf-8"))
        for suffix, key in (("", "formReset"), ("-empty", "formResetEmpty")):
            case = f"{style}{suffix}"
            env = os.environ | {"SHADCN_CAPTURE": "1", "SHADCN_STYLE": style}
            env.pop("SHADCN_RADIO_EMPTY", None)
            if suffix:
                env["SHADCN_RADIO_EMPTY"] = "1"
            start = time.time_ns()
            result = subprocess.run([str(executable)], env=env, cwd=ROOT,
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=45)
            if result.returncode:
                raise RuntimeError(result.stdout.decode(errors="replace"))
            journal = ARTIFACTS / f"native-radio-reset-{case}.json"
            assert journal.stat().st_mtime_ns >= start, case
            native = json.loads(journal.read_text(encoding="utf-8"))
            for actual, expected in zip(native, browser[key], strict=True):
                assert actual == expected, (case, actual, expected)
            reports[case] = {
                "states": len(native),
                "browser_sha256": binary_hash(browser_path),
                "native_sha256": binary_hash(journal),
            }
            print(f"{case}: {len(native)} radio reset states matched", flush=True)
    return reports


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", required=True, type=Path)
    executable = parser.parse_args().exe.resolve(strict=True)
    fingerprint = binary_hash(executable)
    reports = compare(executable)
    assert binary_hash(executable) == fingerprint
    write_json(ARTIFACTS / "radio-reset-comparison.json", {
        "native_binary_sha256": fingerprint, "cases": reports,
    })
