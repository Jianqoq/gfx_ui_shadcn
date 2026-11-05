"""Run actual Message windows for both pinned styles and both palette modes."""
from native_capture import run_matrix
if __name__ == "__main__":
    run_matrix("message-browser.json", "native-message", ("style", "mode"), "compare_messages.py")
