"""Run all actual-window Slider late-mount/resize sequences against the official source."""
from native_capture import run_matrix

if __name__ == "__main__":
    run_matrix("slider-lifecycle-browser.json", "native-slider-lifecycle",
               ("style", "mode", "name"), "compare_slider_lifecycle.py", case_env="SHADCN_SLIDER_CASE")
