"""Compare the same held contact and post-release states in Chromium and Windows DX12."""

from hashlib import sha256
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
FIXTURE = ROOT / "tests/fixtures/scroll-area-touch-browser.json"


def read(path):
    return json.loads(path.read_bytes())


def case_key(report):
    return tuple(report[k] for k in ("style", "mode", "id"))


def main():
    reference = read(FIXTURE)
    for file, digest in reference["sources"].items():
        assert sha256((ROOT / file).read_bytes()).hexdigest() == digest, file
    observed = read(ARTIFACTS / "scroll-area-touch-native.json")["reports"]
    native = {case_key(row): row for row in observed}
    expected = {case_key(row): row for row in reference["reports"]}
    assert len(observed) == len(native) == len(reference["reports"]) == 40
    assert native.keys() == expected.keys(), "Missing Windows touch paths"
    differences = []
    for key, browser in expected.items():
        for phase in ("initial", "held", "settled"):
            for field in ("outer", "inner", "activations"):
                left = browser[phase][field]
                right = native[key][phase][field]
                if left != right:
                    differences.append({"case": key, "phase": phase, "field": field, "browser": left, "native": right})
    report = {
        "browser": reference["browser"],
        "browser_fixture_sha256": sha256(FIXTURE.read_bytes()).hexdigest(),
        "windows_dpi": sorted({row["dpi"] for row in observed}),
        "paths": len(expected),
        "states": 3 * len(expected),
        "differences": differences,
    }
    (ARTIFACTS / "scroll-area-touch-comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"{report['paths']} touch paths / {report['states']} states / {len(differences)} differences")
    for difference in differences:
        print(json.dumps(difference))
    return bool(differences)


if __name__ == "__main__":
    raise SystemExit(main())
