"""Distribution checks for the executable and archived source snapshots."""
import hashlib
import json
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class DistributionTests(unittest.TestCase):
    def test_cli_notice_includes_copied_terms(self):
        text = (ROOT / "cli/THIRD_PARTY_NOTICES.txt").read_text(encoding="utf-8")
        for credit in ("strsim ", "Danny Guo", "generic-array ", "unicode-ident ", "Unicode, Inc."):
            with self.subTest(credit=credit):
                self.assertTrue(credit in text, f"missing CLI credit {credit}")

    def test_archived_sources_keep_original_inputs_and_ship_notices(self):
        for name in ("selection-ink", "selection-paint"):
            with self.subTest(archive=name):
                folder = ROOT / "docs/screenshots" / name
                evidence = json.loads((folder / "evidence.json").read_text(encoding="utf-8"))
                path = folder / "inputs.zip"
                digest = hashlib.sha256(path.read_bytes()).hexdigest()
                if "input_archive" in evidence:
                    inputs = evidence["input_archive"]["input_hashes"]
                    self.assertEqual(digest, evidence["input_archive"]["sha256"])
                    self.assertEqual(digest, evidence["file_hashes"][path.name])
                else:
                    inputs = evidence["component_inputs"]
                    self.assertEqual(digest, evidence["files"][path.name])
                with zipfile.ZipFile(path) as archive:
                    added = evidence["license_supplement"]["added_notices"]
                    self.assertFalse(inputs.keys() & added.keys())
                    self.assertCountEqual(archive.namelist(), [*inputs, *added])
                    for member, expected in (inputs | added).items():
                        self.assertEqual(hashlib.sha256(archive.read(member)).hexdigest(), expected, member)
                    notices = ["assets/OFL-Inter.txt", "upstream/LICENSE.shadcn", "LICENSE-MIT"]
                    if "src/slider/form/decimal.rs" in inputs:
                        notices.append("licenses/chromium-decimal.txt")
                    for notice in notices:
                        self.assertEqual(archive.read(notice), (ROOT / notice).read_bytes(), notice)
