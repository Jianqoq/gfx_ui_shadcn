"""Capture every native button/FieldSet scope and real ARIA-disabled Tab sequence."""
from native_capture import run_matrix

if __name__ == "__main__":
    run_matrix("pressable-fieldset-browser.json", "native-pressable-fieldset", ("style", "mode", "name"),
               "compare_pressable_fieldset.py", case_env="SHADCN_PRESSABLE_FIELDSET")
