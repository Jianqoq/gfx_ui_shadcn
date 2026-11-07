"""Checker rejection tests with coherent synthetic packets; these are not native component proof."""
import copy
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
import compare_slider_paint as checker


class PaintEvidence(unittest.TestCase):
    def setUp(self):
        source = json.loads(checker.SOURCE.read_text(encoding="utf-8"))
        scene = next(scene for scene in source["reports"]
                     if scene["name"] == "overlap" and scene["style"] == "nova" and scene["mode"] == "light")
        # A historical native capture can legitimately retain an older oracle identity.
        # Unit rejection paths need a coherent packet, not that mutable cross-version pairing.
        self.original = copy.deepcopy(scene)
        self.original.update(capture_completed=True,
            reference_sha256=hashlib.sha256(checker.SOURCE.read_bytes()).hexdigest())
        for phase in self.original["phases"]:
            phase["frame"] = None
        (checker.ROOT / "artifacts").mkdir(exist_ok=True)
        self.directory = tempfile.TemporaryDirectory(prefix="slider-paint-check-", dir=checker.ROOT / "artifacts")
        self.addCleanup(self.directory.cleanup)
        self.path = Path(self.directory.name).resolve()
        self.assertTrue(self.path.is_relative_to((checker.ROOT / "artifacts").resolve()))

    def packet(self, data):
        path = self.path / "native.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def test_coherent_semantic_packet_matches_and_incomplete_matrix_is_rejected(self):
        path = self.packet(self.original)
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
