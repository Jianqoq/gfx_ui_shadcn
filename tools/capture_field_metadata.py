"""Capture every actual native Field metadata/keyboard scene."""
from native_capture import run_matrix

if __name__ == "__main__":
    run_matrix("field-metadata-browser.json", "native-field-metadata", ("style", "mode", "name"),
               "compare_field_metadata.py", case_env="SHADCN_FIELD_METADATA")
