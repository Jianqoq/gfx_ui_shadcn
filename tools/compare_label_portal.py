"""Compare native Label associations and real clicks with the official browser Portal."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ORACLE = ROOT / "tests/fixtures/label-portal-browser.json"


def compare(directory):
    source = json.loads(ORACLE.read_text(encoding="utf-8"))
    manifest = json.loads((ROOT / "upstream/manifest.json").read_text(encoding="utf-8"))
    if source["commit"] != manifest["commit"]:
        raise ValueError("Portal fixture uses a different upstream revision")
    for relative, digest in source["sources"].items():
        if hashlib.sha256((ROOT / relative).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Upstream fixture changed: {relative}")
    source_hash = hashlib.sha256(ORACLE.read_bytes()).hexdigest()
    profiles = {(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")}
    cases = {(case["style"], case["mode"]): case["phases"] for case in source["reports"]}
    if len(source["reports"]) != 4 or set(cases) != profiles:
        raise ValueError("Portal browser profiles are incomplete")
    differences = []
    for (style, mode), expected in cases.items():
        path = directory / f"native-label-portal-{style}-{mode}.json"
        actual = json.loads(path.read_text(encoding="utf-8"))
        if (actual["style"], actual["mode"], actual["reference_sha256"]) != (style, mode, source_hash):
            raise ValueError(f"Native capture is stale or has the wrong profile: {path}")
        if [p["phase"] for p in actual["phases"]] != [p["phase"] for p in expected]:
            raise ValueError(f"Native Portal phase sequence is incomplete: {path}")
        for native, browser in zip(actual["phases"], expected, strict=True):
            if native != browser:
                differences.append({"profile": [style, mode], "native": native, "browser": browser})
    return {
        "profiles": len(cases),
        "states": sum(len(phases) for phases in cases.values()),
        "reference_sha256": source_hash,
        "differences": differences,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = compare(args.directory)
    text = json.dumps(report, indent=2) + "\n"
    print(text, end="")
    if args.output:
        args.output.write_text(text, encoding="utf-8")
    raise SystemExit(bool(report["differences"]))
