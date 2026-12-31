"""Draws letters with FreeType, which most systems use, to compare them with os/fonts.pwny.

    python3 tests/letters/freetype.py           writes freetype.txt, which the test uses
    python3 tests/letters/freetype.py DRAW      compares every sign there is, with the program made from draw.pwny

Needs libfreetype and fonts-dejavu. The test itself doesn't, so it only has to run again if other letters are wanted.
"""
import re
import struct
import subprocess
import sys
from ctypes import CDLL, POINTER, Structure, byref, c_char_p, c_int, c_long, c_short, c_ubyte, c_uint, c_ulong, c_ushort, c_void_p, string_at
from pathlib import Path

HERE = Path(__file__).parent
FOLDER = "/usr/share/fonts/truetype/dejavu/"


class Bitmap(Structure):
    _fields_ = [("rows", c_uint), ("width", c_uint), ("pitch", c_int), ("buffer", c_void_p), ("grays", c_ushort), ("mode", c_ubyte),
                ("palette_mode", c_ubyte), ("palette", c_void_p)]


class Slot(Structure):
    _fields_ = [("library", c_void_p), ("face", c_void_p), ("next", c_void_p), ("index", c_uint), ("generic", c_void_p * 2),
                ("metrics", c_long * 8), ("wide", c_long * 2), ("advance", c_long * 2), ("format", c_uint), ("bitmap", Bitmap),
                ("left", c_int), ("top", c_int)]


class Face(Structure):
    _fields_ = [("numbers", c_long * 5), ("family", c_char_p), ("style", c_char_p), ("sizes", c_int), ("size_list", c_void_p),
                ("charmaps", c_int), ("charmap_list", c_void_p), ("generic", c_void_p * 2), ("box", c_long * 4), ("units", c_ushort),
                ("lines", c_short * 3), ("widest", c_short * 2), ("under", c_short * 2), ("slot", POINTER(Slot))]


def start():
    ft = CDLL("libfreetype.so.6")
    library = c_void_p()
    assert ft.FT_Init_FreeType(byref(library)) == 0
    faces = {}
    for name, file in ("SANS", "DejaVuSans"), ("BOLD", "DejaVuSans-Bold"), ("MONO", "DejaVuSansMono"), ("MONO_BOLD", "DejaVuSansMono-Bold"):
        faces[name] = POINTER(Face)()
        assert ft.FT_New_Face(library, f"{FOLDER}{file}.ttf".encode(), c_long(0), byref(faces[name])) == 0
    ft.FT_Get_Char_Index.argtypes = [c_void_p, c_ulong]
    return ft, faces


def draw(ft, faces, signs, sign, size, style):
    """What FreeType makes of it: left, top, width, height and how much of each dot is covered."""
    order = [["SANS"], ["BOLD", "SANS"], ["MONO", "SANS"], ["MONO_BOLD", "MONO", "BOLD", "SANS"]][style & 3]
    face = faces[next(name for name in order if sign in signs[name])]
    small = max((size * 560 + 512) // 1024, 1)
    assert ft.FT_Set_Char_Size(face, c_long(size * 64), c_long(round(small * 64 * 1024 / 560)), 72, 72) == 0
    matrix = (c_long * 4)(65536, 65536 * 50 // 256 if style & 4 else 0, 0, 65536)
    if style & 4:  # what leans depends on the height before it was changed
        matrix[1] = round(65536 * 50 / 256 * size * 560 / 1024 / small)
    # They lean around the middle of a capital, so the lower half moves to the left.
    back = (c_long * 2)(round(-373 * 50 / 256 * size * 64 / 1024) if style & 4 else 0, 0)
    ft.FT_Set_Transform(face, matrix, back)
    assert ft.FT_Load_Glyph(face, ft.FT_Get_Char_Index(face, sign), 2 | 8) == 0  # no hinting, no ready pictures
    slot = face.contents.slot
    assert ft.FT_Render_Glyph(slot, 0) == 0
    b = slot.contents.bitmap
    rows = [string_at(b.buffer + y * b.pitch, b.width) for y in range(b.rows)] if b.rows else []
    return slot.contents.left, slot.contents.top, b.width, b.rows, b"".join(rows)


def our_signs():
    text = (HERE / "../../os/glyphs.pwny").read_text()
    return {name: {int(n, 16) >> 32 for n in body.split(",") if n.strip()}
            for name, body in re.findall(r"book black rook\[\d+\] (\w+) = \[\n(.*?)\];", text, re.S)}


def at(picture, x, y):
    left, top, width, height, dots = picture
    x, y = x - left, y + top
    return dots[y * width + x] if 0 <= x < width and 0 <= y < height else 0


def main():
    ft, faces = start()
    signs = our_signs()
    if len(sys.argv) == 1:
        lines = []
        for i, sign in enumerate("agjxMW&@%$8é ÅŁßđłøŽẾπΩЖяюђ—“…€™→√∑∫≠⌂│▒♞✓ﬁ�"):
            for size, style in (16, i % 8), ((9, 13, 24, 41)[i % 4], (i + i // 8 + 3) % 8):
                left, top, width, height, dots = draw(ft, faces, signs, ord(sign), size, style)
                lines.append(f"{ord(sign)} {size} {style} {left} {top} {width} {height} {dots.hex() or '-'}\n")
        (HERE / "freetype.txt").write_text("".join(lines))
        return
    asked = [(s, size, style) for style in range(8) for s in sorted(signs["SANS"] - {0}) for size in ((11, 16, 47) if style < 2 else (15, 32))]
    out = subprocess.run([sys.argv[1]], input=struct.pack("<QQ", 0, len(asked)) + b"".join(struct.pack("<QQQ", *a) for a in asked),
                         stdout=subprocess.PIPE, check=True).stdout
    place, worst, total = 0, [], 0
    for one in asked:
        _, left, top, width, height = struct.unpack_from("<5q", out, place)
        place += 40 + width * height
        ours = left, top, width, height, out[place - width * height:place]
        theirs = draw(ft, faces, signs, *one)
        difference = max((abs(at(ours, x, y) - at(theirs, x, y)) for x in range(min(left, theirs[0]), max(left + width, theirs[0] + theirs[2]))
                          for y in range(-max(top, theirs[1]), max(height - top, theirs[3] - theirs[1]))), default=0)
        worst.append((difference, chr(one[0]), one))
    worst.sort(reverse=True)
    print(len(asked), "pictures. The largest differences:", worst[:25])
    print("half of them differ by up to", worst[len(worst) // 2][0], "and one in 100 by more than", worst[len(worst) // 100][0])


main()
