"""Regression coverage for Card's mixed-script evidence."""

import unittest

from compare_card_font_fallback import (
    compare_run,
    index_scenes,
    validate_fidelity,
    validate_inline_fidelity,
)


class CardFallbackEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.source = {
            "part": "title",
            "fontSize": 16,
            "lineHeight": 22,
            "advance": 117.8125,
            "bounds": {"x": 40, "y": 40, "width": 380, "height": 22},
            "fonts": [{"family": "Inter", "postscript": "Inter-16pt-Medium"}],
        }
        self.native = {
            **self.source,
            "advance": 117.8046875,
            "missing": 0,
            "fonts": [{"family": "Shadcn Optical 16", "postscript": "ShadcnOptical16"}],
        }

    def test_optical_alias_keeps_its_real_face_and_matches_inter(self):
        result = compare_run(self.source, self.native, self.source)
        self.assertEqual(result["nativeFamilies"], ["Inter"])
        self.assertEqual(result["nativeFaces"], ["ShadcnOptical16"])

    def test_optical_alias_at_the_wrong_size_is_rejected(self):
        self.native["fonts"][0] = {"family": "Shadcn Optical 20", "postscript": "ShadcnOptical20"}
        with self.assertRaises(AssertionError):
            compare_run(self.source, self.native, self.source)

    def test_optical_alias_uses_the_resolved_fractional_face(self):
        self.source["fontSize"] = self.native["fontSize"] = 17.4
        self.native["fonts"][0] = {
            "family": "Shadcn Optical 17.40625",
            "postscript": "ShadcnOptical17.40625",
        }
        result = compare_run(self.source, self.native, self.source)
        self.assertEqual(result["nativeFamilies"], ["Inter"])
        self.assertEqual(result["nativeFaces"], ["ShadcnOptical17.40625"])
        self.native["fonts"][0]["postscript"] = "ShadcnOptical17.4"
        with self.assertRaises(AssertionError):
            compare_run(self.source, self.native, self.source)

    def test_identical_aggregate_fonts_cannot_hide_swapped_inline_faces(self):
        arabic = {"postscript": "SegoeUI-Semibold", "glyphs": 6}
        english = {"postscript": "ArialMT", "glyphs": 6}
        runs = [
            {"index": 1, "locale": "ar", "fonts": [arabic]},
            {"index": 3, "locale": "en-US", "fonts": [english]},
        ]
        self.source["localeRuns"] = runs
        self.native["localeRuns"] = runs
        self.assertEqual(len(compare_run(self.source, self.native, self.source)["localeRuns"]), 2)
        self.native["localeRuns"] = [
            {**runs[0], "fonts": [english]},
            {**runs[1], "fonts": [arabic]},
        ]
        with self.assertRaisesRegex(AssertionError, "inline fallback fonts differ"):
            compare_run(self.source, self.native, self.source)

    def test_incomplete_or_duplicate_matrix_cannot_pass(self):
        cases = [{"id": "latin", "lang": "en"}, {"id": "arabic", "lang": "ar"}]
        scenes = [
            {"style": style, "mode": mode, "id": case["id"], "locale": case["lang"]}
            for style in ("nova", "vega")
            for mode in ("light", "dark")
            for case in cases
        ]
        self.assertEqual(len(index_scenes(scenes, cases)), 8)
        with self.assertRaises(AssertionError):
            index_scenes(scenes[:-1], cases)
        with self.assertRaises(AssertionError):
            index_scenes(scenes[:-1] + scenes[:1], cases)

    def test_fidelity_requires_glyph_advance_visible_width_and_family_matches(self):
        summary = {"maxAdvanceDelta": 0.0225, "maxInkWidthDelta": 1, "sameFamilies": 64, "textBoxes": 64}
        validate_fidelity(summary)
        for key, value in [("maxAdvanceDelta", 6.69), ("maxInkWidthDelta", 2), ("sameFamilies", 56)]:
            with self.subTest(key=key), self.assertRaises(AssertionError):
                validate_fidelity({**summary, key: value})

    def test_inline_fidelity_rejects_displaced_ink_and_excess_advance(self):
        summary = {"maxRunAdvanceDelta": 1 / 64, "maxInkEdgeDelta": 1, "sameFamilies": 8, "textBoxes": 8}
        validate_inline_fidelity(summary)
        for key, value in [("maxInkEdgeDelta", 2), ("maxRunAdvanceDelta", 3 / 64)]:
            with self.subTest(key=key), self.assertRaises(AssertionError):
                validate_inline_fidelity({**summary, key: value})

    def test_required_visual_order_rejects_equal_extents_with_swapped_runs(self):
        summary = {"maxRunAdvanceDelta": 0.0, "maxInkEdgeDelta": 0,
                   "sameFamilies": 8, "textBoxes": 8, "visualOrderMismatches": 8}
        validate_inline_fidelity(summary)
        with self.assertRaisesRegex(AssertionError, "inline visual order differs"):
            validate_inline_fidelity(summary, require_order=True)
        validate_inline_fidelity({**summary, "visualOrderMismatches": 0}, require_order=True)

    def test_missing_glyph_is_rejected_even_with_identical_bounds(self):
        self.native["missing"] = 1
        with self.assertRaises(AssertionError):
            compare_run(self.source, self.native, self.source)


if __name__ == "__main__":
    unittest.main()
