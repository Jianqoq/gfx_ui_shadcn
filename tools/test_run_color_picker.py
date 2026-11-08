"""The pixel gate must accept encoded-sRGB output and reject a linear-light-looking plane."""
import tempfile
import hashlib
import unittest
from pathlib import Path
from unittest.mock import patch
from PIL import Image
import run_color_picker as gate

class ColorPickerEvidenceTests(unittest.TestCase):
    def samples(self, root, wrong=False):
        image = Image.new("RGB", (600, 520))
        # Independent byte expectations at physical pixel centers of a 200px red HSV plane.
        for point, color in [((50, 50), (191, 142, 142)), ((100, 100), (127, 63, 63)),
                             ((150, 150), (63, 16, 16)), ((150, 50), (191, 47, 47))]:
            image.putpixel(point, color)
        if wrong:
            image.putpixel((100, 100), (188, 137, 137))
        image.save(root / "plane.png")
        return dict(pictures=["unused.png", "plane.png"],
                    area=dict(x=0, y=0, width=200, height=200))

    def test_encoded_srgb_pixel_centers_pass(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            packet = self.samples(root)
            with patch.object(gate, "ROOT", root):
                samples = gate.sv_pixels(packet)
            self.assertEqual(len(samples), 4)
            self.assertTrue(all(s["maximum_error"] <= 1 for s in samples))

    def test_linear_light_midpoint_cannot_pass_as_encoded_srgb(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            packet = self.samples(root, wrong=True)
            with patch.object(gate, "ROOT", root):
                with self.assertRaisesRegex(AssertionError, "encoded-sRGB"):
                    gate.sv_pixels(packet)

    def test_source_identity_preserves_actual_bytes_and_only_cleans_text_crlf(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            text = b"a\rb\r\n"
            binary = b"\0\r\n\xff"
            (root / "sample.rs").write_bytes(text)
            (root / "font.ttf").write_bytes(binary)
            with patch.object(gate, "ROOT", root):
                committed, captured = gate.source_identity(["sample.rs", "font.ttf"])
            digest = lambda data: hashlib.sha256(data).hexdigest()
            self.assertEqual(captured["sample.rs"], digest(text))
            self.assertEqual(committed["sample.rs"], digest(b"a\rb\n"))
            self.assertEqual(committed["font.ttf"], digest(binary))
            self.assertEqual(captured["font.ttf"], digest(binary))

    def test_a_partial_matrix_cannot_be_frozen(self):
        with self.assertRaisesRegex(AssertionError, "complete fresh matrix"):
            gate.freeze([dict(scene="nova-light")], Path("unused.exe"))

if __name__ == "__main__":
    unittest.main()
