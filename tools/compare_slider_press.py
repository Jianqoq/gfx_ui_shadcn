"""The real press/release geometry, values and focus sequence; raster uses a separate checker."""
from compare_slider_paint import ROOT, main

if __name__ == "__main__":
    raise SystemExit(main(ROOT / "tests/fixtures/slider-press-browser.json"))
