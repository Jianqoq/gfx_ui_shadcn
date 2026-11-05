"""Capture actual-window Marker geometry and interaction in both styles and modes."""
from native_capture import run_matrix
if __name__ == "__main__":
    run_matrix("marker-browser.json", "native-marker", ("style", "mode", "name"),
               "compare_marker.py", case_env="SHADCN_MARKER")
