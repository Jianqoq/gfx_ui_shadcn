"""Run every real-window portal ancestry and FieldSet interaction case."""
from native_capture import run_matrix

if __name__ == "__main__":
    run_matrix("portal-fieldset-browser.json", "native-portal-fieldset", ("style", "mode", "name"),
               "compare_portal_fieldset.py", case_env="SHADCN_PORTAL_FIELDSET")
