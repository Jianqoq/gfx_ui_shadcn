"""Run every actual-window NativeSelect/FieldSet scene against the official source."""
from native_capture import run_matrix

if __name__ == "__main__":
    run_matrix("fieldset-select-browser.json", "native-fieldset-select", ("style", "mode", "name"),
               "compare_fieldset_select.py", case_env="SHADCN_FIELDSET_SELECT")
