"""Rebuild the static Inter optical instances used by the native default theme.

Run with FontTools 4.63.0; ordinary Rust builds consume the committed collection.
The original source font and its license live in assets alongside this output.
"""

from hashlib import sha256
from pathlib import Path

from fontTools import __version__
from fontTools.ttLib import TTCollection, TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
SOURCE_HASH = "29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031"
SIZES = (16, 18, 20, 24, 28, 32)
NAME_PREFIX = "Shadcn Optical"


def optical_instance(source, size):
    instance = instantiateVariableFont(source, {"opsz": size})
    instance.recalcTimestamp = False
    family = f"{NAME_PREFIX} {size}"
    for record in instance["name"].names:
        if record.nameID in (1, 16, 21):
            record.string = family
        elif record.nameID in (3, 4):
            record.string = f"{family} Instance"
        elif record.nameID == 6:
            record.string = f"ShadcnOptical-{size}"
    return instance


def main():
    if __version__ != "4.63.0":
        raise SystemExit(f"Expected FontTools 4.63.0, found {__version__}")
    source_file = ASSETS / "Inter.ttf"
    if sha256(source_file.read_bytes()).hexdigest() != SOURCE_HASH:
        raise SystemExit("The pinned original Inter font has changed")
    source = TTFont(source_file, recalcTimestamp=False)
    optical = next(axis for axis in source["fvar"].axes if axis.axisTag == "opsz")
    assert (optical.defaultValue, optical.maxValue) == (14.0, SIZES[-1])
    collection = TTCollection()
    collection.fonts = [optical_instance(source, size) for size in SIZES]
    output = ASSETS / "Shadcn-Optical.ttc"
    collection.save(output, shareTables=True)
    with TTCollection(output) as generated:
        for size, face in zip(SIZES, generated.fonts, strict=True):
            assert face["name"].getBestFamilyName() == f"{NAME_PREFIX} {size}"
            assert [axis.axisTag for axis in face["fvar"].axes] == ["wght"]
            assert face.getBestCmap() == source.getBestCmap()
            assert face.getGlyphOrder() == source.getGlyphOrder()
    print(f"{output.relative_to(ROOT)}: {output.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
