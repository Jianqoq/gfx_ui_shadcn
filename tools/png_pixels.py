"""Read native/browser non-interlaced 8-bit RGB/RGBA acceptance captures."""
import struct
import zlib


def read_png(path):
    """Read our non-interlaced 8-bit RGB/RGBA captures without an image-editing dependency."""
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    at, compressed = 8, bytearray()
    while at < len(data):
        size = struct.unpack(">I", data[at:at + 4])[0]
        kind, payload = data[at + 4:at + 8], data[at + 8:at + 8 + size]
        at += size + 12
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", payload)
            assert depth == 8 and color in (2, 6) and interlace == 0
        elif kind == b"IDAT":
            compressed.extend(payload)
    channels = 3 if color == 2 else 4
    stride, raw = width * channels, zlib.decompress(compressed)
    rows, previous, at = [], bytearray(width * channels), 0
    for _ in range(height):
        mode, at = raw[at], at + 1
        row = bytearray(raw[at:at + stride])
        at += stride
        for x in range(stride):
            left = row[x - channels] if x >= channels else 0
            above, corner = previous[x], previous[x - channels] if x >= channels else 0
            estimate = left + above - corner
            distances = [abs(estimate - candidate) for candidate in (left, above, corner)]
            paeth = (left, above, corner)[distances.index(min(distances))]
            predictor = (0, left, above, (left + above) // 2, paeth)[mode]
            row[x] = (row[x] + predictor) & 255
        rows.append(row)
        previous = row
    return (width, height), lambda x, y: tuple(rows[y][x * channels:x * channels + 3])
