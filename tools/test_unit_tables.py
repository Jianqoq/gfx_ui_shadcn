"""Generated Rust stays auditable without changing CLDR's actual text."""
import json,re,unittest
from generate_unit_tables import rust_literal
class UnitLiteralTests(unittest.TestCase):
    def test_format_controls_are_explicit_rust_unicode_escapes(self):
        self.assertEqual(rust_literal("a\u200bb\u200ec"),'"a\\u{200b}b\\u{200e}c"')
    def test_literal_preserves_unicode_and_string_syntax_roundtrip(self):
        text='mètre "\\\n\u200b\u200d\u061c'
        encoded=rust_literal(text)
        restored=re.sub(r"\\u\{([0-9a-f]+)\}",lambda match:chr(int(match[1],16)),encoded)
        self.assertEqual(json.loads(restored),text)
        self.assertIn("mètre",encoded)
if __name__=="__main__":unittest.main()
