"""Capture native source-matched pointer press and release states."""
import os
from native_capture import run_matrix

if __name__ == "__main__":
    os.environ["SHADCN_SLIDER_PHASESET"] = "press"
    run_matrix("slider-press-browser.json", "native-slider-press", ("style", "mode", "name"),
               "compare_slider_press.py", case_env="SHADCN_SLIDER_CASE")
