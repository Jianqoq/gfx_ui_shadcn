"""Evidence checker regressions using one real native report, not synthetic component proof."""
import copy
import json
from pathlib import Path
import tempfile
import unittest
import compare_slider_paint as checker


class PaintEvidence(unittest.TestCase):
    def setUp(self):
        self.original = json.loads((checker.ROOT / "docs/screenshots/slider-native-paint-overlap.json").read_text())
        self.directory = tempfile.TemporaryDirectory(prefix="slider-paint-check-", dir=checker.ROOT / "artifacts")
        self.addCleanup(self.directory.cleanup)
        self.path = Path(self.directory.name).resolve()
        self.assertTrue(self.path.is_relative_to((checker.ROOT / "artifacts").resolve()))

    def packet(self, data):
        path = self.path / "native.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def test_actual_native_packet_matches_and_incomplete_matrix_is_rejected(self):
        path = self.packet(self.original)
        for phase in self.original["phases"]:
            if phase["frame"]:
                self.assertTrue((checker.ROOT / phase["frame"]).is_file())
        self.assertEqual(checker.compare([path], False)["recorded_scope_differences"], 0)
        with self.assertRaises(ValueError):
            checker.compare([path], True)
        with self.assertRaises(ValueError):
            checker.compare([path, path], False)

    def test_changed_focus_value_and_geometry_cannot_be_accepted(self):
        for field, value in [("focused", False), ("now", 49), ("width", 99), ("width", float("nan"))]:
            data = copy.deepcopy(self.original)
            thumb = next(p for p in data["phases"] if p["op"] == "tab-first")["state"]["thumbs"][0]
            if field == "width":
                thumb["box"][field] = value
            else:
                thumb[field] = value
            self.assertGreater(checker.compare([self.packet(data)], False)["recorded_scope_differences"], 0,
                               f"changed {field}={value} was accepted")

    def test_stale_hash_or_missing_phase_is_rejected(self):
        for alteration in ["hash", "phase"]:
            data = copy.deepcopy(self.original)
            if alteration == "hash":
                data["reference_sha256"] = "stale"
            else:
                data["phases"].pop()
            with self.assertRaises(ValueError):
                checker.compare([self.packet(data)], False)


if __name__ == "__main__":
    unittest.main()
