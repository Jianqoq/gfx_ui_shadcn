"""Capture all actual-window FieldLabel scenes."""
from native_capture import run_matrix

if __name__ == "__main__":
    run_matrix("field-label-browser.json", "native-field-label", ("style", "mode", "name"),
               "compare_field_label.py", case_env="SHADCN_FIELD_LABEL")
