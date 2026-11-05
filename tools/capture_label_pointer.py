"""Capture all actual-window Label pointer scenarios."""
from native_capture import run_matrix
if __name__ == "__main__":
    run_matrix("label-pointer-browser.json", "native-label-pointer", ("style", "mode", "name"),
               "compare_label_pointer.py", case_env="SHADCN_LABEL_POINTER")
