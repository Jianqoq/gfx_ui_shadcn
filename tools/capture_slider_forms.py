"""Run the complete actual-window Slider/Form sequence against the official source."""
from native_capture import run_matrix

if __name__ == "__main__":
    run_matrix("slider-form-browser.json", "native-slider-form", ("style", "name"),
               "compare_slider_forms.py", case_env="SHADCN_SLIDER_CASE")
