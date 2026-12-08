"""Check authored Calendar icons inside the native owners in both directions."""
from itertools import product
from math import ceil, floor

from compare_dropdown_menu import ARTIFACTS, load
from png_pixels import read_png


def matching_pixels(pixel, bounds, color):
    def matches(x, y):
        return all(abs(a - b) <= 2 for a, b in zip(pixel(x, y)[:3], color))

    return sum(
        matches(x, y)
        for x in range(ceil(bounds["x"]), floor(bounds["x"] + bounds["width"]))
        for y in range(ceil(bounds["y"]), floor(bounds["y"] + bounds["height"]))
    )


def check():
    left = (23, 110, 229)
    right = (203, 44, 73)
    down = (17, 151, 83)
    for style, mode, rtl in product(("nova", "vega"), ("light", "dark"), (False, True)):
        case = f"{style}-{mode}-custom-icons" + ("-rtl" if rtl else "")
        states = load(ARTIFACTS / f"native-calendar-{case}.json")
        expected = {
            "previous": right if rtl else left,
            "next": left if rtl else right,
            "month-0.month-dropdown-frame": down,
            "month-0.year-dropdown-frame": down,
        }
        assert [state["phase"] for state in states] == ["initial", "month"], case
        for state in states:
            _, pixel = read_png(ARTIFACTS / f"native-calendar-{case}-{state['phase']}.png")
            nodes = {node["id"]: node for node in state["nodes"]}
            for owner, color in expected.items():
                actual = matching_pixels(pixel, nodes[owner]["box"], color)
                assert actual >= 8, (case, state["phase"], owner, actual)
    print("Eight native Calendar windows match 64 chevron samples across LTR and RTL")


if __name__ == "__main__":
    check()
