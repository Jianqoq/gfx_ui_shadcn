"""Capture all actual native Attachment source-reference cases."""
from native_capture import run_matrix
if __name__ == "__main__":
    run_matrix("attachment-browser.json", "native-attachment", ("style", "mode"),
               "compare_attachment.py")
