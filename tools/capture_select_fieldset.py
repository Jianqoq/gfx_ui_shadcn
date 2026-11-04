"""Capture complete actual-window independent Select scopes and whole-trigger opacity."""
from native_capture import run_matrix
if __name__ == "__main__":
    run_matrix("select-fieldset-browser.json", "native-select-fieldset", ("style", "mode", "name"),
               "compare_select_fieldset.py", case_env="SHADCN_SELECT_FIELDSET")
