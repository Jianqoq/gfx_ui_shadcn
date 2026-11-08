"""Actual native raw-domain geometry compared with the independent official browser fixture."""
from compare_progress_reading import compare
if __name__ == "__main__":
    compare("progress-domain", (840, 660),
            "Raw source endpoints, settled indicator geometry and solid paint. Native automation omits unrepresentable numeric ranges; full Intl, transition and raster gates remain.")
