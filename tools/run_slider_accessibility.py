"""Run every actual native Slider Root metadata scene."""
from native_capture import run_matrix

if __name__=="__main__":
    run_matrix("slider-accessibility-browser.json","native-slider-accessibility",("style","mode","name"),"compare_slider_accessibility.py",case_env="SHADCN_SLIDER_CASE")
