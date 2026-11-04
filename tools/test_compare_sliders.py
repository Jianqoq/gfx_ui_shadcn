"""Artifact selection and numeric validation; synthetic packets are not native component evidence."""
import contextlib
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("compare_sliders", ROOT / "tools/compare_sliders.py")
COMPARE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMPARE)


class DefaultArtifactDiscovery(unittest.TestCase):
    def setUp(self):
        self.artifacts = ROOT / "artifacts"
        self.artifacts.mkdir(exist_ok=True)

    def fixture(self, root):
        original = json.loads((ROOT / "tests/fixtures/slider-window-browser.json").read_text(encoding="utf-8"))
        scene = original["reports"][0]
        reference = root / "tests/fixtures/slider-window-browser.json"
        reference.parent.mkdir(parents=True)
        reference.write_text(json.dumps({"sources": {}, "reports": [scene]}), encoding="utf-8")
        artifacts = root / "artifacts"
        artifacts.mkdir()
        # Use a canonical source packet only to isolate CLI filename selection from rendering.
        packet = {key: scene[key] for key in ["style", "mode", "name"]}
        packet.update(capture_completed=True,
                      reference_sha256=hashlib.sha256(reference.read_bytes()).hexdigest(),
                      phases=scene["phases"][:len(COMPARE.OPERATIONS)])
        path = artifacts / ("native-slider-"+"-".join(packet[k] for k in ["style", "mode", "name"])+".json")
        path.write_text(json.dumps(packet), encoding="utf-8")
        return path

    def test_default_lookup_ignores_other_native_slider_report_families(self):
        with tempfile.TemporaryDirectory(prefix="slider-discovery-", dir=self.artifacts) as directory:
            root = Path(directory).resolve()
            self.assertEqual(root.parent, self.artifacts.resolve())
            self.fixture(root)
            for name in ["native-slider-form-nova-array.json", "native-slider-lifecycle-comparison.json"]:
                (root / "artifacts" / name).write_text('{"unrelated": true}', encoding="utf-8")
            with patch.object(COMPARE, "ROOT", root), patch.object(sys, "argv", ["compare_sliders.py", "--expected-scenes", "1"]), contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(COMPARE.main(), 0)

    def test_missing_canonical_report_cannot_be_replaced_by_a_foreign_one(self):
        with tempfile.TemporaryDirectory(prefix="slider-discovery-", dir=self.artifacts) as directory:
            root = Path(directory).resolve()
            self.assertEqual(root.parent, self.artifacts.resolve())
            canonical = self.fixture(root)
            canonical.rename(root / "artifacts/native-slider-form-impostor.json")
            with patch.object(COMPARE, "ROOT", root), patch.object(sys, "argv", ["compare_sliders.py", "--expected-scenes", "1"]), contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises(FileNotFoundError):
                    COMPARE.main()


class NumericEvidence(unittest.TestCase):
    def test_nonfinite_native_values_cannot_pass_a_finite_reference_comparison(self):
        for value in [float("nan"), float("inf"), -float("inf")]:
            with self.subTest(value=value):
                differences = []
                COMPARE.compare(1.0, value, "thumb.now", differences)
                self.assertEqual(len(differences), 1)


if __name__ == "__main__":
    unittest.main()
