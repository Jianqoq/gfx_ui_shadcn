"""Steady Switch paint gates shared by the native/browser action matrices."""


def require_matching_switch_paint(mean, peak, source, native, bounds, identity, *, focused):
    if focused:
        # A focus ring that loses any part of its retained bounds can still have a small
        # regional mean. Check its four solid-coverage locations independently.
        x, y, width, height = bounds
        cx, cy = round(x + width / 2), round(y + height / 2)
        for point in ((cx, round(y) - 2), (round(x) - 2, cy),
                      (round(x + width) + 1, cy), (cx, round(y + height) + 1)):
            delta = max(abs(a - b) for a, b in zip(source(*point), native(*point), strict=True))
            assert delta <= 1, (identity, point, delta)
        # Rounded joins mix shadow, border and fill coverage in different rasterizers.
        assert mean <= 1.30 and peak <= 34, (identity, mean, peak)
    else:
        assert mean <= 1.25 and peak <= 32, (identity, mean, peak)
