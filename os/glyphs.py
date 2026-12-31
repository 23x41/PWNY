#!/usr/bin/env python3
"""Takes the outlines of letters from the DejaVu fonts, and writes os/glyphs.pwny.

    python3 os/glyphs.py

Needs python3-fonttools and fonts-dejavu, as the manual does. The result is part of the project, so this only has
to run again to change which letters there are.
"""
from pathlib import Path

from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont

FOLDER = Path("/usr/share/fonts/truetype/dejavu")
EM = 1024  # units for the size of a letter. The fonts have twice as many, but nobody would see the difference

LATIN = [(0x20, 0x7e), (0xa0, 0x24f)]
MARKS = [(0x2000, 0x206f), (0x20a0, 0x20bf), (0x2100, 0x214f), (0xfffd, 0xfffd)]
BOXES = [(0x2190, 0x21ff), (0x2500, 0x25ff)]
LETTERS = LATIN + [(0x250, 0x36f), (0x370, 0x52f), (0x1e00, 0x1eff), (0x2070, 0x209f), (0xfb00, 0xfb06)] + MARKS
SYMBOLS = [(0x1f00, 0x1fff), (0x2150, 0x23ff), (0x2500, 0x27bf), (0x27e6, 0x27eb), (0x27f5, 0x27ff), (0x2b00, 0x2b1a)]
# What a face lacks comes from a plainer one, so signs that look nearly the same there are left out.
FACES = [
    ("SANS", "DejaVuSans", LETTERS + SYMBOLS),
    ("BOLD", "DejaVuSans-Bold", LETTERS),
    ("MONO", "DejaVuSansMono", LATIN + [(0x370, 0x3ff), (0x400, 0x45f)] + MARKS + BOXES),
    ("MONO_BOLD", "DejaVuSansMono-Bold", LATIN[:1] + [(0xa0, 0x17f)] + MARKS),
]
# These are never visible: soft hyphens, joiners, directions, and choices between two looks.
HIDDEN = {0xad, 0x34f, *range(0x200b, 0x2010), *range(0x202a, 0x202f), *range(0x2060, 0x2070)}

ALPHABET = [chr(c) for c in range(35, 127) if chr(c) != "\\"]

HEAD = """\
// The outlines of letters, from the DejaVu fonts. Written by os/glyphs.py, so change that instead.
//
// Every face has a list of its signs, in order: the number in Unicode, shifted by 32, and where its outline starts in the
// text. An outline is a row of numbers, and `next_number` in fonts.pwny reads them: how far it is to the next letter, how many lines
// go around, and for each line its number of points. A point is how far right it is from the last one, times 2, plus 1 if
// the line only bends towards it, and how far up. A letter is 1024 high. Sign 0 is shown for those that aren't here.
//
"""


def number(n):
    """One letter for numbers near 0, and up to three for others."""
    n = -2 * n - 1 if n < 0 else 2 * n
    if n < 60:
        return ALPHABET[n]
    n -= 60
    if n < 30 * 91:
        return ALPHABET[60 + n // 91] + ALPHABET[n % 91]
    n -= 30 * 91
    assert n < 91 * 91
    return ALPHABET[90] + ALPHABET[n // 91] + ALPHABET[n % 91]


def lines_of(glyphs, name):
    """The closed lines around a glyph, each a list of points: x, y, and whether the line only bends towards it."""
    pen = DecomposingRecordingPen(glyphs)
    glyphs[name].draw(pen)
    lines = []
    for what, points in pen.value:
        if what == "moveTo":
            lines.append([(*points[0], False)])
        elif what == "lineTo":
            lines[-1].append((*points[0], False))
        elif what == "qCurveTo":
            if points[-1] is None:  # a line that has only bends
                (ax, ay), (bx, by) = points[-2], points[0]
                lines.append([((ax + bx) / 2, (ay + by) / 2, False)])
                points = points[:-1]
                lines[-1] += [(*p, True) for p in points]
            else:
                lines[-1] += [(*p, True) for p in points[:-1]] + [(*points[-1], False)]
        else:
            assert what == "closePath", what
    return lines


def outline(font, name, scale):
    out = [number(round(font["hmtx"][name][0] * scale))]
    lines = []
    for line in lines_of(font.getGlyphSet(), name):
        line = [(round(x * scale), round(y * scale), bend) for x, y, bend in line]
        # The start is where it ends anyway.
        if len(line) > 1 and line[-1] == line[0]:
            line.pop()
        line = [p for i, p in enumerate(line) if i == 0 or p != line[i - 1]]
        if len(line) > 2:
            lines.append(line)
    out.append(number(len(lines)))
    x = y = 0
    for line in lines:
        out.append(number(len(line)))
        for px, py, bend in line:
            out += [number((px - x) * 2 + bend), number(py - y)]
            x, y = px, py
    return "".join(out)


def main():
    notice = None
    text, rows, places = "", "", {}
    for face, file, ranges in FACES:
        font = TTFont(FOLDER / f"{file}.ttf")
        notice = notice or [str(font["name"].getName(n, 3, 1, 0x409)) for n in (0, 13)]
        scale = EM / font["head"].unitsPerEm
        known = font.getBestCmap()
        # The height of small letters, which `put_outline` in fonts.pwny relies on
        assert font["glyf"]["x"].yMax * scale == 560
        wanted = {c: known[c] for a, b in ranges for c in range(a, b + 1) if c in known and c not in HIDDEN}
        if face == "SANS":
            wanted[0] = ".notdef"
        entries = []
        for sign, name in sorted(wanted.items()):
            one = outline(font, name, scale)
            if one not in places:
                places[one] = len(text)
                text += one
            entries.append(sign << 32 | places[one])
        rows += f"\nbook white rook {face}_SIGNS = {len(entries)};\nbook black rook[{len(entries)}] {face} = [\n"
        for i in range(0, len(entries), 6):
            rows += "    " + " ".join(f"0x{e:x}," for e in entries[i:i + 6]) + "\n"
        rows += "];\n"
        print(face, len(entries), "signs,", len(text), "bytes so far")
    assert text.isascii() and '"' not in text
    words = "\n".join(notice).replace("\r", "").split("\n")
    head = HEAD + "// The notice of the fonts, which has to stay with them:\n" + "".join(f"// {w.strip()}".rstrip() + "\n" for w in words)
    Path(__file__).with_name("glyphs.pwny").write_text(head + rows + f'\nbook queen<black pawn> OUTLINES = "{text}";\n')


if __name__ == "__main__":
    main()
