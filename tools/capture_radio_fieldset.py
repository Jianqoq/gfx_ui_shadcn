"""Capture every real-window Radio/FieldSet property and form participation scene."""
from native_capture import run_matrix
if __name__ == "__main__":
    run_matrix("radio-fieldset-browser.json", "native-radio-fieldset", ("style", "mode", "name"),
               "compare_radio_fieldset.py", case_env="SHADCN_RADIO_FIELDSET")
