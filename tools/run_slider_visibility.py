"""Run the real native initial-hidden measurement regression."""
from native_capture import run_matrix

if __name__=="__main__":
    run_matrix("slider-visibility-browser.json","native-slider-visibility",("style","mode","name"),"compare_slider_visibility.py",case_env="SHADCN_SLIDER_CASE")
