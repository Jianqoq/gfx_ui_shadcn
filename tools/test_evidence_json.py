import json
from pathlib import Path
import tempfile
import unittest
from evidence_json import write_json

class EvidenceJsonTests(unittest.TestCase):
    def test_written_evidence_is_utf8_lf_and_preserves_embedded_source_line_endings(self):
        value={"label":"轮廓","source":"first\r\nsecond","samples":[1,2,3]}
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/"evidence.json"
            write_json(path,value)
            data=path.read_bytes()
            self.assertNotIn(b"\r",data,"Git LF normalization changes byte-addressed capture evidence")
            self.assertFalse(data.startswith(b"\xef\xbb\xbf"))
            self.assertTrue(data.endswith(b"\n"))
            self.assertEqual(json.loads(data.decode("utf-8")),value)

if __name__=="__main__":
    unittest.main()
