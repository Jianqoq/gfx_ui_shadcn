import unittest

from compare_button_font_raster import expected_gray_coverage, measure_ink


class ButtonFontRasterTests(unittest.TestCase):
    def test_gray_and_rgb_masks_get_distinct_edge_counts(self):
        foreground = (240, 240, 240)
        background = (16, 16, 16)
        gray = self.measure(foreground, background, (128, 128, 128))
        rgb = self.measure(foreground, background, (96, 128, 160))

        self.assertEqual(gray["colorEdges"], 0)
        self.assertEqual(rgb["colorEdges"], 1)
        self.assertAlmostEqual(gray["ink"], 4.5)
        self.assertAlmostEqual(rgb["ink"], gray["ink"])
        self.assertAlmostEqual(gray["edge"], 0.25 / 4.5)

    def test_colored_text_projects_onto_its_actual_paint(self):
        metrics = self.measure((248, 96, 104), (32, 24, 24), (140, 60, 64))

        self.assertIsNone(metrics["colorEdges"])
        self.assertAlmostEqual(metrics["ink"], 4.5)

    def test_shader_transfer_preserves_clear_and_opaque_samples(self):
        for color in ((0, 0, 0), (255, 255, 255), (255, 100, 103), (128, 128, 128)):
            with self.subTest(color=color):
                self.assertAlmostEqual(expected_gray_coverage(0, color), 0)
                self.assertAlmostEqual(expected_gray_coverage(1, color), 1)

    def test_shader_transfer_depends_on_foreground_luminance(self):
        black = expected_gray_coverage(0.5, (0, 0, 0))
        white = expected_gray_coverage(0.5, (255, 255, 255))

        self.assertLess(black, 0.5)
        self.assertGreater(white, 0.5)

    @staticmethod
    def measure(foreground, background, edge):
        colors = {(1, 1): foreground, (2, 1): foreground, (3, 1): foreground,
                  (1, 2): foreground, (2, 2): edge}
        image = (5, 5), lambda x, y: colors.get((x, y), background)
        return measure_ink(image, {"x": 1, "y": 1, "width": 3, "height": 3}, foreground)[0]
