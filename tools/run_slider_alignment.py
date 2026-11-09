"""Run every actual native Slider alignment scene against the official source."""
from native_capture import run_matrix

if __name__=="__main__":
    run_matrix("slider-alignment-browser.json","native-slider-alignment",("style","mode","name"),"compare_slider_alignment.py",case_env="SHADCN_SLIDER_CASE")
