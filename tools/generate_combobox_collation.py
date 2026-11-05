"""Reproduce the official ICU4X search-collation blob; never overwrite a checked-in asset."""
import argparse
import hashlib
from pathlib import Path
import subprocess

EXPECTED = "742166194cf3e9c127549faba20125491764c1ad717a9cc42fbf7f516bfba049"
MARKERS = ["CollationRootV1", "CollationTailoringV1", "CollationDiacriticsV1", "CollationJamoV1", "CollationMetadataV1", "CollationSpecialPrimariesV1", "CollationReorderingV1", "NormalizerNfdDataV1", "NormalizerNfdTablesV1"]

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--generator", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    if args.out.exists():
        parser.error("Output already exists; select a new path for comparison")
    version = subprocess.run([str(args.generator), "--version"], check=True, text=True, capture_output=True).stdout
    if "2.4.0" not in version:
        parser.error("Requires the official icu4x-datagen 2.4.0 executable")
    subprocess.run([str(args.generator), "--markers", *MARKERS, "--locales", "full", "--include-collations", "search-all", "--cldr-tag", "49.0.0", "--icuexport-tag", "release-79.1rc", "--unicode-tag", "18.0.0", "--format", "blob", "--out", str(args.out)], check=True)
    digest = hashlib.sha256(args.out.read_bytes()).hexdigest()
    if digest != EXPECTED:
        raise ValueError(f"Generated search data differs: {digest}")
    print(f"Verified {args.out.stat().st_size:,} bytes; SHA-256 {digest}")

if __name__ == "__main__":
    main()
