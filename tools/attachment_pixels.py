"""Idle border contrast/gaps in actual Attachment windows, independent of native geometry code."""
import math
from png_pixels import read_png

def profile(pixel, box, size):
    radius = min(float(box['borderRadius'].removesuffix('px')), box['width'] * .5, box['height'] * .5)
    start = math.ceil(box['x'] + radius + 3)
    stop = math.floor(box['x'] + box['width'] - radius - 3)
    y = math.floor(box['y'])
    if stop - start < 8 or y < 1 or stop >= size[0] or y + 3 >= size[1]:
        raise ValueError('Idle border must be wholly captured')
    background = pixel(start, y + 3)
    points = [max(sum(abs(a - b) for a, b in zip(pixel(x, row), background)) / 3
                  for row in (y - 1, y, y + 1)) for x in range(start, stop)]
    contrast = max(points) - min(points)
    middle = (max(points) + min(points)) / 2
    gaps = sum(a >= middle > b for a, b in zip(points, points[1:])) if contrast >= 2 else 0
    return contrast, gaps

def compare_idle(root, native_frame, source_frame, snapshot):
    source_size, source_pixel = read_png(root / source_frame)
    native_size, native_pixel = read_png(root / native_frame)
    if native_size != source_size:
        raise ValueError('Idle native and browser capture sizes differ')
    reports, differences = [], []
    for box in snapshot['boxes']:
        # Overflowing group items have a source fading mask; that separate acceptance gate remains open.
        if box['borderStyle'] != 'dashed' or box['name'].startswith('group-'):
            continue
        expected_contrast, expected_gaps = profile(source_pixel, box, source_size)
        actual_contrast, actual_gaps = profile(native_pixel, box, native_size)
        if expected_gaps < 3 or expected_contrast < 4:
            raise ValueError(f"Source idle outline is not measurable: {box['name']}")
        if actual_contrast < expected_contrast * .5 or abs(actual_gaps - expected_gaps) > 1:
            differences.append(dict(part=box['name'], native_gaps=actual_gaps, source_gaps=expected_gaps,
                                    native_contrast=actual_contrast, source_contrast=expected_contrast))
        reports.append(dict(part=box['name'], native_gaps=actual_gaps, source_gaps=expected_gaps,
                            native_contrast=actual_contrast, source_contrast=expected_contrast))
    if len(reports) != 10:
        raise ValueError('Missing complete non-scrolling idle border matrix')
    return reports, differences
