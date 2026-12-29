#!/usr/bin/env python3
"""Build the bundled Chinese font from the characters in content/ and ui/src.

Usage: python3 scripts/subset-font.py FOLDER

FOLDER holds LXGW WenKai GB Regular as .ttf or .woff2 files, for example the folder
lxgwwenkaigb-regular of the npm package lxgw-wenkai-gb-web. Needs fonttools and brotli.
Run it again after adding characters: a test fails when one is missing.
"""
import pathlib
import sys
import tempfile

from fontTools.merge import Merger
from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "ui/src/assets/fonts"
# The licence reserves the original name, so a modified font needs another one.
NAME = "Practice Kai"
PUNCTUATION = "，。？！、：；（）“”…"


def wanted():
    files = [p for p in (ROOT / "content").glob("*.json") if p.name != "strokes.json"]
    files += [p for p in (ROOT / "ui/src").rglob("*") if p.suffix in (".svelte", ".ts")]
    text = "".join(p.read_text(encoding="utf-8") for p in files)
    return {c for c in text if "\u4e00" <= c <= "\u9fff"} | set(PUNCTUATION)


def main():
    chars = wanted()
    missing = {ord(c) for c in chars}
    options = Options()
    options.drop_tables += ["GSUB", "GPOS", "vhea", "vmtx"]
    with tempfile.TemporaryDirectory() as tmp:
        parts = []
        for path in sorted(pathlib.Path(sys.argv[1]).iterdir()):
            if path.suffix not in (".ttf", ".woff2"):
                continue
            font = TTFont(path)
            here = missing & font.getBestCmap().keys()
            if not here:
                continue
            missing -= here
            subsetter = Subsetter(options)
            subsetter.populate(unicodes=here)
            subsetter.subset(font)
            font.flavor = None
            part = pathlib.Path(tmp) / f"{len(parts)}.ttf"
            font.save(part)
            parts.append(str(part))
        if missing:
            sys.exit("Not in the font: " + "".join(map(chr, sorted(missing))))
        font = Merger().merge(parts) if len(parts) > 1 else TTFont(parts[0])
    for record in font["name"].names:
        if record.nameID in (1, 3, 4, 16):
            record.string = NAME
        elif record.nameID == 6:
            record.string = NAME.replace(" ", "")
    font.flavor = "woff2"
    font.save(OUT / "practice-kai.woff2")
    (OUT / "practice-kai.txt").write_text("".join(sorted(chars)) + "\n", encoding="utf-8")
    print(f"{len(chars)} characters")


if __name__ == "__main__":
    main()
