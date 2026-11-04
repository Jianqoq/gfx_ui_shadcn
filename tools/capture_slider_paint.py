"""Capture the complete native Slider focus/pointer matrix."""
from native_capture import run_matrix

if __name__ == "__main__":
    run_matrix("slider-paint-browser.json", "native-slider-paint", ("style", "mode", "name"),
               "compare_slider_paint.py", case_env="SHADCN_SLIDER_CASE")
