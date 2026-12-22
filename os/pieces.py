#!/usr/bin/env python3
"""Draws the chess pieces for the desktop, from the font DejaVu Sans, and writes os/pieces.pwny.

    python3 os/pieces.py

Needs python3-pil and fonts-dejavu, as the manual does. The result is part of the project, so this only has to
run again to change how the pieces look.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SIZE = 40
BIG = 8  # drawn this many times larger first, so that edges can be half covered

HEAD = """\
// What the chess pieces look like. Written by os/pieces.py, so change that instead.
//
// Each picture has 40 rows of 40 dots with 2 bits each, from 0 for nothing to 3 for all of the color. A row
// is two numbers: 32 dots, and the last 8. The left dot is in the lowest bits. Every piece has two pictures, its
// whole shape and its lines, in the order pawn, knight, bishop, rook, queen, king.
"""


def layers(letter):
    font = ImageFont.truetype(FONT, 42 * BIG)
    side = SIZE * BIG
    lines = Image.new("L", (side, side), 0)
    draw = ImageDraw.Draw(lines)
    left, top, right, bottom = draw.textbbox((0, 0), letter, font=font)
    # In the middle, and all standing on the same line.
    draw.text(((side - left - right) / 2, side - 3 * BIG - bottom), letter, fill=255, font=font)
    # Whatever can't be reached from outside is part of the shape.
    around = Image.new("L", (side + 2, side + 2), 0)
    around.paste(lines.point(lambda v: 255 if v > 127 else 0), (1, 1))
    ImageDraw.floodfill(around, (0, 0), 128)
    shape = around.crop((1, 1, side + 1, side + 1)).point(lambda v: 0 if v == 128 else 255)
    return [picture.resize((SIZE, SIZE), Image.Resampling.BOX) for picture in (shape, lines)]


def main():
    numbers = []
    for letter in "♙♘♗♖♕♔":
        for picture in layers(letter):
            for y in range(SIZE):
                row = sum(round(picture.getpixel((x, y)) * 3 / 255) << 2 * x for x in range(SIZE))
                numbers += [row & (1 << 64) - 1, row >> 64]
    rows = [", ".join(f"0x{n:x}" for n in numbers[i: i + 4]) for i in range(0, len(numbers), 4)]
    text = HEAD + f"book black rook[{len(numbers)}] SHAPES = [\n" + "".join(f"    {r},\n" for r in rows) + "];\n"
    Path(__file__).with_name("pieces.pwny").write_text(text)


if __name__ == "__main__":
    main()
