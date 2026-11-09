import unittest
from capture_navigation_indicator import profiles


class IndicatorCaptureMatrixTests(unittest.TestCase):
    def row(self, phase, **values):
        return {"style": "nova", "mode": "light", "radius": 10, "height": 6,
                "phase": phase, **values}

    def test_profiles_preserve_each_height_and_both_phases(self):
        rows = [self.row(phase, height=height)
                for height in (0, 6, 20) for phase in ("closed", "open")]
        self.assertEqual(len(profiles(rows)), 3)

    def test_missing_and_repeated_phases_are_rejected(self):
        for rows in ([], [self.row("open")], [self.row("closed")] * 2):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                profiles(rows)

    def test_unknown_phase_cannot_substitute_for_a_capture(self):
        with self.assertRaises(ValueError):
            profiles([self.row("closed"), self.row("other")])


if __name__ == "__main__":
    unittest.main()
