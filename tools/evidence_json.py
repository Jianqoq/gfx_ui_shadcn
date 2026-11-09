"""Deterministic UTF-8 JSON for byte-addressed capture evidence."""
import json

def write_json(path, value):
    # Content-addressed evidence must keep the same bytes when Git applies its LF policy.
    # Write encoded bytes so Windows cannot translate the document's structural newlines.
    path.write_bytes((json.dumps(value, ensure_ascii=False, indent=2)+"\n").encode("utf-8"))
