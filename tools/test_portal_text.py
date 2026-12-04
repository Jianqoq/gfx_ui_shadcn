import copy
import json
import unittest

from verify_portal_text import ROOT, compare_profile


class PortalTextEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.source = json.loads((ROOT / "tests/fixtures/portal-text-browser.json").read_text(encoding="utf-8"))[0]
        self.native = {"style": self.source["style"], "mode": self.source["mode"],
                       "capture_completed": True, "states": []}
        for state in self.source["states"]:
            text = state["rows"]["floating-text"]
            r, g, b, a = text["rgba"]
            self.native["states"].append({
                "phase": state["phase"], "rows": copy.deepcopy(state["rows"]),
                "metrics": {"font_size": text["fontSize"], "line_height": text["lineHeight"],
                            "weight": text["weight"], "family": text["family"],
                            "color": f"Some(Solid(Color {{ r: {r}, g: {g}, b: {b}, a: {a} }}))",
                            "align": "Some(" + text["align"].capitalize() + ")"},
            })

    def test_all_six_states_are_compared(self):
        self.assertEqual(compare_profile(self.source, self.native)["geometry_differences"], [])

    def test_prepared_inter_name_matches_only_the_expected_optical_size(self):
        body = self.native["states"][2]["metrics"]
        body["family"] = 'Name("Shadcn Optical 18")'
        self.assertEqual(compare_profile(self.source, self.native)["geometry_differences"], [])
        body["family"] = 'Name("Shadcn Optical 20")'
        with self.assertRaises(AssertionError):
            compare_profile(self.source, self.native)

    def test_missing_hidden_capture_is_rejected(self):
        del self.native["states"][4]
        with self.assertRaises(AssertionError):
            compare_profile(self.source, self.native)

    def test_hidden_parent_cannot_hide_the_floating_content(self):
        self.native["states"][4]["rows"]["floating-text"]["box"]["height"] = 0
        with self.assertRaises(AssertionError):
            compare_profile(self.source, self.native)

    def test_hidden_geometry_is_not_exempted_from_the_strict_threshold(self):
        self.native["states"][4]["rows"]["floating-text"]["box"]["width"] += 0.5
        failures = compare_profile(self.source, self.native)["geometry_differences"]
        self.assertEqual([(row["phase"], row["field"]) for row in failures], [("hidden", "width")])

    def test_logical_font_leaks_are_rejected(self):
        self.native["states"][1]["metrics"]["font_size"] = 24
        with self.assertRaises(AssertionError):
            compare_profile(self.source, self.native)

    def test_a_hidden_logical_owner_may_be_omitted_from_native_semantics(self):
        del self.native["states"][4]["rows"]["logical-owner"]
        self.assertEqual(compare_profile(self.source, self.native)["geometry_differences"], [])


if __name__ == "__main__":
    unittest.main()
